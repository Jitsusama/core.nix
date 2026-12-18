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

/** How the reader ends: its line, or a code and why. */
type ReaderEnded =
	| { readonly out: string }
	| { readonly code: number; readonly why: string };

/** What a line the reader wrote says, or nothing where it is no such line. */
export function saidFrom(text: string): Said | undefined {
	let read: unknown;
	try {
		read = JSON.parse(text.trim());
	} catch {
		// Not a line the reader wrote: it says nothing.
		return undefined;
	}
	return isRecord(read) &&
		typeof read.line === "string" &&
		typeof read.replaceable === "boolean"
		? { line: read.line, replaceable: read.replaceable }
		: undefined;
}

/**
 * Do what the reader is asked by `words`, a kind and, where the
 * machine holds more than one realm, `--realm NAME`: ask the node at
 * `socket` what it lists of the kind, and answer the one line to lay.
 */
export async function saidForRow(
	words: readonly string[],
	socket: (realm?: string) => string | undefined,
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
	const at = socket(realm);
	const said = at === undefined ? undefined : await saidAt(kind, [at]);
	return said === undefined
		? {
				code: 1,
				why: `no node at ${at ?? "any socket this machine names"} listed what the person said (${kind})`,
			}
		: { out: `${JSON.stringify(said)}\n` };
}

/** What the program reads of the person's say, as the node's readers give it. */
interface ToldReads {
	bidding(page: string): Promise<BiddingHeard>;
	arrangement(of: Arranged): Promise<Arrangement | undefined>;
}

/**
 * The person's say as the files `env` names hold it: nothing where
 * the row laid neither, so the sockets are asked; why not where one
 * is named alone or a file doesn't read.
 */
export function toldReads(
	env: NodeJS.ProcessEnv = process.env,
	read: (path: string) => string = (path) => readFileSync(path, "utf8"),
): { readonly reads: ToldReads } | { readonly why: string } | undefined {
	const named = [TOLD_BIDDINGS, TOLD_ARRANGEMENTS].map(
		(variable) => [variable, env[variable]] as const,
	);
	if (named.every(([, path]) => !path)) return undefined;
	const held: Said[] = [];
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
		held.push(said);
	}
	const [biddings, arrangements] = held;
	return {
		reads: {
			bidding: async (page) => biddingHeardIn(biddings, page),
			arrangement: async (of) => arrangementSaidIn(arrangements, of),
		},
	};
}
