/**
 * What makes an ask whole, said beside its line: what led to it, the
 * options, the one its session would choose and what it holds up.
 *
 * A session is taught to put a question to its person whole, and of
 * sixty asks read from the week to 15 December 2026 none held every
 * part: fifty-eight said what was being decided, six what led to it
 * and three what it held up. Said in prose they can't be told from
 * the rest of a reply, so nothing could show them where the question
 * is shown, and nothing could count which were missing. A session
 * now says each on a line of its own under its `Needs you:` line,
 * opening with its label, and the lines are lifted here into `parts`
 * on the want.
 *
 * Each part is one line, held to {@link PART_CHARS}, and left out
 * where it says nothing: a reader shows what is there and guesses
 * nothing from the ask's whole. A want with no part has no `parts`
 * at all, as every want from before had none.
 */

import { oneLine } from "../../mesh/one-line.ts";

/** The parts of an ask, each one line, each there only where it was said. */
export interface WantParts {
	/** What led to the question, as it follows "Led to it:". */
	readonly ledTo?: string;
	/** The options and where each leads, as they follow "Options:". */
	readonly options?: string;
	/** The option its session would choose, as it follows "I'd choose:". */
	readonly recommended?: string;
	/** What waits on the answer, as it follows "Holds up:". */
	readonly holdsUp?: string;
}

/** The parts by name, in the order a reply says them. */
export const PART_NAMES = [
	"ledTo",
	"options",
	"recommended",
	"holdsUp",
] as const;

/**
 * The longest a part is said at: two or three sentences, which is
 * what a card has room for under a question. A part cut ends on an
 * ellipsis, which is how the cuts are counted.
 */
export const PART_CHARS = 300;

/** `line` held to {@link PART_CHARS}, a cut never splitting a character. */
function held(line: string): string {
	if (line.length <= PART_CHARS) return line;
	const last = line.charCodeAt(PART_CHARS - 2);
	// The first half of a pair at the cut would be left alone: it goes too.
	const splits = last >= 0xd800 && last <= 0xdbff;
	const end = PART_CHARS - (splits ? 2 : 1);
	return `${line.slice(0, end).trimEnd()}\u2026`;
}

/**
 * The parts `value` says, read from outside or from a reply: each a
 * string made one line by `clean` and this, held to
 * {@link PART_CHARS}, and left out where nothing is left of it; or
 * nothing where it says no part.
 */
export function partsOf(
	value: unknown,
	clean: (text: string) => string = (text) => text,
): WantParts | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const said = value as Record<string, unknown>;
	const parts: { -readonly [name in keyof WantParts]: string } = {};
	for (const name of PART_NAMES) {
		const part = said[name];
		if (typeof part !== "string") continue;
		const line = held(oneLine(clean(part)));
		if (line !== "") parts[name] = line;
	}
	return Object.keys(parts).length > 0 ? parts : undefined;
}

/** Whether two asks say the same parts, or both none. */
export function sameParts(
	one: WantParts | undefined,
	other: WantParts | undefined,
): boolean {
	return PART_NAMES.every((name) => one?.[name] === other?.[name]);
}
