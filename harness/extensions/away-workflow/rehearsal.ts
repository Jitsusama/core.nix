/**
 * A session learns as it starts whether it was started as a
 * rehearsal, says so in its log and is told so.
 *
 * The asking goes to the session's node
 * (lib/internal/session/rehearsal.ts) as the session starts and the
 * start waits for the answer, as it waits to learn whether it has no
 * person (no-person.ts): what a start says from before, as its kept
 * wants are, is then said marked. Each run waits for it too, which
 * costs nothing once the node has answered and asks again where it
 * had not.
 *
 * The two words are asked for side by side ({@link learnsStart}):
 * each gives a start whose line its node has not kept yet the same
 * few seconds, and a start waits them once.
 *
 * Once learnt, the log says it in an entry of its own
 * (`session-rehearsal`), written once a session and before anything
 * the session asks: a count of asks read from logs then tells a
 * rehearsal's apart from its first. The session is told with the run
 * that follows, once too, in a message of the same name: that
 * nothing it asks reaches a person, what is refused it, and that a
 * real need goes to the cell that asked for its work.
 *
 * A line the person types in a rehearsal's window lifts the word
 * for that session, at once and for good. A typed line is what the
 * log marks `harness-typed` from the terminal: one pi's editor sent,
 * and no prompt its command line started it with
 * (lib/internal/session/start-line.ts), which is how a rehearsal is
 * given its work. On the first, before anything else is done with
 * it, the log says so in an entry of its own
 * (`session-rehearsal-lifted`), once a log, and each ask that stands
 * is said again, which is then said as any session's: the person's
 * machine serves it as theirs under the name it had. The session is
 * told with the run that follows, in a message of the same name,
 * unless it was never told it was a rehearsal. Every later start of
 * that log, by a reload, a resume, a carry or a fork, reads the entry
 * before it asks its node and is no rehearsal whatever the node
 * says; a log that says none, opened in the same process, has the
 * node's word again. A line typed before the node has answered lifts
 * the word the node then says, and the log says the lift alone.
 *
 * This must hear a line before any other extension does, so nothing
 * reads the session as a rehearsal while it handles the line that
 * ended one: pi runs each extension's hooks in the order of their
 * folders' names and no folder before this one hears a line, as
 * `tests/package/runtime/the-lift-hears-a-line-first.test.ts` holds,
 * and the workflow loads this before all else of its own.
 *
 * Nothing proves whose hand typed, and nothing asks: pi says only
 * that its editor sent the line, so keys a program writes to the
 * window lift the word as the person's do. No road here is fed that
 * way, and a wrong lift shows a row on the person's list and loses
 * nothing.
 *
 * A session with no node to ask, and one under a host, asks nothing
 * and is never a rehearsal.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted } from "../../lib/core/session/index.ts";
import {
	learnRehearsal,
	REHEARSAL_ENTRY,
	REHEARSAL_LIFTED_ENTRY,
	REHEARSAL_LIFTED_TOLD,
	REHEARSAL_TOLD,
	rehearsalHere,
	rehearsalLifted,
	rehearsalLiftedAs,
} from "../../lib/internal/session/rehearsal.ts";
import { startsLine } from "../../lib/internal/session/start-line.ts";
import { getLastEntry } from "../../lib/internal/session/state.ts";
import { sessionWants } from "../../lib/internal/session/wants.ts";
import { startRehearsal, startUnattended } from "../../lib/mesh/started-own.ts";
import { learnsNoPerson } from "./no-person.ts";

/** Whether the log of `ctx`'s session says already that it is a rehearsal. */
function logged(ctx: ExtensionContext): boolean {
	return getLastEntry(ctx, REHEARSAL_ENTRY) !== undefined;
}

/** Whether the log of `ctx`'s session says already that a typed line lifted the word. */
function loggedLift(ctx: ExtensionContext): boolean {
	return getLastEntry(ctx, REHEARSAL_LIFTED_ENTRY) !== undefined;
}

/** Where this reader keeps what a command line's prompts have yet to send on. */
const START_LEFT = "agentic-harness.pi/start-prompts-left-to-lift";

/** One asking of a node about this session's start. */
type Ask = (socket: string) => Promise<boolean | undefined>;

/**
 * Learn all a session's node says of its start that changes how it
 * asks, before all else of its start: that it has no person, and
 * that it is a rehearsal. The rehearsal's word is asked for first
 * and waited on last: a node keeps a start's line a moment after the
 * start's program runs, each asking gives a start with no line yet
 * its few seconds, and asked one after the other a start with none
 * for good would wait them twice. `argv` is what the process was
 * started with, after its program's name: a prompt among it is no
 * line typed in the session's window.
 */
export function learnsStart(
	pi: ExtensionAPI,
	env: NodeJS.ProcessEnv = process.env,
	noPerson: Ask = startUnattended,
	rehearsal: Ask = startRehearsal,
	argv: readonly string[] = process.argv.slice(2),
): void {
	// Bound once the rehearsal's learner is loaded, after no-person's.
	let begin = (): void => {};
	pi.on("session_start", () => begin());
	pi.on("before_agent_start", () => begin());
	learnsNoPerson(pi, env, noPerson);
	begin = learnsRehearsal(pi, env, rehearsal, argv);
}

/**
 * Ask as the session starts, and have each run wait for the answer;
 * where the node says the start is a rehearsal, say so in the log
 * once, and tell the session with the run that follows. A line typed
 * in the session's window lifts the word: the log says that once
 * too, each ask that stands is said again, and the session is told.
 * Answers a way to begin the asking ahead of this learner's turn,
 * which the turn then waits on and asks no second time.
 */
export function learnsRehearsal(
	pi: Pick<ExtensionAPI, "on" | "appendEntry" | "events">,
	env: NodeJS.ProcessEnv = process.env,
	ask: Ask = startRehearsal,
	argv: readonly string[] = process.argv.slice(2),
): () => void {
	// Which word the session is still to be told: that it is a
	// rehearsal, once its log is, or that a typed line lifted that.
	let untold: "rehearsal" | "lifted" | undefined;
	// An asking begun ahead of this learner's turn.
	let begun: Promise<boolean> | undefined;
	// Say a lift in the log, once a log. A session not yet told it was
	// a rehearsal is told neither word; one never told is not told now.
	const saysLift = (ctx: ExtensionContext) => {
		if (!rehearsalLifted() || loggedLift(ctx)) return;
		pi.appendEntry(REHEARSAL_LIFTED_ENTRY, { lifted: true });
		if (untold === "rehearsal") untold = undefined;
		else if (logged(ctx)) untold = "lifted";
	};
	const learn = async (ctx: ExtensionContext) => {
		await (begun ?? learnRehearsal(env, ask));
		begun = undefined;
		// A line typed before the node answered lifted the word it says.
		saysLift(ctx);
		// Read after the asking: a start with no person is no rehearsal.
		if (!rehearsalHere() || logged(ctx)) return;
		pi.appendEntry(REHEARSAL_ENTRY, { rehearsal: true });
		untold = "rehearsal";
	};
	pi.on("session_start", async (event, ctx) => {
		// What the log says of a lift is read before the node is asked,
		// and wins over it. A log that says none has the node's word,
		// but for the one a reload goes on with, whose process may hold
		// a lift its log is still to say.
		if (loggedLift(ctx)) rehearsalLiftedAs(true);
		else if (event.reason !== "reload") rehearsalLiftedAs(false);
		await learn(ctx);
	});
	pi.on("input", (event, ctx) => {
		if (hosted() || event.source !== "interactive") return;
		// Asked of every such line, so a start's prompts are counted off.
		if (startsLine(START_LEFT, event, argv)) return;
		const marked = rehearsalHere();
		rehearsalLiftedAs(true);
		saysLift(ctx);
		// Each ask that stands, said again: unmarked from here.
		if (marked && ctx.hasUI) sessionWants().bind(pi.events);
	});
	pi.on("before_agent_start", async (_event, ctx) => {
		await learn(ctx);
		if (untold === undefined) return undefined;
		const lifted = untold === "lifted";
		untold = undefined;
		return {
			message: {
				customType: lifted ? REHEARSAL_LIFTED_ENTRY : REHEARSAL_ENTRY,
				content: lifted ? REHEARSAL_LIFTED_TOLD : REHEARSAL_TOLD,
				display: true,
			},
		};
	});
	return () => {
		begun = learnRehearsal(env, ask);
	};
}
