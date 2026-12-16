/**
 * What a cell is sent of a line said into the void: his words whole as
 * a carried line no session reworded, under a sentence saying how it
 * came, with what the launcher attached told apart from what he typed.
 */

import { describe, expect, it } from "vitest";
import {
	type Carried,
	claimedText,
	replyText,
	takenText,
} from "../../../../lib/internal/void-line/need.ts";
import { lineNeedIn } from "../../../../lib/mesh/line-need.ts";

const LINE: Carried = {
	words: "why is this one stuck?\n\nit was green an hour ago",
	at: Date.parse("2026-12-16T14:05:30.000Z"),
	machine: "kestrel",
	rows: ["- tab: Read the gauge · https://github.com/quay/skiff/pull/41"],
};

describe("what the cell that claims a line is sent", () => {
	const text = claimedText(LINE, "14:05", "holds quay/skiff#41 as an alias");

	it("carries his words whole, as a line said into the void to no session", () => {
		expect(lineNeedIn(text)).toMatchObject({
			words: LINE.words,
			how: "void",
			machine: "kestrel",
			at: "2026-12-16T14:05:30.000Z",
		});
	});

	it("says when he said it, that a program sent it and why to this cell", () => {
		const [first = ""] = text.split("\n");

		expect(first).toContain("into the void at 14:05");
		expect(first).toContain("a program sent it straight to you");
		expect(first).toContain(
			"(why you: your cell holds quay/skiff#41 as an alias)",
		);
		expect(first).toContain("«not mine»");
	});

	it("says what the launcher attached after his words, as not his", () => {
		const after = text.slice(text.lastIndexOf("[The line ends.]"));

		expect(after).toContain("in the launcher's words and not theirs:");
		expect(after).toContain(LINE.rows[0]);
	});

	it("says nothing of the launcher where it attached nothing", () => {
		const bare = claimedText(
			{ ...LINE, rows: [] },
			"14:05",
			"is named in his words",
		);

		expect(bare.endsWith("[The line ends.]")).toBe(true);
	});
});

describe("what the cell that has a line is sent after", () => {
	it("carries his reply whole, naming the line it answers", () => {
		const text = replyText({ ...LINE, rows: [] }, "2026-12-16 14:05");

		expect(text.split("\n")[0]).toContain(
			"the line they said into the void at 2026-12-16 14:05",
		);
		expect(lineNeedIn(text)?.words).toBe(LINE.words);
	});

	it("is told to stop when he takes the line back", () => {
		expect(takenText("2026-12-16 14:05")).toContain(
			"took back the line they said into the void at 2026-12-16 14:05: stop work on it",
		);
	});
});
