/**
 * Guardian registration: wires a CommandGuardian into Pi's
 * tool_call event system.
 *
 * This is the single place in the codebase where command
 * rewriting (event.input.command mutation) occurs. All
 * guardians route through here.
 *
 * A command is read where it is written. A bash call's is its own. A
 * wait on the person may name checks: commands kept in the item and
 * run later, again and again, for its session or by the desktop's
 * daemon, with no tool call of their own and nobody there to ask. So
 * a check may only look: one a guardian would review, or can't read
 * whole, refuses the call as the wait is said, with or without a
 * screen and in any mode but off, and nothing is asked, mended or
 * said of it. Every guardian registered here reads them, another
 * package's too.
 *
 * Not held: a check is read once, as the wait is said, against the
 * session's folder and where its tools point then, and a script it
 * runs as that file stood. A check already kept, one another writer
 * of the waiting folder lays and one said by a session on older code
 * are never read. Of the gates that are no guardian (a build kept
 * off the person's machine, a typed push, a habit), only the one over
 * a session's ending reads a check; the rest read a bash call alone.
 */

import {
	type ExtensionAPI,
	type ExtensionContext,
	isToolCallEventType,
	type ToolCallEvent,
	type ToolCallEventResult,
} from "@earendil-works/pi-coding-agent";
import { record, register } from "../internal/guardian/registry.ts";
import { stripHeredocBodies, stripShellData } from "../shell/index.ts";
import { unfold, withoutHeredocs } from "../shell/unfold.ts";
import { blockIfUnsupported } from "./enforce.ts";
import { declareGuard, type GuardDeclaration, guardMode } from "./policy.ts";
import { reportGuard } from "./report.ts";
import { saidOnResults } from "./said.ts";
import type { CommandGuardian } from "./types.ts";

/**
 * A command a tool call holds: a bash call's own, with how a rewrite
 * of it is written back, or a wait's check, by the place naming it.
 */
type Held =
	| { readonly command: string; readonly rewrite: (to: string) => void }
	| { readonly command: string; readonly check: string };

/** The tool whose call names checks, and where each is in its input. */
const WAIT_TOOL = "mesh_wait";
const WAIT_CHECKS = ["doneWhen", "readyWhen"] as const;

/**
 * The commands `event` holds: a bash call's own, and the checks of a
 * wait that is not being settled. Any other call holds none.
 */
function commandsHeld(event: ToolCallEvent): Held[] {
	if (isToolCallEventType("bash", event)) {
		return [
			{
				command: event.input.command,
				rewrite: (to) => {
					(event.input as { command: string }).command = to;
				},
			},
		];
	}
	const input: Record<string, unknown> = event.input;
	if (event.toolName !== WAIT_TOOL || input.done === true) return [];
	return WAIT_CHECKS.flatMap((name): Held[] => {
		const when = input[name];
		if (typeof when !== "object" || when === null) return [];
		if (!("check" in when) || typeof when.check !== "string") return [];
		return [{ command: when.check, check: name }];
	});
}

/** Options for guardian registration. */
export interface RegisterGuardianOptions {
	/**
	 * The guard as the policy knows it. When given, it is declared and
	 * its resolved mode governs the pipeline: outside `block` an
	 * unreviewable shape goes through with a report, and the mode is
	 * handed to review, which reports rather than refuses under `off`.
	 * Without one the guardian behaves as it did before the policy,
	 * which is `block`.
	 */
	declaration?: GuardDeclaration;
	/**
	 * When provided, the guardian is skipped if this returns true.
	 * Checked before detect, so it short-circuits cheaply. Kept for
	 * guardians that predate the policy; a declared guard is switched
	 * off through the policy instead.
	 */
	bypass?: () => boolean;
	/**
	 * Display name for the guardian status registry. When set,
	 * the guardian's last-call outcome is tracked and surfaced
	 * in `/guards`. Optional so downstream packages
	 * that haven't been updated keep working.
	 */
	name?: string;
	/**
	 * Run the guardian even without a UI. Content-gating guardians
	 * (prose, sections) set this so subagents and headless runs are
	 * still blocked at authoring time; the guardian's own review
	 * skips the human panel when there is no UI and relies on the
	 * gate. Guardians that only present a human panel leave this
	 * off and stay skipped without a UI.
	 */
	enforceWithoutUI?: boolean;
	/**
	 * Hand detect the command whole, quoted text and heredoc bodies
	 * included. A guardian whose target is named in data, as a cloud
	 * project in a quoted flag or a script fed to `bash -s`, sets this;
	 * the rest detect on the skeleton, so a message that mentions a
	 * command is not mistaken for one.
	 */
	detectsData?: boolean;
	/**
	 * The guardian reads substitutions, subshells, brace groups and loops
	 * itself, so a command in those shapes goes to its review rather than
	 * being refused as one the gate can't read.
	 */
	readsShell?: boolean;
	/**
	 * The guardian reads what a command substitution holds as a line of
	 * its own. Detect is then handed the skeleton unfolded: the line with
	 * each substitution cut down to `$_`, a double-quoted word's too, then
	 * each substitution's own line, with the words a heredoc's opening
	 * line holds after its delimiter kept. So a command that stands only
	 * in a quoted substitution is detected, and one there in a shape the
	 * gate can't read is refused as it is outside one. Detect is asked
	 * of the skeleton as written too, since a word a substitution is
	 * joined to reads as another word once it is cut. Only a
	 * substitution's line that detect fires on is held to a shape the
	 * gate reads: one that names nothing the guardian holds runs what
	 * it ran before.
	 */
	readsSubstitutions?: boolean;
}

/**
 * A command as its guardian reads it: what detect is handed, the
 * skeleton as written where that is another, and the substitutions'
 * lines.
 */
interface Read {
	readonly detectable: string;
	readonly asWritten?: string;
	readonly within: readonly string[];
}

/** `command` as a guardian registered with `options` reads it. */
function readAs(
	command: string,
	options: RegisterGuardianOptions | undefined,
): Read {
	if (options?.detectsData) return { detectable: command, within: [] };
	if (!options?.readsSubstitutions) {
		const detectable = stripShellData(stripHeredocBodies(command));
		return { detectable, within: [] };
	}
	const { lines } = unfold(withoutHeredocs(command));
	return {
		detectable: lines.map(stripShellData).join("\n"),
		asWritten: stripShellData(stripHeredocBodies(command)),
		within: lines.slice(1),
	};
}

/**
 * Register a command guardian on Pi's tool_call event.
 *
 * Handles the full pipeline: detect → parse → review → apply.
 * If the review returns a rewrite, the command is mutated
 * before allowing execution. Blocks are returned directly. What the
 * guardian has to say of a call it let run rides that call's result.
 * A wait's check stops short of review: what would reach it is refused.
 */
export function registerGuardian<T>(
	pi: ExtensionAPI,
	guardian: CommandGuardian<T>,
	options?: RegisterGuardianOptions,
): void {
	const declaration = options?.declaration;
	if (declaration) declareGuard(declaration);
	const trackedName = options?.name ?? declaration?.name;
	if (trackedName) register(trackedName);
	const modeNow = () =>
		declaration ? guardMode(declaration.name) : ("block" as const);
	// What the guardian says of a call its review let run rides the
	// call's result.
	const say = saidOnResults(pi);
	const letRun = (toolCallId: string, parsed: T) => {
		const line = guardian.said?.(parsed);
		if (line !== undefined) say(toolCallId, line);
	};

	/**
	 * The refusal of a wait for its check at `place`, unless the guard
	 * is off. It says which check and how the item is still laid, since
	 * the call it refuses names much besides.
	 */
	const checkRefused = (
		place: string,
		unread?: "unread",
	): ToolCallEventResult | undefined => {
		if (modeNow() === "off") {
			if (trackedName) record(trackedName, { kind: "allowed" });
			return;
		}
		const guard = trackedName ? `the ${trackedName} guard` : "a guard";
		// One unread may change nothing, so its way on is its form.
		const why = unread ? "can't read whole" : "would review";
		const how = unread
			? "that check in a plain form, without command substitution, a subshell, a brace group or control flow"
			: "a check that changes nothing";
		const reason = `A wait's check is kept and run later, again and again, with nobody there to ask, so it may only look. Its ${place} check is one ${guard} ${why}. Nothing was kept: say the wait again with ${how}, or with ${place}: { by: "person" }.`;
		if (trackedName) record(trackedName, { kind: "blocked", reason });
		return { block: true, reason };
	};

	/**
	 * The refusal of a command in a shape the gate can't read, naming
	 * this guard and what it says it holds there, or nothing for a shape
	 * the gate reads.
	 */
	const unreadRefusal = ({ detectable, within }: Read, command: string) =>
		blockIfUnsupported(
			command,
			() => {
				const holds = guardian.unreadHolds?.(detectable, command);
				return {
					...(trackedName ? { guard: trackedName } : {}),
					...(holds === undefined ? {} : { holds }),
				};
			},
			within.filter((line) => guardian.detect(stripShellData(line))),
		);

	/** One command through the pipeline: its refusal, or nothing. */
	const reviewed = async (
		held: Held,
		toolCallId: string,
		ctx: ExtensionContext,
	): Promise<ToolCallEventResult | undefined> => {
		// A check's refusal needs no screen, and it is run later where
		// one may be.
		if (!("check" in held) && !ctx.hasUI && !options?.enforceWithoutUI) {
			if (trackedName) record(trackedName, { kind: "skipped", why: "no-ui" });
			return;
		}
		// An off guard still runs, so the person sees what it saw; only a
		// bypass, which predates the policy, skips it outright.
		const mode = modeNow();
		if (options?.bypass?.()) {
			if (trackedName)
				record(trackedName, { kind: "skipped", why: "bypassed" });
			return;
		}

		const command = held.command;
		const read = readAs(command, options);
		const detectable = read.detectable;
		const detected =
			guardian.detect(detectable) ||
			(read.asWritten !== undefined && guardian.detect(read.asWritten));
		if (!detected) {
			if (trackedName)
				record(trackedName, { kind: "skipped", why: "detect-miss" });
			return;
		}

		// A detected guardable command in a shape the gate cannot fully
		// parse. A blocking guard fails closed, since passing it would
		// skip the review it promised. Any other promised only to show
		// what it saw, so it says it could not and lets it run.
		const unsupported = options?.readsShell
			? undefined
			: unreadRefusal(read, command);
		// Unless the guardian reads enough of it to say it holds nothing
		// of its own, which counts as a line it never detected.
		if (unsupported && guardian.unreadGoes?.(detectable, command)) {
			if (trackedName)
				record(trackedName, { kind: "skipped", why: "detect-miss" });
			return;
		}
		// Or reads all of its own on it, which goes on to parse and review
		// as a command in a simple form does.
		const unread =
			unsupported && !guardian.unreadIsRead?.(detectable, command)
				? unsupported
				: undefined;
		if (unread && "check" in held) {
			return checkRefused(held.check, "unread");
		}
		if (unread) {
			if (mode === "block") {
				if (trackedName)
					record(trackedName, {
						kind: "blocked",
						reason: unread.reason,
					});
				return unread;
			}
			if (trackedName) {
				reportGuard({
					guard: trackedName,
					kind: "waved",
					title: "Ran without review",
					body: `This command is in a shape the gate cannot read, so it ran unreviewed.\n\n\`\`\`bash\n${command}\n\`\`\``,
				});
				record(trackedName, { kind: "allowed" });
			}
			return;
		}

		const parsed = guardian.parse(command, ctx);
		if (!parsed) {
			if (trackedName)
				record(trackedName, { kind: "skipped", why: "parse-null" });
			return;
		}
		if ("check" in held) return checkRefused(held.check);

		const result = await guardian.review(parsed, ctx, mode);
		if (!result) {
			if (trackedName) record(trackedName, { kind: "allowed" });
			letRun(toolCallId, parsed);
			return;
		}

		// The one sanctioned place a guardian rewrite is applied. The
		// history guardian uses it to turn a bare force push into a
		// leased one, and to keep a copy before a command that throws
		// work away.
		if ("rewrite" in result) {
			held.rewrite(result.rewrite);
			if (trackedName) record(trackedName, { kind: "rewritten" });
			letRun(toolCallId, parsed);
			return;
		}

		if (trackedName)
			record(trackedName, { kind: "blocked", reason: result.reason });
		return result;
	};

	pi.on(
		"tool_call",
		async (event, ctx): Promise<ToolCallEventResult | undefined> => {
			for (const held of commandsHeld(event)) {
				const refused = await reviewed(held, event.toolCallId, ctx);
				if (refused) return refused;
			}
			return undefined;
		},
	);
}
