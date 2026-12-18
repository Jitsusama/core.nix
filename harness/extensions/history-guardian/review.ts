/**
 * History guardians, one per severity.
 *
 * A risky command (rebase, stash drop, leased force push) can be
 * undone with some effort, so by default it is reported and runs. An
 * irrecoverable one (reset --hard, clean -f, branch -D, checkout -- .,
 * a bare force push) cannot. A bare force push has a safe form the
 * gate can apply itself, so it is leased and reported. A hard reset, a
 * checkout of every path and a forced branch delete lose something a
 * ref can keep, and a forced clean loses files that can be moved, so
 * by default each runs behind a step that keeps it and says how to
 * bring it back (`aside.ts`); refusing them held work the person had
 * asked for and gave them the command to run by hand. What is left
 * is refused every time with the safe form named: a command written
 * where the step can't go. Set to block, all of them are refused as
 * before.
 *
 * Git's upkeep (a gc, a prune, a repack) is refused too where it
 * would act on a store several trees share, and nowhere else
 * (`upkeep.ts`): no copy can be kept of what it drops there.
 * Shallow fetches are refused even before a second tree is cut.
 *
 * Each segment of a chained command is judged on its own, since core
 * reports only the first pattern a whole command matches and a rebase
 * chained before a reset would otherwise hide the reset.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	asksShallow,
	type DestructiveMatch,
	detectDestructiveCommand,
} from "../../lib/core/internal/guardian/history-gate.ts";
import { approvalUnder, keepUnder } from "../../lib/guardian/apply.ts";
import { promptGate } from "../../lib/guardian/gate-prompt.ts";
import { formatRedirectBlock } from "../../lib/guardian/redirect.ts";
import { reportGuard } from "../../lib/guardian/report.ts";
import {
	ALLOW,
	type CommandGuardian,
	type GuardianResult,
} from "../../lib/guardian/types.ts";
import { GUARDS } from "../../lib/internal/guardian/guards.ts";
import { stripHeredocBodies, stripShellData } from "../../lib/shell/index.ts";
import { renderMarkdown } from "../../lib/ui/content-renderer.ts";
import { count } from "../../lib/ui/count.ts";
import {
	type Misplaced,
	misplacedOn,
	type SetAside,
	setAside,
} from "./aside.ts";
import {
	type StoreUpkeep,
	startsWith,
	storeUpkeep,
	upkeepNamed,
	upkeepRefused,
} from "./upkeep.ts";

const DESTRUCTIVE_ACTIONS = [{ key: "r", label: "Reject" }];

/** Where one shell command ends and the next begins. */
const SEGMENT_BREAK = /&&|\|\||[;|\n]/;

/** What the history guardians found in one command. */
export interface HistoryFindings {
	/** The command as it was given. */
	readonly command: string;
	/** One match per segment that matched, in order. */
	readonly matches: readonly DestructiveMatch[];
	/** Where the session runs it, where that is known. */
	readonly cwd?: string;
	/** The upkeep on it that would act on a store several trees share. */
	readonly upkeep?: StoreUpkeep;
	/** Whether the line asks for a cut in the history git fetches. */
	readonly shallow?: boolean;
}

/**
 * Every history match in a command, segment by segment. Matching runs
 * on the command with quoted data and heredoc bodies stripped, so a
 * message that mentions a command is not mistaken for it.
 */
export function findHistoryMatches(command: string): DestructiveMatch[] {
	const visible = stripShellData(stripHeredocBodies(command));
	const matches: DestructiveMatch[] = [];
	for (const segment of visible.split(SEGMENT_BREAK)) {
		const match = detectDestructiveCommand(segment.trim());
		if (match) matches.push(match);
	}
	return matches;
}

function findingsOf(
	command: string,
	severity: DestructiveMatch["severity"],
): HistoryFindings | null {
	const matches = findHistoryMatches(command).filter(
		(m) => m.severity === severity,
	);
	return matches.length > 0 ? { command, matches } : null;
}

/** The command with every rewritable segment replaced, or null. */
export function rewriteAll(findings: HistoryFindings): string | null {
	let command = findings.command;
	for (const match of findings.matches) {
		if (!match.rewrite || !command.includes(match.command)) return null;
		command = command.replace(match.command, match.rewrite);
	}
	return command;
}

function explain(findings: HistoryFindings, title: string): string {
	return [
		`**${title}**`,
		"",
		"```bash",
		findings.command,
		"```",
		"",
		...findings.matches.map(
			(m) => `- ${m.description}${m.remedy ? ` ${m.remedy}` : ""}`,
		),
	].join("\n");
}

/** Guardian for history rewrites that can be undone with effort. */
export const riskyHistoryGuardian: CommandGuardian<HistoryFindings> = {
	detect(command) {
		return findingsOf(command, "risky") !== null;
	},

	parse(command) {
		return findingsOf(command, "risky");
	},

	async review(
		parsed: HistoryFindings,
		ctx: ExtensionContext,
		mode = "block",
	): Promise<GuardianResult> {
		const title = "Risky Command";
		const markdown = explain(parsed, title);
		if (mode !== "block") {
			reportGuard({
				guard: GUARDS.history.name,
				kind: "shown",
				title,
				body: markdown,
			});
			return ALLOW;
		}

		// Switched to block and the person away: the command waits for
		// their return rather than on a panel. Nothing runs.
		const approval = approvalUnder(GUARDS.history.name, title, () => markdown);
		if (approval.kind === "go") return ALLOW;
		if (approval.kind === "held")
			return { block: true, reason: approval.reason };
		// Bound with no screen of pi's, it is said to the window its
		// person reads the session from, and answered there.
		const gate = { guard: GUARDS.history.name, title, body: () => markdown };
		const asked = await approval.asked((closer) =>
			promptGate(ctx, gate, {
				title,
				content: (theme, width) =>
					renderMarkdown(`⚠ ${markdown}`, theme, width),
				actions: DESTRUCTIVE_ACTIONS,
				closer,
			}),
		);
		if ("takenBack" in asked) return { block: true, reason: asked.takenBack };
		const result = asked.answer;

		const context = `Original command:\n${parsed.command}`;
		if (!result) {
			return { block: true, reason: "User cancelled the command review." };
		}
		if (result.type === "redirect") {
			return formatRedirectBlock(result.note, context);
		}
		if (result.type === "action") {
			if (result.note) return formatRedirectBlock(result.note, context);
			if (result.key === "r") {
				return { block: true, reason: `User blocked: ${parsed.command}` };
			}
			return ALLOW;
		}
		// A panel of actions answers no option; were one to, the command
		// runs, as no answer to stop it was given.
		return ALLOW;
	},
};

/**
 * The command with its force pushes leased and a set-aside step before
 * every other match, or null where any match has neither.
 */
export function keptFirst(findings: HistoryFindings): SetAside | null {
	let command = findings.command;
	for (const match of findings.matches) {
		if (match.keeps !== undefined) continue;
		if (!match.rewrite || !command.includes(match.command)) return null;
		command = command.replace(match.command, match.rewrite);
	}
	return setAside(command, findings.matches, findings.cwd);
}

/**
 * What is said of the commands on a line that throw work away where
 * no step can go, or nothing where there is none: `ends` is how the
 * sentence closes, for a call yet to run or one that has.
 */
function notKept(asWritten: number, ends: string): string {
	if (asWritten === 0) return "";
	const one = asWritten === 1;
	return ` ${count(asWritten, "command")} ${ends
		.replace("THROWS", one ? "throws" : "throw")
		.replace("IS", one ? "is" : "are")
		.replace("RUNS", one ? "runs" : "run")}`;
}

/**
 * A git verb that may throw away uncommitted work without being one
 * the guard refuses. Which do is read from their words, in `parse`.
 */
const MAY_DISCARD = /\bgit\s+(?:restore|checkout|switch|reset)\b/;

/** What the person is shown of a call the step was put before. */
const keptBody = ({ call, asWritten }: SetAside) =>
	`\`\`\`bash\n${call}\n\`\`\`\n\nWhat this throws away is kept by the step before it, which says the command that brings it back: uncommitted work in tracked files and a branch's tip under \`refs/kept-aside/\`, the untracked files a clean removes moved into the repository's own \`kept-aside/\` folder.${notKept(asWritten, NOT_KEPT_AHEAD)}`;

/** How {@link notKept} closes of a call yet to run. */
const NOT_KEPT_AHEAD =
	"here that THROWS work away IS written where no step can go, and RUNS with no copy kept.";

const DESTRUCTIVE_TITLE = "Destructive Command";

/**
 * What the result of a call says once a set-aside step ran before it,
 * `asWritten` of its commands having run with no copy kept.
 */
const keptSaid = (asWritten: number) =>
	`History guard: a step ran first that keeps what the command after it throws away, and where it kept anything the output names the command that brings it back.${notKept(asWritten, "on this line that THROWS work away ran as written, with no copy kept, being written where no step can go.")} The`;

/** The rest of what {@link keptSaid} says: where what is kept lies. */
const KEPT_WHERE =
	" The uncommitted work in tracked files and a deleted branch's tip are kept under a ref: `git for-each-ref refs/kept-aside` lists every one kept in this repository. The untracked files a forced clean removes are moved into `kept-aside/` in the repository's own folder. Untracked files a reset or checkout overwrites are not kept.";

/** What a refusal gives, said where the guard could have kept a copy. */
const REFUSAL_GIVES =
	"What this gives: work no commit holds is not thrown away with no copy kept. A `git reset --hard`, `git checkout -- .`, `git branch -D` or `git clean -f` has its copy kept first and runs when it is a plain step: first on the line or after `&&`, `;` or a newline, with no variable set on the step itself, nothing substituted into its own words and no group or loop around it. What the rest of the line holds changes nothing. A pattern among a clean's words goes in quotes, so git reads it and not the shell.";

/** How a refusal opens where nothing says how the line would run. */
const CANT_BE_UNDONE = "History guard: this cannot be undone once it runs.";

/**
 * How a refusal opens where the line would run with its commands
 * written another way: what to write comes first, since a session
 * reads a refusal's first words and sends the line again by them.
 * It promises nothing of the line so written: one thing is said of
 * each command, and another may still stand in its way.
 */
function misplacedSaid(misplaced: readonly Misplaced[]): string {
	const each = misplaced.map(
		({ text, why, way }) =>
			`\`${text}\` ${why}, so no step can go before it to keep a copy: ${way}.`,
	);
	return `History guard: nothing on this line ran. ${[...new Set(each)].join(" ")}`;
}

/**
 * The calls a set-aside step was put before, each with how many of
 * its commands ran with no copy kept.
 */
const keptAhead = new WeakMap<HistoryFindings, number>();

/** Detection sees no quoted data. Parse reads the flags in full. */
const MAY_FETCH = /\bgit\b[^;&|\n]*\b(?:fetch|pull|clone|submodule)\b/;

const FULL_HISTORY =
	"Drop the shallow options and name the ref you need, for example `git fetch origin main`. To limit the output, use `git log -n 10` after fetching.";

/** Guardian for history commands that cannot be brought back. */
export const destructiveHistoryGuardian: CommandGuardian<HistoryFindings> = {
	detect(command) {
		return (
			findingsOf(command, "irrecoverable") !== null ||
			MAY_DISCARD.test(command) ||
			MAY_FETCH.test(command) ||
			upkeepNamed(command).length > 0
		);
	},

	parse(command, ctx) {
		const cwd = ctx?.cwd;
		const upkeep = storeUpkeep(command, cwd, startsWith(ctx));
		const found = findingsOf(command, "irrecoverable");
		const shallow = asksShallow(command);
		if (!found && !upkeep && !shallow && setAside(command, [], cwd) === null)
			return null;
		return {
			...(shallow ? { shallow } : {}),
			...(found ?? { command, matches: [] }),
			...(cwd === undefined ? {} : { cwd }),
			...(upkeep ? { upkeep } : {}),
		};
	},

	async review(
		parsed: HistoryFindings,
		_ctx: ExtensionContext,
		mode = "block",
	): Promise<GuardianResult> {
		const guard = GUARDS.historyDestructive.name;
		if (parsed.shallow) {
			const { refusal } = keepUnder(
				guard,
				{
					title: "Shallow Git History",
					reason:
						"History guard: nothing on this line ran. A shallow fetch hides older commits from every worktree of the repository.",
					gives: FULL_HISTORY,
					blocked: FULL_HISTORY,
				},
				() => undefined,
			);
			if (refusal) return refusal;
		}
		// Upkeep of a shared store also refuses the whole
		// line and no step keeps a copy of what it drops. Off alone lets
		// it by, the person shown it, and the rest is then read as ever.
		if (parsed.upkeep) {
			const { refusal } = keepUnder(
				guard,
				upkeepRefused(parsed.upkeep),
				() => undefined,
			);
			if (refusal) return refusal;
		}
		// Nothing here that can't be undone: only work a command throws
		// away in the files it names, which was never refused. The step
		// keeps it in any mode but off, and nothing is held.
		if (parsed.matches.length === 0) {
			const aside =
				mode === "off" ? null : setAside(parsed.command, [], parsed.cwd);
			if (aside === null) return ALLOW;
			reportGuard({
				guard,
				kind: "fixed",
				title: "Keeps a copy first",
				body: keptBody(aside),
			});
			keptAhead.set(parsed, aside.asWritten);
			return { rewrite: aside.call };
		}
		if (mode === "off") {
			reportGuard({
				guard,
				kind: "waved",
				title: DESTRUCTIVE_TITLE,
				body: explain(parsed, DESTRUCTIVE_TITLE),
			});
			return ALLOW;
		}

		const leased = rewriteAll(parsed);
		if (leased) {
			// A lease changes no other command, so one beside it that
			// throws away uncommitted work takes its step as it would alone.
			const stepped = setAside(leased, [], parsed.cwd);
			const rewritten = stepped?.call ?? leased;
			const beside =
				stepped === null
					? ""
					: ` The uncommitted work a command beside it throws away is kept by the step before it, under \`refs/kept-aside/\`.${notKept(stepped.asWritten, NOT_KEPT_AHEAD)}`;
			reportGuard({
				guard,
				kind: "fixed",
				title: "Leased the force push",
				body: `\`\`\`bash\n${rewritten}\n\`\`\`\n\nA bare force push overwrites whatever the remote holds; the lease refuses when it has moved since the last fetch.${beside}`,
			});
			if (stepped !== null) keptAhead.set(parsed, stepped.asWritten);
			return { rewrite: rewritten };
		}

		const reasons = parsed.matches.map(
			(m) => `${m.command}: ${m.description}${m.remedy ? ` ${m.remedy}` : ""}`,
		);
		let asWritten = 0;
		// Only a guard that keeps copies runs the line written another
		// way, and only where every command on it has a copy to keep or
		// a lease to take.
		const mendable = parsed.matches.every(
			(m) => m.keeps !== undefined || m.rewrite !== undefined,
		);
		const misplaced =
			mode === "redirect" && mendable
				? misplacedOn(parsed.command, parsed.cwd)
				: [];
		const { kept, refusal } = keepUnder(
			guard,
			{
				title: DESTRUCTIVE_TITLE,
				reason: [
					misplaced.length > 0 ? misplacedSaid(misplaced) : CANT_BE_UNDONE,
					...reasons,
				].join("\n"),
				gives: REFUSAL_GIVES,
				blocked:
					"If the user wants it run as it is, they can run it themselves or switch the guard with `/guards history-destructive off`.",
			},
			() => {
				const aside = keptFirst(parsed);
				if (aside === null) return undefined;
				asWritten = aside.asWritten;
				return {
					call: aside.call,
					title: "Keeps a copy first",
					body: keptBody(aside),
				};
			},
		);
		if (kept === undefined) return refusal;
		keptAhead.set(parsed, asWritten);
		return { rewrite: kept };
	},

	said(parsed: HistoryFindings): string | undefined {
		const asWritten = keptAhead.get(parsed);
		return asWritten === undefined
			? undefined
			: `${keptSaid(asWritten)}${KEPT_WHERE}`;
	},
};
