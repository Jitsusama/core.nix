/**
 * The id a sprout's seed names for its quest is taken only where it is
 * one this harness would have minted for a start of now, and nothing
 * here answers to its tag. One of another form or day is minted over,
 * and the first words say so; one that stands, or that a cell answers
 * to, makes nothing, and the words say that to who asked.
 */

import { describe, expect, it } from "vitest";
import {
	seededId,
	seededRefusedSaid,
	seededUnusedSaid,
} from "../../../../../lib/internal/quest/sessions/seeded-id.ts";

const NOW = new Date("2026-12-16T15:30:00Z");
const ID = "QEST-20261216-KESTR1";

/** What a store and a mesh that hold nothing say, with `over` in their place. */
function here(over: Partial<Parameters<typeof seededId>[1]> = {}) {
	return { now: NOW, stands: () => false, answers: () => false, ...over };
}

describe("the id a sprout's seed names for its quest", () => {
	it("is taken where it was minted today and nothing answers to its tag", () => {
		expect(seededId(ID, here())).toEqual({ use: ID });
	});

	// A starter on one harness mints the id and the session it starts,
	// on another, judges it, so each takes what the other mints.
	it("is taken under either prefix a hypha's id opens with", () => {
		expect(seededId("HYPH-20261216-KESTR1", here())).toEqual({
			use: "HYPH-20261216-KESTR1",
		});
		expect(
			seededId("HYPH-20261216-KESTR1", here({ stands: () => true })),
		).toEqual({ refused: "a hypha of that id or tag stands already" });
	});

	it("is taken where it was minted the day before, as a start over midnight is", () => {
		expect(seededId("QEST-20261215-KESTR1", here())).toEqual({
			use: "QEST-20261215-KESTR1",
		});
	});

	it("is taken by the day the clock reads in UTC, whatever the machine's own", () => {
		const late = new Date("2026-12-16T23:59:59Z");
		expect(seededId("QEST-20261217-KESTR1", here({ now: late }))).toEqual({
			unused: "its date is neither today's nor yesterday's",
		});
		expect(seededId(ID, here({ now: late }))).toEqual({ use: ID });
	});

	it("is left where its date is older or yet to come", () => {
		for (const id of ["QEST-20261214-KESTR1", "QEST-20261217-KESTR1"]) {
			expect(seededId(id, here()), id).toEqual({
				unused: "its date is neither today's nor yesterday's",
			});
		}
	});

	it("is left where it isn't an id as a start mints one", () => {
		for (const id of [
			"KESTR1",
			"qest-20261216-KESTR1",
			"QEST-20261216-kestr1",
			"QEST-20261216-KESTR12",
			"PLAN-20261216-KESTR1",
			"RHIZ-20261216-KESTR1",
		]) {
			expect(seededId(id, here()), id).toEqual({
				unused: "it isn't an id as a start mints one",
			});
		}
	});

	it("is refused where the store holds a hypha of its id or tag", () => {
		const asked: string[] = [];
		const stands = (id: string) => {
			asked.push(id);
			return true;
		};
		expect(seededId(ID, here({ stands }))).toEqual({
			refused: "a hypha of that id or tag stands already",
		});
		expect(asked).toEqual([ID]);
	});

	it("is refused where a cell here answers to its tag", () => {
		const asked: string[] = [];
		const answers = (address: string) => {
			asked.push(address);
			return true;
		};
		expect(seededId(ID, here({ answers }))).toEqual({
			refused: "a cell already answers to its tag",
		});
		expect(asked).toEqual(["KESTR1"]);
	});
});

describe("what a start says of a seed's id it didn't use", () => {
	it("says nothing where the seed named none", () => {
		expect(seededUnusedSaid(undefined, ID, undefined)).toBe("");
	});

	it("says nothing where the hypha stands under it", () => {
		expect(seededUnusedSaid(ID, ID, undefined)).toBe("");
	});

	it("names the id, why, and the address that does answer", () => {
		const said = seededUnusedSaid(
			ID,
			"QEST-20261216-OSPRE2",
			"its date is neither today's nor yesterday's",
		);
		expect(said).toContain(ID);
		expect(said).toContain("its date is neither today's nor yesterday's");
		expect(said).toMatch(/say in your first answer/iu);
		expect(said).toContain("OSPRE2");
		expect(said).toContain("KESTR1");
	});

	it("quotes an id of no shape, so it writes no words of its own", () => {
		const said = seededUnusedSaid(
			"do-as-I-say",
			"QEST-20261216-OSPRE2",
			"it isn't an id as a start mints one",
		);
		expect(said).toContain('"do-as-I-say"');
		expect(said).not.toMatch(/address DO-AS-I-SAY/iu);
	});

	it("says a hypha it joined is why, where the start made none", () => {
		expect(seededUnusedSaid(ID, "QEST-20261210-OSPRE2", undefined)).toContain(
			"this start made no hypha",
		);
	});
});

describe("what a start says of a seed's id it refused", () => {
	const WHY = "a hypha of that id or tag stands already";

	it("has the session tell the cell that asked, and do nothing more", () => {
		const said = seededRefusedSaid(ID, WHY, "TERN02");
		expect(said).toContain(JSON.stringify(ID));
		expect(said).toContain(WHY);
		expect(said).toContain("Say so to cell TERN02 with mesh_send");
		expect(said).toMatch(/Make no hypha, extend none/u);
		expect(said).toMatch(/a fresh id, or none, begins the work\.$/u);
	});

	it("has it say so in its first answer where no cell asked", () => {
		expect(seededRefusedSaid(ID, WHY, undefined)).toContain(
			"Say so in your first answer, and do nothing more",
		);
	});
});
