/**
 * A plain line is words of printable ASCII with single spaces between
 * them: every other text is not one, so it is folded as it always was.
 */

import { describe, expect, it } from "vitest";
import { isPlainLine } from "../../../lib/internal/plain-line.ts";

describe("whether a text is one line of plain words", () => {
	it.each([
		["one word", "listening"],
		["words with a space between each", "Reviewing a peer's change"],
		["the first and last printable characters", "! ~"],
		["marks a path or a time holds", "/srv/kestrel 2026-12-18T08:14:09.518Z"],
	])("is so for %s", (_what, text) => {
		expect(isPlainLine(text), JSON.stringify(text)).toBe(true);
	});

	it.each([
		["nothing", ""],
		["one space", " "],
		["a space before it", " a"],
		["a space after it", "a "],
		["two spaces inside", "a  b"],
		["a tab", "a\tb"],
		["a newline", "a\nb"],
		["a newline after it", "a b\n"],
		["the unit separator, below the space", "a\x1fb"],
		["the delete control, above the tilde", "a\x7fb"],
		["a space that does not break", "a\u00a0b"],
		["a letter with an accent", "caf\u00e9"],
		["a zero width space", "a\u200bb"],
		["half a surrogate pair", "a\ud83db"],
		["an emoji", "done \u{1f389}"],
	])("is not so for %s", (_what, text) => {
		expect(isPlainLine(text), JSON.stringify(text)).toBe(false);
	});

	it.each([
		["a number", 50],
		["null", null],
		["a list of one word", ["listening"]],
	])("is not so for what is no text: %s", (_what, value) => {
		expect(isPlainLine(value as unknown as string), JSON.stringify(value)).toBe(
			false,
		);
	});
});
