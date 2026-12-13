/**
 * The footer's marks each take one cell, since the line counts every
 * status's columns and a mark drawn double would push the line past its
 * width or leave a gap beside it.
 */
import { visibleWidth } from "@earendil-works/pi-tui";
import { describe, expect, it } from "vitest";
import {
	FENCE_STATUS_KEY,
	FOOTER_GLYPH,
	footerMark,
	footerShare,
	statusTone,
	staysOnOwnLine,
} from "../../../lib/ui/footer-mark.ts";

const plain = { fg: (_colour: string, text: string) => text };

// The tree names one thing two ways, a fence and a sandbox, and keys
// its statuses by a subject or an extension's name, so the rule knows
// either word wherever a key holds it as a word.
describe("a status that stays on pi's own line", () => {
	it("is one keyed as the fence's, or by a name with fence or sandbox as a word", () => {
		const keys = [
			FENCE_STATUS_KEY,
			"fence-workflow",
			"mesh-fence",
			"sandbox",
			"shell-sandbox",
			"Fence",
			"fence_kind",
			"fence.kind",
			"fence:strict",
		];

		expect(keys.filter(staysOnOwnLine)).toEqual(keys);
	});

	it("is no other, a longer word that holds one of the two included", () => {
		expect(
			["fenced", "defence", "sandboxed", "mesh", "guard-policy", ""].filter(
				staysOnOwnLine,
			),
		).toEqual([]);
	});
});

describe("the footer's marks", () => {
	it.each(Object.entries(FOOTER_GLYPH))("%s takes one cell", (_name, glyph) => {
		expect(visibleWidth(glyph)).toBe(1);
	});

	it("counts only past one", () => {
		expect(footerMark("budget", "dim", plain)).toBe(FOOTER_GLYPH.budget);
		expect(footerMark("failed", "error", plain, 1)).toBe(FOOTER_GLYPH.failed);
		expect(footerMark("failed", "error", plain, 3)).toBe(
			`${FOOTER_GLYPH.failed} 3`,
		);
	});

	it("shows a share only when given one, and never past all of it", () => {
		expect(footerShare("budget", "dim", plain)).toBe(FOOTER_GLYPH.budget);
		expect(footerShare("budget", "warning", plain, 84)).toBe(
			`${FOOTER_GLYPH.budget} 84%`,
		);
		expect(footerShare("budget", "error", plain, 312)).toBe(
			`${FOOTER_GLYPH.budget} 100%`,
		);
	});
});

describe("the tone a painted status wears", () => {
	const painting = {
		fg: (colour: string, text: string) => `<${colour}>${text}</>`,
	};

	it.each([
		["a failed check", footerMark("failed", "error", painting), "alert"],
		[
			"a warning with a quiet count",
			footerMark("retrying", "warning", painting, 3),
			"warning",
		],
		[
			"both, the stronger",
			`${footerMark("away", "warning", painting)} ${footerMark("failed", "error", painting)}`,
			"alert",
		],
		[
			"words before a mark",
			`checks ${footerMark("failed", "error", painting)}`,
			"alert",
		],
		["a quiet mark", footerMark("background", "muted", painting, 2), undefined],
		["words with no paint", "error: warning", undefined],
	])("is read from its paint: %s", (_what, painted, tone) => {
		expect(statusTone(painted, painting)).toBe(tone);
	});

	it("is none under a theme that paints nothing, or another than painted it", () => {
		const mark = footerMark("failed", "error", painting);
		// The terminal's own colour, which is also what ends every paint.
		const unpainted = {
			fg: (colour: string, text: string) =>
				colour === "error" ? `</>${text}</>` : `<${colour}>${text}</>`,
		};

		expect(
			statusTone(footerMark("background", "muted", unpainted, 2), unpainted),
			"an error painted as every paint ends",
		).toBeUndefined();

		expect(statusTone(FOOTER_GLYPH.failed, plain)).toBeUndefined();
		expect(
			statusTone(mark, { fg: (colour, text) => `[${colour}]${text}` }),
		).toBeUndefined();
	});
});
