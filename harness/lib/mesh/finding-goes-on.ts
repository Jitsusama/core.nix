/**
 * Where a finding or an answer for a cell no presence holds goes on by
 * itself, and what its sender and its reader are told of that.
 *
 * A finding is for whoever owns what it is about, and a cell that has
 * ended owns nothing. A send to its address was refused with the way
 * to take: the other cells showing a presence on its hypha, or with
 * none, a need. On 18 December 2026 that refusal was counted five
 * times in five sessions in a day on one machine, and each sender paid
 * a second call with the same words to take the way it had just been
 * told. So a finding takes that way by itself.
 *
 * An answer does too: an fyi or a finding that names what it answers.
 * It is owed, so its sender can't drop it, and the refusal named the
 * cell to send it to. On the same day that refusal was counted five
 * times in five sessions on another machine, each paying the second
 * call. An answer goes to the other cells on the hypha, or with none
 * to the cell a record names as starting the ended one, which holds
 * what that cell left. It goes to no need: its words say what it
 * answers, not what work it is, so with neither it stays refused.
 *
 * Nothing else goes on. A question starts a turn in the cell it is put
 * to, and an fyi that answers nothing is context for the one cell
 * named, which no other cell asked for. Nor does one whose cell is
 * being carried between two machines: it is sent again once the cell
 * lands.
 *
 * It goes to every other cell on the hypha, where the refusal left
 * its sender to choose one: neither starts a turn in a cell, and its
 * sender knows no better than the mesh which of them reads.
 */

import {
	type CellAsker,
	carriedNow,
	hyphaNamed,
	type KnownCell,
	whereSaid,
} from "./known-cell.ts";
import { oneLine, plainQuotes } from "./one-line.ts";

/** What is sent: its intent, and whether it names what it answers. */
export interface Sent {
	readonly intent: "finding" | "fyi";
	readonly answers: boolean;
}

/** A finding of its own, which answers nothing. */
const FINDING: Sent = { intent: "finding", answers: false };

/** Where a send for a cell no presence holds goes in its place. */
export interface GoesOn {
	/** The cell it was addressed to, as the records know it. */
	readonly cell: KnownCell;
	/** The intent it was sent with, which it goes on as. */
	readonly intent: Sent["intent"];
	/**
	 * The other cells showing a presence on its hypha, or the starter;
	 * with none, a need.
	 */
	readonly to: readonly string[];
	/**
	 * The cell a record names as starting the ended one, where an answer
	 * goes to it: no other cell shows a presence on the hypha.
	 */
	readonly starter?: CellAsker;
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
 * Where `sent` for `known` goes on, a finding of its own unless said:
 * nothing where its cell is being carried at `now`, or where it is an
 * answer and neither a cell on the hypha nor a starter is known.
 */
export function goesOn(
	known: KnownCell,
	now: Date,
	sent: Sent = FINDING,
): GoesOn | undefined {
	if (carriedNow(known, now)) return undefined;
	const { intent } = sent;
	if (known.on.length > 0) return { cell: known, intent, to: known.on };
	if (sent.answers) {
		const starter = known.asker;
		return starter === undefined
			? undefined
			: { cell: known, intent, to: [starter.address], starter };
	}
	const about = aboutOf(known);
	return {
		cell: known,
		intent,
		to: [],
		...(about === undefined ? {} : { about }),
	};
}

/**
 * What a send that went on opens with, so the cell that reads it
 * knows it was written to another and why it came.
 */
export function sentOnLead(on: GoesOn): string {
	const { address, hypha } = on.cell;
	const its = hypha === undefined ? "" : `, and its hypha is ${hypha.id}`;
	return `The mesh sent this ${on.intent} on: it was addressed to ${address}, which no session goes by now${its}.`;
}

/**
 * What the sender is told: why no session answers at the cell's
 * address, then where the send went in its place.
 */
export function wentOnSaid(on: GoesOn, now = new Date()): string {
	const { hypha } = on.cell;
	const went = `${whereSaid(on.cell, now)} This ${on.intent} went on by itself to`;
	if (on.starter !== undefined) {
		const names =
			on.starter.by === "record"
				? "its hypha's record names as the cell that asked for it"
				: "its machine's node names as the cell that started it";
		return `${went} ${on.starter.address}, which ${names}.`;
	}
	if (on.to.length > 0 && hypha !== undefined) {
		const shows = on.to.length === 1 ? "shows" : "show";
		return `${went} ${on.to.join(" and ")}, which ${shows} a presence on its hypha ${hyphaNamed(hypha)}.`;
	}
	return on.about === undefined || hypha === undefined
		? `${went} need, about its own words.`
		: `${went} need, about its hypha ${hyphaNamed(hypha)}, which no other live cell shows a presence on.`;
}
