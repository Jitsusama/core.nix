import { describe, expect, it } from "vitest";
import {
	coAuthorTrailer,
	endsOnOurTrailer,
	formatModelName,
} from "../../../../lib/internal/guardian/commit-trailer.ts";

describe("coAuthorTrailer", () => {
	it("formats the model name and falls back without one", () => {
		expect(coAuthorTrailer("claude-opus-4-6-20250101")).toBe(
			"Co-Authored-By: AI (Claude Opus 4.6 via Pi) <noreply@pi.dev>",
		);
		expect(coAuthorTrailer(null)).toBe(
			"Co-Authored-By: AI via Pi <noreply@pi.dev>",
		);
	});
});

describe("a commit message that ends on our trailer", () => {
	it.each([
		["with a model", coAuthorTrailer("claude-opus-4-6")],
		["with none", coAuthorTrailer(null)],
	])("is one whose last line is the trailer %s", (_, trailer) => {
		expect(
			endsOnOurTrailer(`Merge pull request #7\n\nA title\n\n${trailer}\n\n`),
			"the trailer last, blank lines after",
		).toBe(true);
		expect(endsOnOurTrailer(trailer), "the trailer alone").toBe(true);
	});

	it.each([
		["has no trailer", "Merge pull request #7 from someone/a-change"],
		[
			"carries it above another line",
			`A title\n\n${coAuthorTrailer(null)}\nSigned-off-by: Someone <s@example.com>`,
		],
		[
			"names another co-author",
			"A title\n\nCo-Authored-By: Someone <someone@example.com>",
		],
		["is empty", ""],
	])("is not one that %s", (_, message) => {
		expect(endsOnOurTrailer(message), message).toBe(false);
	});
});

describe("formatModelName", () => {
	it("strips the date suffix and joins version digits", () => {
		expect(formatModelName("claude-sonnet-4-20250514")).toBe("Claude Sonnet 4");
		expect(formatModelName("claude-opus-4-6")).toBe("Claude Opus 4.6");
	});
});
