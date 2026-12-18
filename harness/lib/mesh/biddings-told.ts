/**
 * What the person bid and arranged, read once outside a fence and
 * laid inside it as two files.
 *
 * The program that posts a review in the person's name for another
 * machine (`scripts/pi-review-at-home.ts`) holds a post where they
 * bid to be shown it or declined it, and lets one go where they
 * arranged it. It reads both from its node (`biddings.ts`). Run in a
 * fence, it is given no socket of the node's, and with nothing read a
 * show or a decline of theirs would hold no post.
 *
 * So the act's row names two commands its node runs before the
 * fence, as this account and with none of the asker's words: the
 * reader here (`scripts/pi-review-said-at-node.ts`), once for each
 * kind. Each prints one line, which the node lays inside the fence as
 * a read-only file whose path the program finds in its environment.
 * The line keeps whether a command of this account could listen at
 * the socket in the node's place, so a post read there is still read
 * as nothing bid, as it is at the socket itself.
 *
 * The files are laid before the program reads the host, and the
 * person may decline in between. So each line says when its reader
 * asked the node, and the program reads both files again as its last
 * step before its post: a read more than {@link TOLD_FRESH_MS} from
 * that instant posts nothing. In a fence that lays the files once, a
 * decline made inside those seconds is not seen; one that lays them
 * again is read at each ask.
 */

import { readFileSync } from "node:fs";
import { isRecord } from "../internal/record.ts";
import {
	type Arranged,
	type Arrangement,
	arrangementSaidIn,
	type BiddingHeard,
	biddingHeardIn,
	type Said,
	saidAt,
} from "./biddings.ts";

/** The variable naming the file that holds what the node lists of biddings. */
export const TOLD_BIDDINGS = "PI_REVIEW_BIDDINGS";

/** The variable naming the file that holds what it lists of arrangements. */
export const TOLD_ARRANGEMENTS = "PI_REVIEW_ARRANGEMENTS";

/**
 * The longest before a post that the files may have been read: ten
 * seconds. Ten runs of the reader twice and then the program, on a
 * real node and a real host with no fence, took 2.1 to 2.5 seconds
 * from the first read to the post, so four times the slowest is in
 * time and a host that answers slower is asked again.
 */
export const TOLD_FRESH_MS = 10_000;

/** What a reader's line says: the node's answer, and when it was asked for. */
export interface Told extends Said {
	/** When the reader asked the node, in milliseconds since 1970. */
	readonly at: number;
}

/** How the reader ends: its line, or a code and why. */
type ReaderEnded =
	| { readonly out: string }
	| { readonly code: number; readonly why: string };

/** What a line the reader wrote says, or nothing where it is no such line. */
export function saidFrom(text: string): Told | undefined {
	let read: unknown;
	try {
		read = JSON.parse(text.trim());
	} catch {
		// Not a line the reader wrote: it says nothing.
		return undefined;
	}
	return isRecord(read) &&
		typeof read.line === "string" &&
		typeof read.replaceable === "boolean" &&
		typeof read.at === "number" &&
		Number.isFinite(read.at)
		? { line: read.line, replaceable: read.replaceable, at: read.at }
		: undefined;
}

/**
 * Do what the reader is asked by `words`, a kind and, where the
 * machine holds more than one realm, `--realm NAME`: ask the node at
 * `socket` what it lists of the kind, and answer the one line to lay,
 * which says the instant the node was asked: what it lists is no
 * older than that.
 */
export async function saidForRow(
	words: readonly string[],
	socket: (realm?: string) => string | undefined,
	now: () => number = Date.now,
): Promise<ReaderEnded> {
	const [kind, flag, realm, ...more] = words;
	if (
		(kind !== "bidding" && kind !== "arrangement") ||
		(flag !== undefined && (flag !== "--realm" || !realm)) ||
		more.length > 0
	) {
		return {
			code: 3,
			why: "its words are bidding or arrangement, then --realm NAME where the machine holds more than one",
		};
	}
	const node = socket(realm);
	const at = now();
	const said = node === undefined ? undefined : await saidAt(kind, [node]);
	if (said === undefined) {
		return {
			code: 1,
			why: `no node at ${node ?? "any socket this machine names"} listed what the person said (${kind})`,
		};
	}
	const told: Told = { ...said, at };
	return { out: `${JSON.stringify(told)}\n` };
}

/** What the program reads of the person's say, as the node's readers give it. */
interface ToldReads {
	bidding(page: string): Promise<BiddingHeard>;
	arrangement(of: Arranged): Promise<Arrangement | undefined>;
}

/** What the two files say at one read of them. */
export type ToldRead =
	/** Both read, and neither too long before. */
	| { readonly reads: ToldReads }
	/** One is named alone, or doesn't read as its reader wrote it. */
	| { readonly why: string }
	/** One was read too long before to post by, said with a way on. */
	| { readonly old: string };

/**
 * Why the line `variable` names was read too far from `now` to post
 * by, or nothing where it is in time. A read stamped ahead of this
 * clock is as far from it as one behind.
 */
function oldBy(variable: string, told: Told, now: number): string | undefined {
	const from = Math.abs(now - told.at);
	if (from <= TOLD_FRESH_MS) return undefined;
	// Rounded up, so a read just past the bound is never said as inside it.
	const seconds = Math.ceil(from / 1000);
	const side = told.at > now ? "ahead of" : "before";
	return `${variable} holds what its reader read ${seconds} s ${side} this machine's clock now, and no post goes by a read more than ${TOLD_FRESH_MS / 1000} s from it, since the person may have declined since; ask the act again, and its row's readers read anew`;
}

/**
 * The person's say as the files `env` names hold it: nothing where
 * the row laid neither, so the sockets are asked; else a read of
 * both, made anew each time it is called, which says why not where
 * one is named alone or doesn't read, and that it is old where
 * either was read more than {@link TOLD_FRESH_MS} from `now`.
 */
export function toldReads(
	env: NodeJS.ProcessEnv = process.env,
	read: (path: string) => string = (path) => readFileSync(path, "utf8"),
	now: () => number = Date.now,
): (() => ToldRead) | undefined {
	const named = [TOLD_BIDDINGS, TOLD_ARRANGEMENTS].map(
		(variable) => [variable, env[variable]] as const,
	);
	if (named.every(([, path]) => !path)) return undefined;
	return () => toldRead(named, read, now());
}

/** One read of the files `named`, each by its variable, at `now`. */
function toldRead(
	named: readonly (readonly [string, string | undefined])[],
	read: (path: string) => string,
	now: number,
): ToldRead {
	const held: (readonly [string, Told])[] = [];
	for (const [variable, path] of named) {
		if (!path) {
			return {
				why: `${TOLD_BIDDINGS} and ${TOLD_ARRANGEMENTS} are laid together or not at all, and only one is named`,
			};
		}
		let text: string;
		try {
			text = read(path);
		} catch (error) {
			const said = error instanceof Error ? error.message : String(error);
			return { why: `${variable} names ${path}, which did not read: ${said}` };
		}
		const said = saidFrom(text);
		if (said === undefined) {
			return {
				why: `${variable} names ${path}, which holds no line its reader wrote`,
			};
		}
		held.push([variable, said]);
	}
	// Judged once both read: a file in no shape is said before an old one.
	for (const [variable, said] of held) {
		const old = oldBy(variable, said, now);
		if (old !== undefined) return { old };
	}
	const [biddings, arrangements] = held.map(([, said]) => said);
	return {
		reads: {
			bidding: async (page) => biddingHeardIn(biddings, page),
			arrangement: async (of) => arrangementSaidIn(arrangements, of),
		},
	};
}
