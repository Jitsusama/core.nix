/**
 * What an arrival says on its own streams of the scratch it laid
 * (lib/internal/carry/scratch-laid-said.ts).
 */

import { describe, expect, it } from "vitest";
import { laidSaid } from "../../../../lib/internal/carry/scratch-laid-said.ts";

const NAME = "0199aaaa-0000-7000-8000-00000000000a.scratch.tar";

describe("what an arrival says of the scratch it laid", () => {
	it("says what stayed, and nothing where all of it was laid", () => {
		const stayed = [
			{ path: "notes.md", why: "newer here", needed: true },
			{ path: "labs/", why: "a link stands in its way here", needed: true },
		];
		const all = { laid: true, files: 3, bytes: 9, stayed: [], stayedNeeded: 0 };

		expect(laidSaid(all, "skiff")).toBeUndefined();
		expect(
			laidSaid({ ...all, stayed, more: 2, stayedNeeded: 4 }, "skiff"),
		).toBe(
			"its hypha's scratch was laid but for these, which stay as they stand here: notes.md (newer here); labs/ (a link stands in its way here), and 2 more",
		);
	});

	it("ends on where the rest is, where it wasn't laid whole", () => {
		expect(
			laidSaid(
				{
					laid: false,
					files: 0,
					bytes: 0,
					stayed: [{ path: NAME, why: "the archive isn't here", needed: true }],
					stayedNeeded: 1,
				},
				"skiff",
			),
		).toBe(
			`its hypha's scratch wasn't laid whole: ${NAME} (the archive isn't here); what wasn't laid is on skiff while that machine stands`,
		);
		expect(
			laidSaid(
				{
					laid: false,
					files: 1,
					bytes: 4,
					stayed: [{ path: "bulk/skiff/a.tar", why: "a link", needed: true }],
					stayedNeeded: 1,
					partsHere: true,
				},
				"skiff",
			),
		).toBe(
			"its hypha's scratch wasn't laid whole: bulk/skiff/a.tar (a link); what wasn't laid is in the parts that stay here, and an arrival of it asked again lays on from them",
		);
	});
});
