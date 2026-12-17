/**
 * The cells a need passes by though a presence lists them.
 *
 * The road took a cell as there wherever a presence listed it
 * (need-route.ts), and a parked session's presence stands for as long
 * as its marker does. On 17 December 2026 two needs each reached a
 * session parked for weeks on the person's laptop, and a need sent to a
 * parked cell wakes it: each started, said the need was no work of its
 * own and parked again, 137.6 and 115.2 seconds of a core. One had
 * been idle since 4 December; the other had parked in mid-November,
 * its hypha since handed to another cell.
 *
 * So two kinds of cell take no need (KP0L6A's ruling, 17 December).
 * Each is passed by as an ended cell is: never taken, never a hub nor
 * walked through, owning nothing, and named in the line kept, in
 * `ended`, wherever an ended cell would be. The need goes on to the
 * next cell that works on it, by the list of cells where no hub or tie
 * reaches one, as a need a cell turned away does, so that a need lost
 * past such a cell is one no cell there works on, and may start a cell
 * of its own (the need tool).
 *
 * - A parked cell that sent nothing in the last day. Parked is its
 *   presence's `state`, which the node's stub of a session on another
 *   machine carries too. What it sent is read from the tie list the
 *   road already asks its node for, at no new read: a pair's tie
 *   counts each end's messages of the last 24 hours in `today`, and a
 *   cell's own talk, `tie:<A>`, counts every message it sent in them,
 *   those to groups alone too. Either saying it sent, it is taken as
 *   any cell is. Never `spoken_at`, which is when the person last
 *   wrote in it, nor the presence's `at`, which a boot that reopens
 *   every session stamps anew.
 * - A cell whose own presence says its hypha is sealed, concluded or
 *   retired. Only a presence written on the asker's machine says its
 *   hypha's status, as of its last publish; a stub from another machine
 *   names the hypha and no status.
 *
 * Not held: a cell whose hypha was sealed where its presence doesn't
 * say so, and a hypha handed on, which no field anywhere says, each
 * where the cell is not parked or sent in the day. Either is read only
 * from the hypha's record, a read at every need on the person's
 * machine, which waits on a wake counted of such a cell.
 *
 * A list in which no record says a count is a node that keeps none: it
 * passes nobody by for silence, since every parked cell would read
 * silent there. A count is as the node asked holds it: a message that
 * node never held is one its sender reads silent by.
 *
 * The asker is never passed by, whatever its own presence says: the
 * walk sets out from it, and it takes no need of its own either way.
 */

import { isSealedStatus } from "../internal/quest/status.ts";
import type { NeedAsked, Reach } from "./need-route.ts";
import type { RestedCell } from "./need-start.ts";
import { recordsOf } from "./node-records.ts";
import { saysParked } from "./parked.ts";
import type { Presence } from "./presence.ts";

/** The cells there that a need may pass by, as their presences say. */
export interface AtRest {
	/** Each address of a cell whose own presence says its hypha is sealed. */
	readonly sealed: ReadonlySet<string>;
	/** Each parked cell, by the addresses it answers to. */
	readonly parked: readonly (readonly string[])[];
}

/** The cells among `present` whose hypha is sealed, and those parked. */
export function atRest(
	present: readonly Pick<Presence, "addresses" | "state" | "questInfo">[],
): AtRest {
	return {
		sealed: new Set(
			present
				.filter((one) => isSealedStatus(one.questInfo?.status))
				.flatMap((one) => one.addresses),
		),
		parked: present.filter(saysParked).map((one) => one.addresses),
	};
}

/**
 * Each cell at rest among `passed`, once, with the hypha its presence
 * among `present` names: what a cell started past them is told
 * (need-start.ts), so it reads their record and wakes none of them.
 * Only a presence that is itself at rest says a hypha, so a live cell
 * that answers to the same address lends it none of its own.
 */
export function restedCells(
	passed: readonly string[],
	present: readonly Pick<
		Presence,
		"addresses" | "quest" | "state" | "questInfo"
	>[],
): RestedCell[] {
	const resting = present.filter(
		(one) => saysParked(one) || isSealedStatus(one.questInfo?.status),
	);
	const told = new Set<unknown>();
	return passed.flatMap((address) => {
		const cell = resting.find((one) => one.addresses.includes(address));
		if (told.has(cell ?? address)) return [];
		told.add(cell ?? address);
		return [
			cell?.quest === undefined ? { address } : { address, hypha: cell.quest },
		];
	});
}

/**
 * The cells a node's tie list says sent in the last day: an end of a
 * pair's tie whose side of `today` holds a message, and a cell whose
 * own talk does. Nothing where no record says a count at all.
 */
function sentInTheLastDay(ties: string): ReadonlySet<string> | undefined {
	const sent = new Set<string>();
	let counted = false;
	for (const { key, today } of recordsOf(ties)) {
		if (typeof key !== "string" || !key.startsWith("tie:")) continue;
		const ends = key.slice("tie:".length).split("~");
		const counts: unknown[] = Array.isArray(today) ? today : [today];
		ends.forEach((end, side) => {
			const count = counts[side];
			if (typeof count !== "number") return;
			counted = true;
			if (count > 0) sent.add(end);
		});
	}
	return counted ? sent : undefined;
}

/**
 * `reach` as a need `asked` is routed over it once the cells `rest`
 * names are judged by the node's `ties`, its tie list as answered:
 * each cell passed by is there no longer, and no tie says it spoke, so
 * it owns nothing. Where one of them works on a word of the need, the
 * need goes by the list of cells once no hub or tie reaches another.
 * `reach` itself where none but the asker is passed by.
 */
export function passingBy(
	asked: Pick<NeedAsked, "words" | "asker" | "selves">,
	reach: Reach,
	ties: string,
	rest: AtRest,
): Reach {
	const sent = sentInTheLastDay(ties);
	const silent =
		sent === undefined
			? []
			: rest.parked.filter((cell) => !cell.some((one) => sent.has(one)));
	const passed = new Set([...rest.sealed, ...silent.flat()]);
	for (const own of [asked.asker, ...(asked.selves ?? [])]) passed.delete(own);
	if (passed.size === 0) return reach;
	const saying = new Set(asked.words);
	const worksOnIt = reach.foragers.some(
		({ address, words }) =>
			passed.has(address) && words.some((word) => saying.has(word)),
	);
	return {
		...reach,
		live: (address) => !passed.has(address) && reach.live(address),
		ties: new Map(
			[...reach.ties].map(([cell, tied]) => [
				cell,
				passed.has(cell) ? tied.map((tie) => ({ ...tie, spoke: false })) : tied,
			]),
		),
		...(worksOnIt ? { far: true as const } : {}),
	};
}
