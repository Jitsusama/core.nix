/**
 * A line that is already one line of plain words is answered as it
 * came, with nothing replaced; every other text is folded as before.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { BREAK, oneLine } from "../../../lib/mesh/one-line.ts";

afterEach(() => {
	vi.restoreAllMocks();
});

/** A text folded with no question asked of it first. */
const folded = (text: string) =>
	text.replace(new RegExp(`${BREAK}+`, "gu"), " ").trim();

describe("a line of plain words", () => {
	it("is answered with nothing replaced", () => {
		const replaced = vi.spyOn(String.prototype, "replace");

		const line = oneLine("Reviewing a peer's change; 3 of 4 checks pass.");

		expect(replaced).not.toHaveBeenCalled();
		expect(line).toBe("Reviewing a peer's change; 3 of 4 checks pass.");
	});

	it("is answered so at each of its edges: one word, a tilde, a bang", () => {
		const replaced = vi.spyOn(String.prototype, "replace");

		const lines = ["listening", "~", "!", "a b"].map(oneLine);

		expect(replaced).not.toHaveBeenCalled();
		expect(lines).toEqual(["listening", "~", "!", "a b"]);
	});
});

describe("a text that is not one line of plain words", () => {
	it.each([
		["nothing", ""],
		["one space", " "],
		["a space before it", " a"],
		["a space after it", "a "],
		["two spaces inside", "a  b"],
		["a tab inside", "a\tb"],
		["a newline inside", "a\nb"],
		["a newline after it", "a b\n"],
		["a carriage return and newline", "a\r\nb"],
		["the unit separator", "a\x1fb"],
		["the delete control", "a\x7fb"],
		["the next line control", "a\u0085b"],
		["a space that does not break", "a\u00a0b"],
		["a line separator", "a\u2028b"],
		["a zero width space", "a\u200bb"],
		["a right to left override", "a\u202eb"],
		["a blank Braille pattern", "a\u2800b"],
		["a byte order mark before it", "\ufeffa"],
		["a tag character", "a\u{e0041}b"],
		["half a surrogate pair", "a\ud83db"],
		["a letter with an accent", "caf\u00e9 ouvert"],
		["an emoji", "done \u{1f389} now"],
	])("is folded as it was: %s", (_what, text) => {
		expect(oneLine(text)).toBe(folded(text));
	});

	it("keeps a letter past the plain ones and folds the break beside it", () => {
		expect(oneLine("caf\u00e9\n ouvert")).toBe("caf\u00e9 ouvert");
	});
});
