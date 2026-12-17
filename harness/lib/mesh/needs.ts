/**
 * What every cell on the mesh waits on the person for, as the map and
 * the CLI read it: `mycelium cells --standing needs-you -o json`, a cell
 * a line (KP0L6A's surfaces table, 24 November). A pi session reads the
 * same, so Joel sees in the window he is in what the launcher shows him
 * (Joel, 24 November: "any interface i'm in should be directly engagable
 * to a meaningful level").
 *
 * The listing's `asks` is a line the node cuts. Beside it the node
 * gives `asked`, the ask whole, and `choices`, the answers it offers;
 * both are kept, so a pick can show the want whole before it goes
 * anywhere.
 *
 * The listing's `since` is when the cell's session began, which the node
 * makes from its id so a row never changes place: it orders the rows and
 * is never an ask's age. When the ask began is the line's `asks_since`,
 * which a node that writes it gives for every kind of want, a blocked
 * cell's and one out of reach too: the start of the latest asking, so an
 * ask ended and asked again says the wait of its last asking alone. A
 * node from before that field says the time only in the line's `want`,
 * as the want's kind, an @ and the time, and only for a question or an
 * approval with a choice on a machine it reaches. A line with neither
 * says no time its ask began.
 */

import { isRecord } from "../internal/record.ts";
import { oneLine } from "./one-line.ts";
import { firstUnread } from "./unread-lines.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** The command line that lists every cell needing the person. */
export const NEEDS_COMMAND = [
	"cells",
	"--standing",
	"needs-you",
	"-o",
	"json",
] as const;

/**
 * The most of an ask kept whole, in code points: a long ask with its
 * table is under half of it, and past it the rest is read in its window.
 */
export const MOST_ASKED = 8000;

/** The most answers kept of those an ask offers. */
const MOST_CHOICES = 8;

/** What an ask cut at its bound ends on. */
const CUT_HERE = "(Cut here: the rest is in its window.)";

/** One cell waiting on the person. */
export interface Need {
	/** The cell's address. */
	readonly name: string;
	readonly title: string;
	/** What it asks of him, on one line. */
	readonly asks: string;
	/** The ask whole, its lines kept, where the node gives it. */
	readonly asked?: string;
	/** The answers it offers, by their labels, where it offers any. */
	readonly choices?: readonly string[];
	/**
	 * When its session began, as an ISO time, where the node says: what
	 * the rows are ordered by, and never how long its ask has waited.
	 */
	readonly since?: string;
	/**
	 * When its ask began, as an ISO time in UTC, where the line says one
	 * that reads as a time, by itself or in its want; absent on every
	 * other line.
	 */
	readonly askedSince?: string;
	readonly machine?: string;
	readonly quest?: string;
	/** The id of the cell's session, where the line says one. */
	readonly session?: string;
	/**
	 * The machine its ask is answered on, where this machine's node
	 * holds only a relayed record of its session (relayed-sessions.ts).
	 */
	readonly answeredOn?: string;
}

/**
 * The needs a listing's lines hold, the cell whose session began first
 * at the top; a line that is no cell, or names no cell, is skipped. Each
 * text is held to one line, since another session wrote it.
 */
export function needsFrom(listing: string): Need[] {
	return listing
		.split("\n")
		.flatMap((line) => {
			const need = needOf(line);
			return need ? [need] : [];
		})
		.sort((one, other) => {
			const [first, second] = [sinceOf(one), sinceOf(other)];
			if (first === second) return 0;
			return first < second ? -1 : 1;
		});
}

/**
 * The listing's first line when it holds lines and none is a cell, so
 * it is in a shape this harness can't read; nothing when it reads.
 */
export function unreadNeeds(listing: string): string | undefined {
	return firstUnread(listing, (line) => needOf(line) !== undefined);
}

/** The need one line of the listing holds, or none. */
function needOf(line: string): Need | undefined {
	if (line.trim() === "") return undefined;
	let value: unknown;
	try {
		value = JSON.parse(line);
	} catch {
		// A line torn or not JSON is no cell: the rest still read.
		return undefined;
	}
	if (!isRecord(value)) return undefined;
	const cell = value;
	if (typeof cell.name !== "string" || cell.name === "") return undefined;
	const said = (field: unknown) =>
		typeof field === "string" && field.trim() !== ""
			? oneLine(field)
			: undefined;
	const since = said(cell.since);
	const askedSince = zonedTimeOf(cell.asks_since) ?? wantSinceOf(cell.want);
	const machine = said(cell.machine);
	const quest = said(cell.quest);
	const session = said(cell.id);
	const asked = wholeOf(cell.asked);
	const choices = labelsOf(cell.choices);
	return {
		name: oneLine(cell.name),
		title: said(cell.title) ?? "",
		asks: said(cell.asks) ?? said(cell.doing) ?? "",
		...(asked !== undefined ? { asked } : {}),
		...(choices.length > 0 ? { choices } : {}),
		...(since !== undefined && Number.isFinite(Date.parse(since))
			? { since }
			: {}),
		...(askedSince !== undefined ? { askedSince } : {}),
		...(machine !== undefined ? { machine } : {}),
		...(quest !== undefined ? { quest } : {}),
		...(session !== undefined ? { session } : {}),
	};
}

/**
 * An ask whole: its lines kept and each held to a line, since another
 * session wrote it, and cut at its bound with a line that says so.
 * Nothing where the node gave no words.
 */
function wholeOf(field: unknown): string | undefined {
	if (typeof field !== "string") return undefined;
	const whole = field.split(/\r?\n/).map(oneLine).join("\n").trim();
	if (whole === "") return undefined;
	// By code point, so a cut never splits a surrogate pair.
	const points = [...whole];
	return points.length > MOST_ASKED
		? `${points.slice(0, MOST_ASKED).join("")}\n${CUT_HERE}`
		: whole;
}

/** The labels of the answers an ask offers, each on a line. */
function labelsOf(field: unknown): string[] {
	if (!Array.isArray(field)) return [];
	return field
		.flatMap((choice) => {
			const label = isRecord(choice) ? choice.label : choice;
			return typeof label === "string" && label.trim() !== ""
				? [oneLine(label)]
				: [];
		})
		.slice(0, MOST_CHOICES);
}

/**
 * When the ask a line's `want` names began: the text after its last @,
 * kept only where it is a date and time with its zone. Nothing for a
 * line with no want, or a want that ends on no such time.
 */
function wantSinceOf(want: unknown): string | undefined {
	if (typeof want !== "string") return undefined;
	const at = want.lastIndexOf("@");
	return at < 0 ? undefined : zonedTimeOf(want.slice(at + 1));
}

/**
 * When a need's session began, for ordering; one that doesn't say goes
 * last.
 */
function sinceOf(need: Need): number {
	return need.since === undefined
		? Number.POSITIVE_INFINITY
		: Date.parse(need.since);
}
