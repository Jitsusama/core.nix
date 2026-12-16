/**
 * A panel said whole: what a session whose pi draws nothing would have
 * drawn of a panel past its want's line and its choices, so a window
 * that reads the session from its node can draw the panel itself.
 *
 * It rides the want that waits on the panel's answer (wants.ts), since
 * the want already says the panel's line, its choices and the id an
 * answer names. What is added here is the rest: its title, and every
 * line of its content.
 *
 * Each line is said as its writer wrote it: plain text, with no escape
 * sequence and no colour, and never wrapped, since the window that
 * draws it knows its own width and a line laid for another breaks
 * twice there (U30BT9, 16 December). A want rides its session's
 * presence, rewritten at each change and read by every peer, so the
 * body is held to the bound a look's text is (`LOOK_TEXT_CHARS` in
 * wants.ts), and one past it stops at a line's end and says how many
 * lines it left out.
 */

import { headOfText } from "../../mesh/looks/text.ts";
import { unescaped } from "../../mesh/shown-line.ts";
import { isRecord } from "../record.ts";

/** A panel as its want says it. */
export interface SaidPanel {
	/** What it is headed by, on one line, where it has a title. */
	readonly title?: string;
	/** Its content, a line each, as written. */
	readonly body: readonly string[];
	/** How many lines past its bound were left out, where any were. */
	readonly cut?: number;
}

/**
 * The most a panel's body holds: each line counts its characters and
 * one more, for its end, so no number of empty lines passes it.
 */
export const PANEL_BODY_CHARS = 32_000;

/** The longest a panel's title is said at. */
export const PANEL_TITLE_CHARS = 200;

/**
 * What a line may not hold: a control or format character or a line or
 * paragraph separator, each but the tab, which a diff or a table is
 * laid by, so what draws the line is shown what its panel says, with
 * no mark turning it. Nor half of a surrogate pair with no other half:
 * written to a presence it is an escape a reader holding text to whole
 * characters refuses, the presence with it.
 */
const DROPPED = /(?!\t)[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}]/gu;

/** What ends a line inside a string a renderer gave as one. */
const LINE_ENDS = /\r?\n/u;

/** `text` on lines of its own, each plain and with no space left at its end. */
function plainLines(text: string): string[] {
	return unescaped(text)
		.split(LINE_ENDS)
		.map((line) => line.replace(DROPPED, "").trimEnd());
}

/**
 * The panel a `title` and the `lines` drawn under it make: the title on
 * one line, each line plain, the blank lines at the end dropped, and
 * the body stopped at the last line its bound holds, saying how many it
 * left out beside the `cut` an earlier reading of it already had.
 */
export function panelSaid(
	title: string | undefined,
	lines: readonly string[],
	cut = 0,
): SaidPanel {
	const plain = lines.flatMap(plainLines);
	while (plain.at(-1) === "") plain.pop();
	const body: string[] = [];
	let held = 0;
	for (const line of plain) {
		held += line.length + 1;
		if (held > PANEL_BODY_CHARS) break;
		body.push(line);
	}
	const left = plain.length - body.length + cut;
	const heading = plainLines(title ?? "")
		.join(" ")
		.trim();
	return {
		...(heading === "" ? {} : { title: headOf(heading, PANEL_TITLE_CHARS) }),
		body,
		...(left > 0 ? { cut: left } : {}),
	};
}

/**
 * `text` held to `most`, ended with an ellipsis where it was cut, and
 * cut between two characters, never through a pair.
 */
function headOf(text: string, most: number): string {
	return text.length <= most
		? text
		: `${headOfText(text, most - 1).trimEnd()}\u2026`;
}

/** Whether `line` is one a panel says: plain, and one line. */
function isLine(line: unknown): line is string {
	return typeof line === "string" && line.search(DROPPED) === -1;
}

/**
 * A panel read from outside, or nothing when it is not one: a body
 * that is a list of plain lines within {@link PANEL_BODY_CHARS}, kept
 * whole or not at all, since a body cut short unsaid would read as all
 * its session drew. Its title and its count of lines left out are kept
 * where each holds its shape, and left out alone where it doesn't.
 */
export function panelFrom(value: unknown): SaidPanel | undefined {
	if (!isRecord(value) || !Array.isArray(value.body)) return undefined;
	const body: string[] = [];
	let held = 0;
	for (const line of value.body) {
		if (!isLine(line)) return undefined;
		held += line.length + 1;
		if (held > PANEL_BODY_CHARS) return undefined;
		body.push(line);
	}
	const { title, cut } = value;
	return {
		...(isLine(title) && title !== "" && title.length <= PANEL_TITLE_CHARS
			? { title }
			: {}),
		body,
		...(typeof cut === "number" && Number.isSafeInteger(cut) && cut > 0
			? { cut }
			: {}),
	};
}
