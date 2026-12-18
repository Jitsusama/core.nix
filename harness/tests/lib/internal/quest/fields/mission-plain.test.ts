/**
 * A mission said in plain words is read from a presence with nothing
 * written out again, and one that is not plain is held to one line as
 * it always was.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	missionHeld,
	missionLine,
} from "../../../../../lib/internal/quest/fields/mission.ts";

afterEach(() => {
	vi.restoreAllMocks();
});

const said = {
	purpose: "Make the launcher open in under 50 ms.",
	end: { when: "head merged, figure told" },
	by: "cell",
	at: "2026-12-12T18:00:00.000Z",
	changes: 0,
};

describe("a mission said in plain words", () => {
	it("is read whole with nothing replaced", () => {
		const replaced = vi.spyOn(String.prototype, "replace");

		const held = missionHeld(said);

		expect(replaced).not.toHaveBeenCalled();
		expect(held).toEqual(said);
	});
});

describe("a mission that is not plain words", () => {
	it.each([
		["two spaces inside", "Make the launcher  open."],
		["a space after it", "Make the launcher open. "],
		["a newline inside", "Make the launcher\nopen."],
		["a tab inside", "Make the launcher\topen."],
		["a control inside", "Make the launcher\x07 open."],
		["the delete control inside", "Make the launcher\x7f open."],
	])("is not read where its purpose holds %s", (_what, purpose) => {
		expect(missionHeld({ ...said, purpose })).toBeUndefined();
	});

	it("is read where its purpose holds a letter past the plain ones", () => {
		const purpose = "Ouvrir le caf\u00e9 en 50 ms.";

		expect(missionHeld({ ...said, purpose })).toEqual({ ...said, purpose });
	});

	it.each([
		["two spaces inside", "Make it  open.", "Make it open."],
		["a newline inside", "Make it\nopen.", "Make it open."],
		["a control inside", "Make it\x07 open.", "Make it open."],
		["a space at each end", " Make it open. ", "Make it open."],
		["plain words", "Make it open.", "Make it open."],
	])("is kept on one line where said with %s", (_what, text, line) => {
		expect(missionLine(text)).toEqual({ line });
	});
});
