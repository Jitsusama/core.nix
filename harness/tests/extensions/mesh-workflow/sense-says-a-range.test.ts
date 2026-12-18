/**
 * mesh_sense says how a count or a time is held to a range, and how a
 * cell is told the one line of a crossing.
 *
 * A source may say a count that moves at every reading: how full a
 * disk is, a sum spent, a queue's length. A cell that wants word once
 * it passes a mark could name only the values a field may hold, one by
 * one, and `on` told it every move. The node takes a range and the
 * term `into`; a cell writes only what the tool's words show it, so
 * they show both.
 */
import { describe, expect, it } from "vitest";
import { SENSE_SAYS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { senseRefusal } from "../../../lib/mesh/sense.ts";

describe("what mesh_sense says of holding a field to a range", () => {
	const says = SENSE_SAYS.description;

	it("shows each of a range's three shapes, and says its ends are included", () => {
		for (const shape of ["`FIELD=70..`", "`FIELD=..70`", "`FIELD=50..70`"]) {
			expect(says).toContain(shape);
		}
		expect(says).toMatch(/held to a range, ends included/u);
	});

	it("says a range is a count's or a time's", () => {
		expect(says).toMatch(/A count or a time may be held to a range/u);
	});

	it("shows a want that is told once as a count comes into its range", () => {
		const shown = /`(into=used used=70\.\.)`/u.exec(says)?.[1] ?? "";

		expect(shown, "the terms are shown").not.toBe("");
		expect(senseRefusal(`disks/tern/root ${shown}`)).toBeUndefined();
		expect(says).toMatch(
			/told once as FIELD comes into what its term names rather than at each move/u,
		);
	});
});
