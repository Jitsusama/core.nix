/**
 * What a session's last arrival on this machine took and was told,
 * kept in the machine's own state for the work tool and for the
 * session's next carry from here.
 *
 * A done file lies in its hypha's handover, where a fenced command
 * of any session of the hypha writes. What a carry lets go by one
 * (given-back.ts) must rest on more than a file such a command can
 * write at any time, so the arrival, which the machine's node
 * orders and which runs outside every fence, writes down here what
 * it read as it read it: the carry it came by, each tree it took
 * with the name that carry's done file gave it, and the trees that
 * done file says the session gave back of the carry this machine
 * itself wrote down as the session's last from here (left-by.ts),
 * each as that carry named it.
 *
 * One file a session, written whole by each arrival of it, so it
 * says the last one only. No fenced command writes under the
 * machine's state.
 *
 * When it was written says one thing more: that the session came
 * back here after a carry took it away ({@link arrivedSince}). A
 * session that lands at rest has no pi here until it is woken, so
 * a settle of that earlier carry found no pi running it and let go
 * each tree that stood as it left, under a session that would wake
 * in it (settle-here.ts).
 */

import { rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import { isPlace } from "./handover.ts";

/** A tree an arrival took. */
export interface Took {
	/** The folder it stands in here, every link followed. */
	readonly at: string;
	/** Its path as the done file it came by names it: the other machine's own word for it. */
	readonly named: string;
}

/** The trees an arrival was told the session gave back, of one carry from here. */
export interface GivenBack {
	/** That carry, as this machine wrote it down ({@link carryOf}). */
	readonly carry: string;
	/** Each tree's path, as that carry named it. */
	readonly trees: readonly string[];
}

/** What one arrival of a session did here. */
export interface ArrivedBy {
	/** The carry it came by, as its done file's time names it. */
	readonly carry: string;
	readonly took: readonly Took[];
	readonly givenBack?: GivenBack;
}

/** The most trees one arrival's file names of each sort. */
export const MOST_ARRIVED = 256;

/** The most such a file is read to, in bytes. */
const ARRIVED_LIMIT = 1024 * 1024;

/** A session's id as a file may be named for it. */
const NAMED = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** The folder the files lie in, beside the work tool's tree records. */
export function arrivedDir(): string {
	return join(stateDir("work"), "arrived");
}

/**
 * Whether `session`'s last arrival here was written down after
 * `at`, a time by this machine's clock in milliseconds: both are
 * this machine's, so no other's clock is held against it. Not
 * where no arrival is written down, or `at` is no time.
 */
export function arrivedSince(
	session: string,
	at: number,
	dir: string = arrivedDir(),
): boolean {
	if (!NAMED.test(session)) return false;
	try {
		return statSync(join(dir, `${session}.json`)).mtimeMs > at;
	} catch {
		// None written down: the session came back by no arrival known here.
		return false;
	}
}

function tookIn(said: unknown): Took[] {
	if (!Array.isArray(said)) return [];
	return said
		.filter(
			(one): one is Took =>
				isRecord(one) &&
				typeof one.at === "string" &&
				one.at.startsWith("/") &&
				isPlace(one.named),
		)
		.slice(0, MOST_ARRIVED)
		.map(({ at, named }) => ({ at, named }));
}

function givenIn(said: unknown): GivenBack | undefined {
	if (!isRecord(said)) return undefined;
	const { trees } = said;
	const carry = carryOf(said.carry);
	if (carry === undefined || !Array.isArray(trees)) return undefined;
	return { carry, trees: trees.filter(isPlace).slice(0, MOST_ARRIVED) };
}

/**
 * What the last arrival of `session` on this machine wrote down, or
 * nothing where none did, the file can't be read or it says no carry.
 */
export function arrivedBy(
	session: string,
	dir: string = arrivedDir(),
): ArrivedBy | undefined {
	if (!NAMED.test(session)) return undefined;
	try {
		const text = readPlain(join(dir, `${session}.json`), ARRIVED_LIMIT);
		const said: unknown = text === undefined ? undefined : JSON.parse(text);
		if (!isRecord(said)) return undefined;
		const carry = carryOf(said.carry);
		if (carry === undefined) return undefined;
		const givenBack = givenIn(said.givenBack);
		return {
			carry,
			took: tookIn(said.took),
			...(givenBack === undefined ? {} : { givenBack }),
		};
	} catch {
		// Cut short or no JSON: no arrival is known by it.
		return undefined;
	}
}

/**
 * Writes down what an arrival of `session` did, over what the one
 * before it wrote, or takes that away where this one has nothing
 * to say. Throws where it can't, for its caller to pass over.
 */
export function noteArrived(
	session: string,
	arrived: ArrivedBy | undefined,
	dir: string = arrivedDir(),
): void {
	if (!NAMED.test(session)) return;
	const file = join(dir, `${session}.json`);
	if (arrived === undefined) rmSync(file, { force: true });
	else writeWhole(file, `${JSON.stringify(arrived)}\n`);
}
