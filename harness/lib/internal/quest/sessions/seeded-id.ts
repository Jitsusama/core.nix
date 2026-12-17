/**
 * Whether the id a sprout's seed names is the one its hypha is made
 * under, and what the start says where it isn't.
 *
 * Whoever starts a sprout learns its cell's address only once its
 * session is up, minutes later on a machine made for it. A starter that
 * mints the id itself can say the address at once, since a cell's
 * address is its hypha's tag. But the tag is what others send to, and
 * an agent may name any id, a living hypha's too: so the id is taken
 * only where it is one this harness would have minted for a start of
 * now, the store holds no hypha of that id or tag, and no cell this
 * session can read answers to the tag.
 *
 * An id of another form or day mints as before, and the first words
 * have the session say the id went unused, so nobody waits on an
 * address that never comes. An id that stands, or whose tag a cell
 * answers to, was not minted fresh for this start: the start makes no
 * hypha and works under none, the standing one least of all, and its
 * words have the session say so to who asked and do nothing more.
 */

import { dateOf, isId, prefixOf } from "../creation/id.ts";

/** The prefix a start mints a hypha's id under (verbs/lifecycle.ts's create). */
const MINTED_PREFIX = "QEST";

/**
 * What a seed's id came to: the id to make under, why it is left and
 * another minted, or why nothing is made at all.
 */
export type SeededId =
	| { readonly use: string }
	| { readonly unused: string }
	| { readonly refused: string };

/** What judging a seed's id reads beyond the id itself. */
export interface SeededIdHere {
	/** The clock, read in UTC. */
	readonly now: Date;
	/** Whether the store holds a hypha of this id, or of its tag. */
	readonly stands: (id: string) => boolean;
	/** Whether a cell this session can read answers to this address. */
	readonly answers: (address: string) => boolean;
}

/** The last part of an id, which is its cell's address. */
const tagOf = (id: string): string => id.slice(id.lastIndexOf("-") + 1);

/** A day as an id carries it, read in UTC. */
const ymd = (at: Date): string =>
	at.toISOString().slice(0, 10).replaceAll("-", "");

/** The day before `at`'s, in UTC, which a start over midnight was minted on. */
const dayBefore = (at: Date): Date =>
	new Date(
		Date.UTC(at.getUTCFullYear(), at.getUTCMonth(), at.getUTCDate() - 1),
	);

/**
 * Whether `under`, a seed's id for its hypha, is used: its form first,
 * then its date, then the store, then the cells, each asked only where
 * the one before passed.
 */
export function seededId(under: string, here: SeededIdHere): SeededId {
	if (!isId(under) || prefixOf(under) !== MINTED_PREFIX) {
		return { unused: "it isn't an id as a start mints one" };
	}
	const days = [here.now, dayBefore(here.now)].map(ymd);
	if (!days.includes(dateOf(under) ?? "")) {
		return { unused: "its date is neither today's nor yesterday's" };
	}
	if (here.stands(under)) {
		return { refused: "a hypha of that id or tag stands already" };
	}
	if (here.answers(tagOf(under))) {
		return { refused: "a cell already answers to its tag" };
	}
	return { use: under };
}

/**
 * What a sprout's first words add where its seed named `under` and its
 * hypha is `id`, another: the id, quoted so its words write none of
 * their own, why it was left (none given where the start made no
 * hypha, having found one that holds its work), and what to say first.
 * An id spelled as one names the address somebody may be waiting on.
 * Nothing where the seed named none or the hypha stands under it.
 */
export function seededUnusedSaid(
	under: string | undefined,
	id: string,
	why: string | undefined,
): string {
	if (under === undefined || under === id) return "";
	const reason = why ?? "this start made no hypha, having found this one";
	const waited = isId(under)
		? `the address ${tagOf(under)}, which this cell does not answer to`
		: "an address this cell does not answer to";
	return ` The start asked for this hypha to be made as ${JSON.stringify(under)}, and that id was not used: ${reason}. Whoever started it may have been told ${waited}, so say in your first answer that this cell's address is ${tagOf(id)}.`;
}

/**
 * What a sprout is told in place of its work where its seed's id
 * `under` was refused for `why`: that no hypha was made, that it works
 * under none, and to say so to the cell that asked (`from`), or in its
 * first answer where the person did, ending on the way that works.
 */
export function seededRefusedSaid(
	under: string,
	why: string,
	from: string | undefined,
): string {
	const tell = from
		? `Say so to cell ${from} with mesh_send`
		: "Say so in your first answer";
	return `This session was sprouted to make its hypha as ${JSON.stringify(under)}, and none was made: ${why}, and an id for a start is minted fresh. Make no hypha, extend none and take on no work. ${tell}, and do nothing more: a start naming a fresh id, or none, begins the work.`;
}
