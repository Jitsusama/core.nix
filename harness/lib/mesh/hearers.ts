/**
 * Hearers: the peers a message's id names as the only ones it concerns.
 *
 * Every session on a machine watches one folder of messages, and is
 * told each file that lands there by its name alone. While a name said
 * only who sent it, each session read and parsed every file to learn
 * whether it was its own: on 18 December 2026 that was 837 files an
 * hour on one machine and 5.6 ms of processor for each in every quiet
 * session, 7.2 s an hour a session, for messages nine in ten of which
 * went to one address. So a sender names the addresses its message
 * concerns in the id, and a session none of them reaches passes the
 * file by on its name, unread.
 *
 * They ride in the id's last part, before the eight hex digits that
 * were all of it: `<address>t<address>t<eight hex>`. That part is the
 * one a node and an older harness take as any letters and digits
 * (mycelium's `id_parts`, worker-said.ts's `isBareId`), so a node
 * carries such an id as it is and an older session hears its file as
 * any other. An address is capitals and digits and the digits after
 * are hex, so the small `t` between them is neither's. An id whose
 * last part names nobody, as every id's did before, is everyone's to
 * read.
 *
 * Naming hearers says nobody else needs the message, so a sender names
 * them only where it can tell ({@link hearersFor}).
 */

import { hears, homeOf } from "./group.ts";
import type { Draft } from "./message.ts";
import type { Reader } from "./thread.ts";

/** What stands after each hearer in an id's last part. */
const AFTER_EACH = "t";

/** An id's last part that names hearers: each, then the eight hex digits. */
const NAMING = /^((?:[A-Z0-9]+t)+)([0-9a-f]{8})$/;

/** A home group of an address an id can name: capitals and digits alone. */
const NAMEABLE_HOME = /^@([A-Z0-9]+)$/;

/** A sender's address an id can name. */
const NAMEABLE = /^[A-Z0-9]+$/;

/**
 * The most hearers an id names. More is a broadcast spelled out, which
 * everyone reads, and a file's name has only so much room.
 */
export const MOST_HEARERS = 6;

/** The longest an id's last part may run, hearers and all. */
const MOST_TAIL_CHARS = 72;

/** The last part of an id, after its final dash. */
function tailOf(id: string): string {
	return id.slice(id.lastIndexOf("-") + 1);
}

/**
 * The last part of an id that names `hearers` before `random`, its
 * eight hex digits; `random` alone where there are none to name, or
 * where they would not fit or could not be told apart again.
 */
export function tailNaming(hearers: readonly string[], random: string): string {
	if (hearers.length === 0 || hearers.length > MOST_HEARERS) return random;
	if (!hearers.every((one) => NAMEABLE.test(one))) return random;
	const tail = `${hearers.map((one) => one + AFTER_EACH).join("")}${random}`;
	return tail.length <= MOST_TAIL_CHARS && NAMING.test(tail) ? tail : random;
}

/**
 * The addresses an id names as the only ones its message concerns, or
 * nothing for an id that names none, whose message is anyone's.
 */
export function hearersOf(id: string): readonly string[] | undefined {
	const named = NAMING.exec(tailOf(id))?.[1];
	return named?.split(AFTER_EACH).filter((one) => one !== "");
}

/**
 * The short form of an id, which a peer may write for the whole of it
 * and a text names it by: the eight hex digits it ends on where its
 * last part names hearers before them, and all of that part otherwise.
 */
export function shortOf(id: string): string {
	const tail = tailOf(id);
	return NAMING.exec(tail)?.[2] ?? tail;
}

/**
 * Whether a peer that hears `groups`, its homes among them, is one of
 * `hearers`, as `reaches` asks of what a message went to (message.ts).
 */
export function namesOneOf(
	hearers: readonly string[],
	groups: readonly string[],
): boolean {
	return hearers.some((one) => hears(groups, homeOf(one)));
}

/**
 * The addresses a draft concerns, where its sender can tell that it
 * concerns nobody else; none where it can't, and the message is then
 * read by everyone, as every message was.
 *
 * A peer needs more messages than those sent to it. A hold ends for
 * every peer waiting on it, wherever its end was sent, and a message
 * that replaces another reaches whoever heard that one. A group's
 * members are each reader's to say, and a merge told to a repository's
 * group is kept by a session that isn't in it. An ask's record is read
 * by whoever keeps asks. So none of those names hearers. An answer is
 * counted by every peer its question reached, so that none answers it
 * again, and by its asker: it names those beside its own, and nobody
 * where what it answers can't be read here, is a hold, or only
 * proposes an answer, since what that was proposed for is answered too.
 */
export function hearersFor(draft: Draft, read: Reader): readonly string[] {
	if (
		draft.intent === "hold" ||
		draft.endsHold === true ||
		draft.supersedes !== undefined ||
		draft.omni !== undefined
	) {
		return [];
	}
	const named = new Set<string>();
	const homes = (groups: readonly string[]) =>
		groups.every((group) => {
			const address = NAMEABLE_HOME.exec(group)?.[1];
			if (address !== undefined) named.add(address);
			return address !== undefined;
		});
	if (draft.to.length === 0 || !homes(draft.to)) return [];
	if (draft.re !== undefined) {
		const answered = read(draft.re);
		if (
			answered === undefined ||
			answered.intent === "hold" ||
			answered.proposes === true ||
			!NAMEABLE.test(answered.from) ||
			!homes(answered.to)
		) {
			return [];
		}
		named.add(answered.from);
	}
	return named.size <= MOST_HEARERS ? [...named] : [];
}
