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
 * done file says the session gave back, with how this machine's own
 * done file of the session and each such tree's patch stood then
 * ({@link standingOf}). A file written or put in place since stands
 * otherwise, and nothing is then let go by it.
 *
 * One file a session, written whole by each arrival of it, so it
 * says the last one only. No fenced command writes under the
 * machine's state.
 */

import { lstatSync, rmSync } from "node:fs";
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

/** A tree the session gave back where it came from, as this machine's own done file names it. */
export interface GivenTree {
	readonly path: string;
	/** How its patch beside that done file stood ({@link standingOf}), where it names one. */
	readonly patch?: string;
}

/** The trees an arrival was told the session gave back, of one carry from here. */
export interface GivenBack {
	/** This machine's own done file of the session, by its whole path. */
	readonly file: string;
	/** How that file stood as the arrival read it. */
	readonly done: string;
	/** The carry that file is of ({@link carryOf}). */
	readonly carry: string;
	readonly trees: readonly GivenTree[];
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
 * How the plain file at `file` stands: which file it is, how many
 * bytes it holds and when it last changed in any way, as the disk
 * says. Writing to it, and putting another file in its place under
 * its name, each change one of them, and no command but the
 * machine's own keeper can set them back. Nothing where no plain
 * file is there.
 */
export function standingOf(file: string): string | undefined {
	try {
		const stood = lstatSync(file, { bigint: true });
		if (!stood.isFile()) return undefined;
		return `${stood.dev}:${stood.ino}:${stood.size}:${stood.ctimeNs}`;
	} catch {
		// Not there, or not to be looked at: nothing stands to hold to.
		return undefined;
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
	const { file, done, trees } = said;
	const carry = carryOf(said.carry);
	if (typeof file !== "string" || typeof done !== "string") return undefined;
	if (carry === undefined || !Array.isArray(trees)) return undefined;
	const given = trees
		.filter(
			(one): one is GivenTree =>
				isRecord(one) &&
				isPlace(one.path) &&
				(one.patch === undefined || typeof one.patch === "string"),
		)
		.slice(0, MOST_ARRIVED)
		.map(({ path, patch }) => ({
			path,
			...(patch === undefined ? {} : { patch }),
		}));
	return { file, done, carry, trees: given };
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
