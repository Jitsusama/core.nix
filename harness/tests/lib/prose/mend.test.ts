/**
 * A text whose only prose findings are characters with one plain
 * spelling is mended, not refused: a single Unicode ellipsis cost a
 * second call carrying a whole description. Anything a writer must
 * judge leaves the text as it was written.
 */

import { describe, expect, it } from "vitest";
import { mendPlainSpellings } from "../../../lib/prose/index.ts";

describe("mending a text's plain spellings", () => {
	it("spells an ellipsis as three periods and makes curly quotes straight", () => {
		const mended = mendPlainSpellings(
			"It waits\u2026 then says \u201Cdone\u201D and it\u2019s over.",
		);

		expect(mended?.text).toBe('It waits... then says "done" and it\'s over.');
	});

	it("says what it changed and how many of each", () => {
		const mended = mendPlainSpellings("One\u2026 two\u2026 \u201Cthree\u201D");

		expect(mended?.said).toBe(
			"Mended in its description as sent: 2 Unicode ellipsis characters to three periods, 2 curly quotes to straight ones.",
		);
	});

	it("names only the kind it found", () => {
		expect(mendPlainSpellings("It waits\u2026")?.said).toBe(
			"Mended in its description as sent: 1 Unicode ellipsis character to three periods.",
		);
	});

	it("leaves what stands in code as it was written", () => {
		const mended = mendPlainSpellings(
			"The gate said `wait\u2026` and then\u2026\n```\n\u201Cquoted\u201D\n```\n",
		);

		expect(mended?.text).toBe(
			"The gate said `wait\u2026` and then...\n```\n\u201Cquoted\u201D\n```\n",
		);
	});

	it.each([
		["an emdash beside them", "It waits\u2026 \u2014 then goes."],
		["a spelling beside them", "The color fades\u2026"],
		["nothing to mend", "Plain words, plainly spelled."],
	])("mends nothing in a text that holds %s", (_what, text) => {
		expect(mendPlainSpellings(text)).toBeUndefined();
	});
});
