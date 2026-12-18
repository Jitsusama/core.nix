/**
 * Where a finding for a cell no presence holds goes on by itself, and
 * what its sender and its reader are told of that.
 *
 * A finding is for whoever owns what it is about, and a cell that has
 * ended owns nothing. A send to its address was refused with the way
 * to take: the other cells showing a presence on its hypha, or with
 * none, a need. On 18 December 2026 that refusal was counted five
 * times in five sessions in a day on one machine, and each sender paid
 * a second call with the same words to take the way it had just been
 * told. So a finding takes that way by itself.
 *
 * Only a finding does. A question starts a turn in the cell it is put
 * to, and an fyi is context for the one cell named, which no other
 * cell asked for. Nor does one whose cell is being carried between
 * two machines: it is sent again once the cell lands.
 *
 * It goes to every other cell on the hypha, where the refusal left
 * its sender to choose one: a finding starts no turn in a cell, and
 * its sender knows no better than the mesh which of them reads.
 */

import {
	carriedNow,
	hyphaNamed,
	type KnownCell,
	whereSaid,
} from "./known-cell.ts";
import { oneLine, plainQuotes } from "./one-line.ts";

/** Where a finding for a cell no presence holds goes in its place. */
export interface GoesOn {
	/** The cell it was addressed to, as the records know it. */
	readonly cell: KnownCell;
	/** The other cells showing a presence on its hypha; with none, a need. */
	readonly to: readonly string[];
	/**
	 * What the need is about: its hypha's title, where its record gives
	 * one that is more than its id. Nothing leaves the need to the
	 * finding's own words.
	 */
	readonly about?: string;
}

/** A hypha's title as a need's about, or nothing where it only says its id. */
function aboutOf(known: KnownCell): string | undefined {
	const { hypha } = known;
	if (hypha?.title === undefined) return undefined;
	const title = plainQuotes(oneLine(hypha.title)).trim();
	return title === "" || title.includes(hypha.id) ? undefined : title;
}

/**
 * Where a finding for `known` goes on, or nothing where its cell is
 * being carried at `now`.
 */
export function goesOn(known: KnownCell, now: Date): GoesOn | undefined {
	if (carriedNow(known, now)) return undefined;
	if (known.on.length > 0) return { cell: known, to: known.on };
	const about = aboutOf(known);
	return { cell: known, to: [], ...(about === undefined ? {} : { about }) };
}

/**
 * What a finding sent on opens with, so the cell that reads it knows
 * it was written to another and why it came.
 */
export function sentOnLead(on: GoesOn): string {
	const { address, hypha } = on.cell;
	const its = hypha === undefined ? "" : `, and its hypha is ${hypha.id}`;
	return `The mesh sent this finding on: it was addressed to ${address}, which no session goes by now${its}.`;
}

/**
 * What the finding's sender is told: why no session answers at the
 * cell's address, then where the finding went in its place.
 */
export function wentOnSaid(on: GoesOn, now = new Date()): string {
	const { hypha } = on.cell;
	const went = `${whereSaid(on.cell, now)} This finding went on by itself to`;
	if (on.to.length > 0 && hypha !== undefined) {
		const shows = on.to.length === 1 ? "shows" : "show";
		return `${went} ${on.to.join(" and ")}, which ${shows} a presence on its hypha ${hyphaNamed(hypha)}.`;
	}
	return on.about === undefined || hypha === undefined
		? `${went} need, about its own words.`
		: `${went} need, about its hypha ${hyphaNamed(hypha)}, which no other live cell shows a presence on.`;
}
