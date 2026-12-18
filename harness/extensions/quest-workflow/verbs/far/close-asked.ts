/**
 * A close asked of the machine that keeps the hypha, by its node's
 * act: how it is asked, and what each way it ends comes to.
 *
 * A cell on one machine asks for a cell on another, whose hypha is
 * kept on a third: the asker's own machine holds no record of it, so
 * its `hypha autolyse` there closes nothing. Until this road, the
 * refusal told it to ask a session on the keeping machine, and every
 * cell that ended cost such a session a turn. A machine that keeps
 * hyphae for others now declares the act `hypha-close`, whose program
 * judges and closes there with no session asked
 * (./there/closed.ts), and this is the asking side: `mycelium act
 * hypha-close --on MACHINE --input`, fed one line saying which hypha
 * and which close.
 *
 * Nothing here says who asks. The asking machine's node proves the
 * session's address and the keeping machine's node hands it to the
 * program; whether that address may close is judged there.
 *
 * It ends one of four ways. That machine did it, or said what it
 * would do, in its own words. That machine refused it, in its own
 * words, and nothing changed. Its answer was cut, so whether it
 * closed is not known: it closes nothing twice, so asking again
 * mends it. Or nothing was asked there at all, and the session is
 * told to ask a session on that machine, as before: this session is
 * fenced strict, which asks its node for no act; that machine
 * declares no such act, or takes none from this one; or this
 * machine's `mycelium` is from before an act was fed anything.
 */

import { setTimeout as waited } from "node:timers/promises";
import {
	mycelium,
	type NodeRan,
} from "../../../../lib/internal/machine/node.ts";
import { SANDBOX_VARIABLE } from "../../../../lib/internal/sandbox/sandbox.ts";
import {
	ASK_MOST_BYTES,
	answerFrom,
	askLine,
	CLOSE_ACT,
	type CloseAnswer,
	type CloseAsk,
	ENDS,
} from "./there/wire.ts";

/** Runs `mycelium` with `words`, feeding it `input`, and says how it ended. */
export type ActRoad = (
	words: readonly string[],
	signal: AbortSignal | undefined,
	input: string,
) => Promise<NodeRan>;

/** How long one ask of the keeping machine may take. */
const ASK_WALL_MS = 3 * 60_000;

/** The most an answer is: one line of that machine's words. */
const ANSWER_MOST_BYTES = 64 * 1024;

/** How often a machine busy with another's close is asked, and how far apart. */
const ASKS_MOST = 4;
const ASK_AGAIN_MS = 5_000;

/** How `mycelium act` ends where no act ran, its reason in one line. */
const ENDS_REFUSED = 255;

/** How `mycelium` ends where it reads no such words, by either of its codes. */
const ENDS_UNREAD: readonly number[] = [2, 64];

/** What a refusal mended by asking again says, in the node's words. */
const ASK_AGAIN = "ask it again";

/** What a run that found no program to start says. */
const NO_PROGRAM = "ENOENT";

/** What the program's own line opens with. */
const PROGRAM = "pi-hypha-close-at-home: ";

/** The most of another machine's line that is said. */
const QUOTE_MOST = 600;

/** How the program ends where it changed nothing and says why. */
const PROGRAM_ENDS: readonly number[] = Object.values(ENDS);

/** How an ask of the keeping machine ended. */
export type AskedThere =
	/** That machine answered: what it did, or would do. */
	| { readonly answer: CloseAnswer }
	/** That machine's program refused, in its words; nothing changed. */
	| { readonly refused: string }
	/** Whether it closed is not known. */
	| { readonly unknown: string }
	/** Nothing was asked there, and why, where there is a why to say. */
	| { readonly unasked: string | undefined };

/** One line of another machine's words, short enough to say. */
function quoted(said: string): string {
	const line = said
		.replace(/^mycelium(?: act)?: /u, "")
		.replace(/\s+/g, " ")
		.trim();
	return line.length <= QUOTE_MOST
		? line
		: `${line.slice(0, QUOTE_MOST - 3)}...`;
}

/**
 * This session's road to its node's acts, or nothing for a session
 * fenced strict, which asks its node for none.
 */
export function actRoad(
	env: NodeJS.ProcessEnv = process.env,
): ActRoad | undefined {
	if (env[SANDBOX_VARIABLE]?.trim() === "strict") return undefined;
	return (words, signal, input) =>
		mycelium(
			words,
			{ wallMs: ASK_WALL_MS, mostBytes: ANSWER_MOST_BYTES },
			signal,
			input,
		);
}

/** What one run of the act came to, or nothing where it is to be asked again. */
function endedAs(ran: NodeRan, last: boolean): AskedThere | undefined {
	if (ran.code === 0) {
		const answer = answerFrom(ran.stdout);
		return answer === undefined
			? { unknown: "its answer did not arrive whole" }
			: { answer: { did: answer.did, said: quoted(answer.said) } };
	}
	const line = ran.stderr.trim().split("\n").pop() ?? "";
	if (ran.code !== null && PROGRAM_ENDS.includes(ran.code)) {
		// Only a line the program wrote is its refusal: anything else
		// that ends so is a program that never said what it did.
		return line.startsWith(PROGRAM)
			? { refused: quoted(line.slice(PROGRAM.length)) }
			: { unknown: `it ended ${ran.code} and said nothing this reads` };
	}
	if (ran.code === ENDS_REFUSED) {
		if (ran.stderr.includes(ASK_AGAIN) && !last) return undefined;
		return { unasked: `its node says: ${quoted(line).replace(/\.$/u, "")}` };
	}
	if (ran.code !== null && ENDS_UNREAD.includes(ran.code)) {
		return {
			unasked:
				"this machine's mycelium is from before an act could be fed anything",
		};
	}
	if (ran.code === null && ran.stderr.includes(NO_PROGRAM)) {
		return { unasked: "this session finds no mycelium to ask its node by" };
	}
	return {
		unknown:
			ran.code === null
				? "the ask was stopped before it answered"
				: `the ask ended ${ran.code}`,
	};
}

/**
 * Ask `machine`, which keeps the hypha, for `ask` by `road`, again a
 * few times where it is busy with another's.
 */
export async function askedThere(
	road: ActRoad,
	machine: string,
	ask: CloseAsk,
	signal?: AbortSignal,
	pause: (ms: number, signal?: AbortSignal) => Promise<unknown> = (ms, stop) =>
		waited(ms, undefined, stop ? { signal: stop } : {}),
): Promise<AskedThere> {
	const line = askLine(ask);
	if (Buffer.byteLength(line) > ASK_MOST_BYTES) {
		return { unasked: "the reason is longer than that machine is fed" };
	}
	const words = ["act", CLOSE_ACT, "--on", machine, "--input"];
	for (let asks = 1; ; asks++) {
		const ended = endedAs(await road(words, signal, line), asks >= ASKS_MOST);
		if (ended !== undefined) return ended;
		await pause(ASK_AGAIN_MS, signal);
	}
}
