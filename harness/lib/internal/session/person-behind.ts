/**
 * Whether a person is behind a session: whether what it does, it does
 * for somebody who asked it to.
 *
 * Asked where a session would act in the person's name, as a review
 * posted on a colleague's change is. The answer is of the session and
 * never of a line: what the person said, how they said it and by which
 * road it came are the session's to read, as they are for all its
 * other work. A gate that read their words for a phrase held reviews
 * they had asked for in other words, on other machines and a day
 * later, and asked them to type again each time.
 *
 * A person is behind a session where either holds:
 *
 * - its log holds a line of theirs, or the log it rolled from did
 *   (driven.ts, lib/mesh/own-window.ts): typed in its window or said
 *   to it from their launcher. Every turn the harness starts opens
 *   with its header, a spawn's and a sprout's first words too, so
 *   none of those is a line of theirs. What pi's command line handed
 *   it is whoever started pi's: a start writes what it was handed to
 *   the log ({@link START_HANDED}), so a pi started again by that log
 *   alone leaves the same words out. A roll says whether the person
 *   spoke in the log it left ({@link SPOKE_CARRY});
 * - its node says the person asked its start (lib/mesh/started-own.ts):
 *   at their own machine, or of a session that said they were
 *   behind it as it asked. That last is a session's word about
 *   itself and goes one start and no further ({@link handsOn}): a
 *   session started for their work is one they are behind, and one
 *   that session starts is not. Asked of a pi of its own alone: a
 *   host's node speaks of the host's start and of no
 *   conversation's.
 *
 * Never where the session runs for another's, as a subagent does, or
 * where its node says its start has no person (no-person.ts).
 *
 * A log from before starts were kept says nothing of its first words,
 * and a roll from before said only the mesh's mark, which counts a
 * start's words as a person's. Where a node can be asked who asked
 * the start, neither is read: such a log's first line is left out.
 *
 * What it is worth: a log is a file the session's own shell can write,
 * and a node's word is its reading of who asked at its socket. So this
 * is no proof of who asked, and what is done on it is written down
 * where the person can read it after
 * (lib/core/review/posting/posted.ts).
 */

import {
	hosted,
	type SessionRef,
	sessionSlot,
} from "../../core/session/index.ts";
import { drivenBeforeRoll } from "../../mesh/own-window.ts";
import {
	behindStart,
	type PersonAsked,
	type SaidBehind,
} from "../../mesh/started-own.ts";
import { workerSocket } from "../../mesh/worker-socket.ts";
import { namedToStarter } from "../quest/sessions/kept-seed.ts";
import { isRecord } from "../record.ts";
import type { NamedModel } from "./asked-models.ts";
import { isPersonsOwnText, userTextOf } from "./driven.ts";
import { type StartWords, startWords, takeStartWords } from "./first-prompt.ts";
import { noPersonHere } from "./no-person.ts";
import { rolledFrom } from "./rollover.ts";

/** The log entry that keeps what a command line handed a session. */
export const START_HANDED = "session-start-handed";

/** What a roll carries of whether the person spoke in the log it left. */
export const SPOKE_CARRY = "person-spoke";

/** Who is behind a session, by what says so. */
export type Behind =
	| {
			/** Its log holds a line of theirs, or the log it rolled from did. */
			readonly by: "line";
	  }
	| {
			/** Its node says they asked its start. */
			readonly by: "start";
			/** The machine whose node said so. */
			readonly from: string;
			/** The cell that said they were behind it as it asked the start. */
			readonly cell?: string;
			/** Which of their own programs asked, where a node proved one. */
			readonly surface?: string;
	  };

/**
 * Whether who is behind a session is its own to say with a start it
 * asks: its log holds a line of theirs, or they asked its start
 * themselves. Where a cell stands between them and its start, by
 * saying they were behind it, the word ends here. Nothing counts the starts between a session and a line of
 * theirs, so a word that passed from each to the next would let
 * every session grown from one line act in their name.
 */
export function handsOn(behind: Behind | undefined): boolean {
	return (
		behind !== undefined && (behind.by === "line" || behind.cell === undefined)
	);
}

/** How long a session's node gets to say who asked its start. */
const NODE_WITHIN_MS = 3_000;

/** What a session keeps of its node's word, for its life in this process. */
interface Kept {
	/** The node's word of who is behind the start, once it said one. */
	start?: PersonAsked | SaidBehind;
}

function kept(session: SessionRef): Kept {
	return sessionSlot<Kept>("pi:person-behind", session, () => ({}));
}

/** The socket of the node that can say who asked this pi's start. */
function nodeToAsk(env: NodeJS.ProcessEnv): string | undefined {
	return hosted() ? undefined : workerSocket(env);
}

/**
 * What pi's command line handed this process's start. A pi host's
 * command line is the host's own launch line and no conversation's
 * words, so a hosted process was handed none.
 */
function commandLine(): readonly string[] {
	return hosted() ? [] : process.argv.slice(2);
}

/** What each {@link START_HANDED} entry of `branch` keeps, oldest first. */
function handedIn(branch: readonly unknown[]): StartWords[] {
	return branch.flatMap((entry) => {
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== START_HANDED ||
			!isRecord(entry.data)
		) {
			return [];
		}
		const { first, files, later } = entry.data;
		return [
			{
				...(typeof first === "string" ? { first } : {}),
				files: files === true,
				later: Array.isArray(later)
					? later.filter((words) => typeof words === "string")
					: [],
			},
		];
	});
}

/**
 * What a start with the command line `args` writes under
 * {@link START_HANDED} to the log `branch`, or nothing where the log
 * keeps the same already. A log that holds no message yet is written
 * a start that handed nothing too, which says its first line was no
 * start's; one begun before starts were kept is written none.
 */
export function startHandedFor(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
): StartWords | undefined {
	const handed = startWords(args);
	const kept = handedIn(branch);
	const fresh = !branch.some(
		(entry) => isRecord(entry) && entry.type === "message",
	);
	const words = handed.first !== undefined || handed.later.length > 0;
	if (!(words || (fresh && kept.length === 0))) return undefined;
	const same = JSON.stringify(handed);
	return kept.some((start) => JSON.stringify(start) === same)
		? undefined
		: handed;
}

/**
 * The person's own lines in the log `branch`, oldest first. A line
 * `args`, pi's command line, handed it is whoever started pi's and is
 * none of theirs, nor is one an earlier start wrote down as handed.
 * With `doubted`, said where a node can be asked of the start, a log
 * that keeps no start has its first line left out.
 */
function personsLines(
	branch: readonly unknown[],
	args: readonly string[],
	doubted: boolean,
): string[] {
	const kept = handedIn(branch);
	const starts = [startWords(args), ...kept];
	let unread = doubted && kept.length === 0;
	return branch.flatMap((entry) => {
		const text = userTextOf(entry);
		if (text === undefined || !isPersonsOwnText(text)) return [];
		const first = unread;
		unread = false;
		return first ||
			starts.some((start) =>
				takeStartWords({ ...start, later: [...start.later] }, text),
			)
			? []
			: [text];
	});
}

/**
 * The newest line of the person's own in the log `branch`, read as
 * {@link personSpokeIn} reads one; none where it holds none, as in a
 * session only its node vouches for.
 */
export function personsNewestLine(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): string | undefined {
	return personsLines(branch, args, doubted).at(-1);
}

/**
 * Whether the person wrote a line of their own in the log `branch`
 * after its first `place` entries, read as {@link personSpokeIn} reads
 * the whole of it.
 */
export function personSpokeAfter(
	branch: readonly unknown[],
	place: number,
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	return (
		personsLines(branch, args, doubted).length >
		personsLines(branch.slice(0, place), args, doubted).length
	);
}

/**
 * Whether the log `branch` holds a line of the person's own, or rolled
 * from one that did. With `doubted`, a roll that said no word of its
 * own says nothing.
 */
export function personSpokeIn(
	branch: readonly unknown[],
	args: readonly string[] = commandLine(),
	doubted: boolean = nodeToAsk(process.env) !== undefined,
): boolean {
	if (personsLines(branch, args, doubted).length > 0) return true;
	const rolled = rolledFrom(branch)?.carried[SPOKE_CARRY];
	if (typeof rolled === "boolean") return rolled;
	return !doubted && drivenBeforeRoll(branch);
}

/** What {@link personBehind} reads a session by. */
export interface BehindReads {
	/** The session's log, as pi holds it. */
	readonly branch: readonly unknown[];
	/** The session's environment, which names its node's socket. */
	readonly env?: NodeJS.ProcessEnv;
	/** Pi's command line. */
	readonly args?: readonly string[];
	/** Ask a node who is behind this process's start. */
	readonly ask?: (
		socket: string,
	) => Promise<PersonAsked | SaidBehind | undefined>;
}

/**
 * Who is behind `session`, or nothing where nobody is: no line of the
 * person's in its log and no word of its node that they asked its
 * start. A node's yes is kept for the session's life in this process;
 * anything else is asked again, since a node may answer late.
 */
export async function personBehind(
	session: SessionRef,
	reads: BehindReads,
): Promise<Behind | undefined> {
	const env = reads.env ?? process.env;
	if (env.SUBAGENT_RUN_ID || noPersonHere()) return undefined;
	const socket = nodeToAsk(env);
	if (personSpokeIn(reads.branch, reads.args, socket !== undefined)) {
		return { by: "line" };
	}
	const start = await nodesWord(session, socket, reads.ask);
	if (start === undefined) return undefined;
	const cell = "cell" in start ? start.cell : undefined;
	const surface = "surface" in start ? start.surface : undefined;
	return {
		by: "start",
		from: start.from,
		...(cell === undefined ? {} : { cell }),
		...(surface === undefined ? {} : { surface }),
	};
}

/**
 * What the node at `socket` says of who is behind `session`'s start,
 * or nothing where it says nobody is, can't be asked or there is none
 * to ask. A yes is kept for the session's life in this process;
 * anything else is asked again, since a node may answer late.
 */
async function nodesWord(
	session: SessionRef,
	socket: string | undefined,
	ask: BehindReads["ask"] = (at) => behindStart(at, NODE_WITHIN_MS),
): Promise<PersonAsked | SaidBehind | undefined> {
	const state = kept(session);
	if (state.start === undefined) {
		try {
			const said = socket === undefined ? undefined : await ask(socket);
			if (said !== undefined) state.start = said;
		} catch {
			// A node that can't be asked says nothing of who asked.
		}
	}
	return state.start;
}

/** A session's log as a kept seed is read from it: its entries, and whose it is. */
export interface SeedsLog {
	readonly entries: readonly unknown[];
	readonly id: string;
}

/**
 * The log of `session` a kept seed is read from, or nothing where it
 * has none to read: a context handed to a tool outside a session, as
 * a fleet's own callers hand one, holds no session manager.
 */
export function seedsLogOf(session: {
	readonly sessionManager?: {
		readonly getEntries?: () => readonly unknown[];
		readonly getSessionId?: () => string;
	};
}): SeedsLog | undefined {
	const manager = session.sessionManager;
	if (!(manager?.getEntries && manager.getSessionId)) return undefined;
	return { entries: manager.getEntries(), id: manager.getSessionId() };
}

/**
 * The models the person named to the session that asked `session`'s
 * start, as the seed its `log` keeps says them, where its node says
 * a person is behind that start: they asked it, or the cell that
 * asked said they were behind it. A seed is whoever started pi's to
 * write and a log its session's shell's, and a model gate is a gate
 * on the person's money, so a seed alone names nothing: not in a
 * session only a line in its log speaks for, since that line is no
 * word of the start the seed came with, nor where there is no node to
 * ask, as in a conversation a host runs, nor in one that runs for
 * another's. The node is asked only where the seed names a model, and
 * a session with no `log` to read keeps no seed.
 */
export async function namesStartCarried(
	session: SessionRef,
	log: SeedsLog | undefined,
	reads: Pick<BehindReads, "env" | "ask"> = {},
): Promise<readonly NamedModel[]> {
	if (log === undefined) return [];
	const named = namedToStarter(log.entries, log.id);
	if (named.length === 0) return [];
	const env = reads.env ?? process.env;
	if (env.SUBAGENT_RUN_ID || noPersonHere()) return [];
	const vouched = await nodesWord(session, nodeToAsk(env), reads.ask);
	return vouched === undefined ? [] : named;
}
