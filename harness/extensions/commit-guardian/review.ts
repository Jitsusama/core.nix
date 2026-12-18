/**
 * Commit guardian review: presents the commit message for
 * approval with validation indicators, or in report mode puts the
 * same message and marks in the transcript and lets it run.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
	Theme,
} from "@earendil-works/pi-coding-agent";
import { spawnExec } from "../../lib/core/exec/index.ts";
import { readCommitFile } from "../../lib/core/internal/guardian/commit-file.ts";
import {
	type CommitValidation,
	validate,
} from "../../lib/core/internal/guardian/commit-format.ts";
import { commitCwd } from "../../lib/core/internal/guardian/commit-shell.ts";
import { runProseGate } from "../../lib/core/internal/guardian/prose-gate.ts";
import {
	approvalUnder,
	refusalUnder,
	sayUnder,
} from "../../lib/guardian/apply.ts";
import { promptGate } from "../../lib/guardian/gate-prompt.ts";
import { guardMode } from "../../lib/guardian/policy.ts";
import { formatRedirectBlock } from "../../lib/guardian/redirect.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import {
	ALLOW,
	type CommandGuardian,
	type GuardianBlock,
	type GuardianResult,
} from "../../lib/guardian/types.ts";
import { GUARDS } from "../../lib/internal/guardian/guards.ts";
import {
	type CommitToRead,
	publicCommitObjection,
} from "../../lib/internal/guardian/public-commit.ts";
import { sessionGateDeps } from "../../lib/internal/guardian/session-deps.ts";
import { gitRules } from "../../lib/internal/sandbox/sandbox.ts";
import { guardedExec } from "../../lib/internal/sandbox/tree-git.ts";
import { drawsNothing } from "../../lib/internal/session/no-screen.ts";
import { currentVerificationFailure } from "../../lib/internal/verification/signal.ts";
import { toldPublicCommits } from "../../lib/internal/workplace/public-commits.ts";
import {
	commitDirectory,
	commitStages,
	eachCommit,
	extractMessage,
	isCommitCommand,
} from "./parse.ts";

const COMMIT_ACTIONS = [{ key: "r", label: "Reject" }];

/** How long git may take to say what a commit holds. */
const COMMIT_READ_MS = 20_000;

/** How many problems are listed before the rest are counted. */
const PROBLEMS_SHOWN = 10;

interface CommitParsed {
	message: string;
	isAmend: boolean;
	/** Where the commit runs; absent when it cannot be told. */
	dir?: string;
	/** The pathspecs whose changes it stages as it is made (`commitStages`). */
	stages?: readonly string[];
	/**
	 * Whether its message can't be read here, as one git reuses or
	 * reads from a pipe: it is read against its machine's list for
	 * what it takes, and nothing else is reviewed of it.
	 */
	unsaid?: boolean;
	/**
	 * The commits its call makes after it, on a machine whose config
	 * tells a list for commits bound for a public remote: each is read
	 * against the list as this one is, and nothing else of them is
	 * reviewed, as nothing was before.
	 */
	later?: readonly CommitToRead[];
}

/**
 * Guardian that intercepts git commit commands and presents the
 * message for review.
 *
 * Built as a factory so the review closure can capture `pi` for
 * the prose gate's session-backed signature persistence.
 */
export function createCommitGuardian(
	pi: ExtensionAPI,
): CommandGuardian<CommitParsed> {
	// What a commit the review let run is to say on its result.
	const saying = new WeakMap<CommitParsed, () => string>();
	return {
		detect(command) {
			return isCommitCommand(command);
		},

		parse(command, ctx) {
			// Resolve a `git commit -F <file>` too, so the gate still
			// sees the message even when the message lives in a file.
			const base = commitCwd(ctx);
			const dir = commitDirectory(command, base);
			const message = extractMessage(
				command,
				(path, shellBase) => readCommitFile(path, dir ?? shellBase),
				base,
			);
			const isAmend = /--amend\b/.test(command);
			// An amend that keeps its message is still shown: with no
			// message to read it once reached no review at all, and the
			// report is the only place the person reads that it amends.
			const stages = commitStages(command);
			// With no message to read there was nothing to review, until a
			// machine told a list for commits bound for a public remote:
			// what such a commit takes is read whatever words it carries.
			const unsaid = !message && !isAmend;
			const after = eachCommit(command).slice(1);
			let later: CommitToRead[] = [];
			if (unsaid || after.length > 0) {
				const told = toldPublicCommits();
				const tells = told.value !== undefined || told.unread !== undefined;
				if (unsaid && !tells) return null;
				if (tells) {
					later = after.map((call) => {
						const at = commitDirectory(call, base);
						const takes = commitStages(call);
						const words = extractMessage(
							call,
							(path, shellBase) => readCommitFile(path, at ?? shellBase),
							base,
						);
						return {
							dir: at,
							message: words ?? "",
							...(takes ? { stages: takes } : {}),
						};
					});
				}
			}
			return {
				message: message ?? "",
				isAmend,
				...(unsaid ? { unsaid } : {}),
				...(later.length > 0 ? { later } : {}),
				...(dir ? { dir } : {}),
				...(stages ? { stages } : {}),
			};
		},

		async review(
			parsed: CommitParsed,
			ctx: ExtensionContext,
			mode = "block",
		): Promise<GuardianResult> {
			// A commit bound for a remote its machine says is public is read
			// against the machine's list first: what the list names is
			// mended here by rewording, and after a push only by rewording
			// commits already signed. A machine that tells no list asks git
			// nothing. A list that can't be read holds no commit: the
			// commit's result says it went unread. Every commit the call
			// makes is read, each in its own folder with its own words.
			const exec = spawnExec({
				timeoutMs: COMMIT_READ_MS,
				...(ctx.signal ? { signal: ctx.signal } : {}),
			});
			const first: CommitToRead = {
				dir: parsed.dir,
				message: parsed.message,
				...(parsed.stages ? { stages: parsed.stages } : {}),
			};
			// What a commit takes is read outside any fence, so held to
			// where a fenced command couldn't have set what git runs
			// (tree-git.ts): elsewhere the read is refused, and the commit
			// with it.
			const reads = guardedExec(exec, gitRules);
			let unread: string | undefined;
			for (const commit of [first, ...(parsed.later ?? [])]) {
				const bound = await publicCommitObjection(
					exec,
					commit,
					undefined,
					reads,
				);
				if (bound && "refusal" in bound) {
					const refused = refusalUnder(
						GUARDS.publicCommit.name,
						{ block: true as const, reason: bound.refusal },
						"Commit bound for a public remote",
					);
					if (refused) return refused;
				}
				if (bound && "unread" in bound) unread ??= bound.unread;
			}
			if (parsed.unsaid) {
				if (unread) saying.set(parsed, () => unread);
				return ALLOW;
			}

			// A commit while the tree it lands from has errors, checked
			// now rather than remembered, is made, and its result names
			// them. It was refused once and went through when sent again;
			// the refusal gave the session the errors and nothing else,
			// which the result gives without holding the commit. Set to
			// block, it refuses. The guard has its own name, so it can be
			// switched without the commit panel.
			const found = await verificationFailing(parsed.dir, ctx.signal);
			const failing = found
				? sayUnder(
						GUARDS.commitVerification.name,
						found.refusal,
						"Committed while verification reports errors",
						found.said,
					)
				: {};
			if (failing.refusal) return failing.refusal;
			const { say } = failing;
			if (say || unread) {
				saying.set(parsed, () =>
					[unread, say?.()].filter((line) => line).join("\n\n"),
				);
			}

			// Prose violations in the message body. prose-standard governs
			// commit body tone, spelling and punctuation even though
			// commit-format owns structure; the gate relents on a repeat.
			const proseBlock = refusalUnder(
				GUARDS.prose.name,
				runProseGate(sessionGateDeps(ctx, pi), parsed.message),
				"Commit message prose",
			);
			if (proseBlock) return proseBlock;

			if (mode !== "block") {
				reportGuard({
					guard: GUARDS.commit.name,
					kind: "shown",
					title: parsed.isAmend ? "Amend Commit" : "Commit",
					body: commitReportBody(parsed.message, parsed.isAmend),
					notes: parsed.message
						? validationMarks(validate(parsed.message)).map((m) => m.text)
						: [],
				});
				return ALLOW;
			}

			// While the person is away the commit is held for their return
			// rather than waiting on a panel. Nothing is committed.
			const approval = approvalUnder(
				GUARDS.commit.name,
				parsed.isAmend ? "Amend Commit" : "Commit",
				() => commitReportBody(parsed.message, parsed.isAmend),
			);
			if (approval.kind === "go") return ALLOW;
			if (approval.kind === "held") {
				// With no person and no screen it is gated, not stalled, as
				// below: refused only where a panel would wait on nobody.
				if (approval.nobody && !ctx.hasUI) return ALLOW;
				return { block: true, reason: approval.reason };
			}

			// Without a UI the gate has done its job and there is no
			// panel to show; allow rather than block so headless and
			// subagent commits are gated, not stalled. A session bound
			// with no screen of pi's has a person reading it elsewhere,
			// who is asked there as they would be on pi's screen.
			if (!ctx.hasUI && !drawsNothing(ctx)) return ALLOW;

			const gate = {
				guard: GUARDS.commit.name,
				title: parsed.isAmend ? "Amend Commit" : "Commit",
				body: () => commitReportBody(parsed.message, parsed.isAmend),
			};
			const asked = await approval.asked((closer) =>
				promptGate(ctx, gate, {
					title: parsed.isAmend ? "Amend Commit" : "Commit",
					content: renderCommitContent(parsed.message, parsed.isAmend),
					actions: COMMIT_ACTIONS,
					closer,
				}),
			);
			if ("takenBack" in asked) return { block: true, reason: asked.takenBack };
			const result = asked.answer;

			if (!result) {
				return {
					block: true,
					reason: "User cancelled the commit review.",
				};
			}

			if (result.type === "redirect") {
				return formatRedirectBlock(
					result.note,
					`Original commit:\n${parsed.message}`,
				);
			}

			if (result.type === "action") {
				// Reject
				if (result.key === "r") {
					if (result.note) {
						return formatRedirectBlock(
							result.note,
							`Original commit:\n${parsed.message}`,
						);
					}
					return {
						block: true,
						reason:
							"User rejected the commit. Ask for guidance on the commit description.",
					};
				}

				// Enter (approve)
				if (result.note) {
					return formatRedirectBlock(
						result.note,
						`Original commit:\n${parsed.message}`,
					);
				}
				return ALLOW;
			}
			// A panel of actions answers no option; were one to, the commit
			// goes ahead, as no answer to stop it was given.
			return ALLOW;
		},

		said(parsed: CommitParsed): string | undefined {
			const say = saying.get(parsed);
			saying.delete(parsed);
			return say?.();
		},
	};
}

/** One validation mark: whether it passed and what it says. */
interface ValidationMark {
	ok: boolean;
	text: string;
}

/** The validation results as marks, shared by the panel and the report. */
export function validationMarks(v: CommitValidation): ValidationMark[] {
	const marks: ValidationMark[] = [
		v.subjectOk
			? { ok: true, text: `✓ ${v.subjectLength} chars` }
			: { ok: false, text: `⚠ ${v.subjectLength} chars (limit: 50)` },
	];
	if (v.bodyLongestLine > 0) {
		marks.push(
			v.bodyWrapOk
				? { ok: true, text: "✓ wrap" }
				: {
						ok: false,
						text: `⚠ line ${v.bodyLongestLineNum}: ${v.bodyLongestLine} chars`,
					},
		);
	}
	marks.push(
		v.conventionalOk
			? { ok: true, text: "✓ conventional" }
			: { ok: false, text: "⚠ not conventional" },
	);
	return marks;
}

/** What is said of an amend that carries no message of its own. */
const KEEPS_MESSAGE = "Amends the previous commit, keeping its message.";

/** The commit message as report markdown, fenced so it reads verbatim. */
export function commitReportBody(message: string, isAmend: boolean): string {
	if (message.trim() === "") return KEEPS_MESSAGE;
	const fenced = `\`\`\`text\n${message.trimEnd()}\n\`\`\``;
	return isAmend ? `${fenced}\n\nAmends the previous commit.` : fenced;
}

/**
 * What a commit landing from a tree verification finds failing when
 * asked now is told, or undefined when nothing is: the refusal for a
 * guard set to block, and the line its result carries otherwise. An
 * off guard is not asked, so it costs nothing.
 */
async function verificationFailing(
	dir: string | undefined,
	signal: AbortSignal | undefined,
): Promise<{ refusal: GuardianBlock; said: string } | undefined> {
	// The one guard that does not run when off: its check runs the
	// project's checker, and off is the person saying stop paying for it,
	// so there is nothing seen to report.
	if (guardMode(GUARDS.commitVerification.name) === "off") return undefined;
	const failure = await currentVerificationFailure({
		...(dir ? { dir } : {}),
		...(signal ? { signal } : {}),
	});
	if (!failure) return undefined;
	const shown = failure.problems.slice(0, PROBLEMS_SHOWN);
	const more = failure.problems.length - shown.length;
	const where = dir ?? "the trees this session changed";
	const problems = [
		...shown.map((p) => `- ${p}`),
		...(more > 0 ? [`- and ${more} more`] : []),
	];
	return {
		refusal: {
			block: true,
			reason: [
				`Verification finds errors in ${where}, checked just now:`,
				...problems,
				// The way on past a report the agent judges wrong is the
				// guard mode's to say, not a slash command for the person:
				// asking Joel to clear a guard once cost him a stop in the
				// middle of a publish.
				"Fix them, then commit again.",
			].join("\n"),
		},
		// Said before git runs, so it claims no commit: a hook may still
		// refuse it, and the same command may go on to push.
		said: [
			`Verification finds errors in ${where}, checked just before this commit ran:`,
			...problems,
			"The command was not held for them. Fix them, in a commit after this one if it was made, or say they are known.",
		].join("\n"),
	};
}

function renderValidation(v: CommitValidation, theme: Theme): string {
	const dot = theme.fg("dim", " · ");
	const parts = validationMarks(v).map((m) =>
		theme.fg(m.ok ? "success" : "warning", m.text),
	);
	return ` ${parts.join(dot)}`;
}

/** Render a commit message as gate content lines. */
function renderCommitContent(
	message: string,
	isAmend: boolean,
): (theme: Theme, width: number) => string[] {
	const lines = message.split("\n");
	const subject = lines[0] || "";
	const bodyLines = lines.length > 2 ? lines.slice(2) : [];
	const validation = validate(message);

	return (theme, _width) => {
		if (message.trim() === "") {
			return [theme.fg("warning", ` ⚠ ${KEEPS_MESSAGE}`)];
		}
		const out: string[] = [];

		out.push(theme.fg("text", ` ${subject}`));

		if (bodyLines.length > 0) {
			out.push("");
			for (const line of bodyLines) {
				out.push(` ${theme.fg("text", line)}`);
			}
		}

		if (isAmend) {
			out.push("");
			out.push(theme.fg("warning", " ⚠ Amends previous commit"));
		}

		out.push("");
		out.push(renderValidation(validation, theme));

		return out;
	};
}
