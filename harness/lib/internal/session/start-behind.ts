/**
 * Who a session's node said is behind its start, kept in the
 * session's log.
 *
 * A node speaks of the start of the hold a process runs in, and a
 * session outlives its hold: carried to another machine it arrives
 * by a start no person asked, and the node there says nobody. On 18
 * December 2026 a session the person started from their launcher to
 * review four changes was carried eighteen minutes in, and each of
 * its reviews was then refused as nobody's.
 *
 * So a start asks its node once and keeps a yes in its log
 * ({@link START_BEHIND}), which goes where the session goes, and
 * whoever asks who is behind a session reads a log that keeps one
 * before it asks a node (person-behind.ts). A roll carries the word
 * to the fresh log ({@link BEHIND_CARRY}), a carry's roll too. A no
 * is kept by nobody, so the next start asks again.
 *
 * What it is worth: what a line of the person's in the log is worth,
 * and no more. A log is a file the session's own shell can write, so
 * the word is held to the shapes a node's is read by, and what is
 * done on it is written down as kept. A session in the strict
 * sandbox reads strangers' text, which could have such a word
 * written for it, so it keeps none and reads none
 * ({@link keepsNoStart}): carried, it is nobody's, as before.
 */

import {
	type BehindSaid,
	behindStart,
	type PersonAsked,
	type SaidBehind,
	THIS_MACHINE,
	whoKept,
} from "../../mesh/started-own.ts";
import { askedSandbox } from "../fence/fence-stage.ts";
import { isRecord } from "../record.ts";
import { noPersonHere } from "./no-person.ts";
import type { Behind } from "./person-behind.ts";
import { rolledFrom } from "./rollover.ts";

/**
 * The log entry that keeps who a session's node said is behind its
 * start, once it named somebody: the node's word as it came, its own
 * machine named where it counted the start itself.
 */
export const START_BEHIND = "session-start-behind";

/** What a roll carries of who the log it left kept as behind its start. */
export const BEHIND_CARRY = "start-behind";

/** The strict sandbox's name, as ../sandbox/sandbox.ts names it. */
const STRICT = "strict";

/**
 * Whether a session with `env` keeps no word of who is behind its
 * start and reads none its log holds: one in the strict sandbox,
 * which reads strangers' text, so an entry in its log may be a
 * stranger's doing and never its node's word.
 *
 * Strict is only ever asked by name, so the name is read as the
 * sandbox reads it (`sandboxName` of ../sandbox/sandbox.ts) with no
 * stage looked at. That module is not imported: it loads the whole
 * fence, and every reader of who is behind a session would load it.
 */
export function keepsNoStart(env: NodeJS.ProcessEnv = process.env): boolean {
	const names = { fence: "fence", known: [STRICT] };
	return askedSandbox(env, names, () => false).name === STRICT;
}

/** A person behind a session by its node's word of its start. */
export type BehindByStart = Extract<Behind, { by: "start" }>;

/** Who is behind a start, as a node's word `who` of it names them. */
export function behindBy(who: PersonAsked | SaidBehind): BehindByStart {
	const cell = "cell" in who ? who.cell : undefined;
	const surface = "surface" in who ? who.surface : undefined;
	return {
		by: "start",
		from: who.from,
		...(cell === undefined ? {} : { cell }),
		...(surface === undefined ? {} : { surface }),
	};
}

/**
 * What a start keeps under {@link START_BEHIND} of its node's word
 * `who`: the word as it came, but for a start the node counted
 * itself, which is kept under `machine`, this machine's name, since
 * the log is read on whichever machine the session is carried to.
 */
function startBehindSaid(
	who: PersonAsked | SaidBehind,
	machine: string,
): Record<string, unknown> {
	const kept = { ...who, from: who.from === THIS_MACHINE ? machine : who.from };
	// A name its reader would refuse is kept as the node said it.
	return whoKept(kept) === undefined ? { ...who } : kept;
}

/**
 * The newest word the log `branch` keeps of who is behind its start
 * that reads whole, as it keeps it: an entry of its own, or else
 * what its roll carried.
 */
function behindKeptIn(branch: readonly unknown[]): unknown {
	const said = branch.flatMap((entry) =>
		isRecord(entry) &&
		entry.type === "custom" &&
		entry.customType === START_BEHIND
			? [entry.data]
			: [],
	);
	return [rolledFrom(branch)?.carried[BEHIND_CARRY], ...said]
		.reverse()
		.find((one) => whoKept(one) !== undefined);
}

/**
 * Who the log `branch` keeps as behind its session's start: the
 * newest {@link START_BEHIND} entry that reads whole, or else what
 * its roll carried of the log it left ({@link BEHIND_CARRY}), said
 * as kept. Nothing where it keeps no such word.
 */
export function startBehindIn(
	branch: readonly unknown[],
): BehindByStart | undefined {
	const who = whoKept(behindKeptIn(branch));
	return who === undefined ? undefined : { ...behindBy(who), kept: true };
}

/**
 * What a roll carries of `branch` under {@link BEHIND_CARRY}: the
 * word it keeps of who is behind its start, as it keeps it, or
 * nothing where it keeps none.
 */
export function behindCarry(
	branch: readonly unknown[],
): Record<string, unknown> {
	const kept = behindKeptIn(branch);
	return kept === undefined ? {} : { [BEHIND_CARRY]: kept };
}

/** What a start is read by, to keep who is behind it. */
export interface StartReads {
	/** The session's log, as pi holds it. */
	readonly branch: readonly unknown[];
	/** The session's environment. */
	readonly env?: NodeJS.ProcessEnv;
	/** The socket of the node that can say who asked the start, where one can. */
	readonly socket: string | undefined;
	/** This machine's name. */
	readonly machine: string;
	/** Ask a node who is behind this process's start. */
	readonly ask?: (socket: string) => Promise<BehindSaid>;
}

/**
 * What a start writes under {@link START_BEHIND} to the log
 * `reads.branch`: its node's word of who is behind the start, asked
 * now and given the time a start still going is given. Nothing where
 * the log keeps such a word already, where the session runs for
 * another's, its start has no person or it is in the strict
 * sandbox, where no node can be asked, or where its node names
 * nobody.
 */
export async function startBehindFor(
	reads: StartReads,
): Promise<Record<string, unknown> | undefined> {
	const env = reads.env ?? process.env;
	if (env.SUBAGENT_RUN_ID || noPersonHere()) return undefined;
	if (keepsNoStart(env)) return undefined;
	if (startBehindIn(reads.branch) !== undefined) return undefined;
	const { socket } = reads;
	if (socket === undefined) return undefined;
	const ask = reads.ask ?? behindStart;
	const said = await Promise.resolve()
		.then(() => ask(socket))
		// A node that can't be asked has said nothing to keep.
		.catch((): undefined => undefined);
	if (said === undefined || !("who" in said)) return undefined;
	return startBehindSaid(said.who, reads.machine);
}
