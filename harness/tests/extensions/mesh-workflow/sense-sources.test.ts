/**
 * mesh_sense's `sources`: a cell asks its machine's node what may be
 * sensed there, by its own address, and is told so plainly where the
 * node is of a build from before it said.
 *
 * The person, 18 December 2026: "i want to make sure that they are all
 * filterable, discoverable, and easily connected to any cell that
 * needs it." The tool's words named each source by hand, so a source a
 * machine's table came to say was one no cell could find.
 */
import { describe, expect, it } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import {
	type AsksSenseable,
	type SenseAsked,
	senseAsked,
} from "../../../extensions/mesh-workflow/tools/sense-sources.ts";
import type { SenseableAnswer } from "../../../lib/mesh/senseable.ts";
import { cell, UNIT, useCells } from "./support/sense.ts";

useCells();

const SAID: SenseableAnswer = {
	fence: "fence",
	sources: {
		disks: {
			units: ["disks/kestrel|osprey/NAME"],
			fields: { used: "count" },
			about: "A disk of a machine, by its mount's name.",
			means: { used: "the percent of it in use, 0 to 100" },
			open: ["disks/kestrel"],
		},
	},
};

/** A cell whose node answers `told` when asked what may be sensed. */
function asking(told: SenseableAnswer) {
	const at = cell();
	const asked: string[] = [];
	const ask: AsksSenseable = async (of) => {
		asked.push(of);
		return told;
	};
	const call = async (params: SenseAsked) => {
		const answered = await senseAsked(
			{ peer: at.peer } as unknown as Local,
			params,
			at.sensing,
			ask,
		);
		return answered.content[0]?.text ?? "";
	};
	return { ...at, call, asked };
}

describe("mesh_sense's sources", () => {
	it("asks the node by the cell's own address and says what it answers", async () => {
		const { call, asked, peer } = asking(SAID);

		const brief = await call({ action: "sources" });
		const full = await call({ action: "sources", said: "disks" });

		expect(asked).toEqual([peer.signature, peer.signature]);
		expect(brief).toContain("open to this cell: disks/kestrel");
		expect(brief).toContain("Name a source, or words to find one by");
		expect(full).toContain("used (count): the percent of it in use, 0 to 100");
	});

	it("says a node from before it answered leaves the tool's own words to go by", async () => {
		const { call } = asking({
			unanswered: "this machine's mycelium doesn't say what may be sensed yet",
			older: true,
		});

		const said = await call({ action: "sources" });

		expect(said).toContain("What may be sensed here isn't said: ");
		expect(said).toContain(
			"this tool's own words name are all there is to go by",
		);
	});

	it("says an ask that failed as unread, never as nothing to sense", async () => {
		const { call } = asking({ unanswered: "mycelium didn't answer in time" });

		expect(await call({ action: "sources" })).toBe(
			"What may be sensed here wasn't read: mycelium didn't answer in time. Ask again, or go by this tool's own words.",
		);
	});

	it("still does a sense's own acts, asking the node nothing", async () => {
		const { call, asked } = asking(SAID);

		const said = await call({ action: "want", said: UNIT });

		expect(said).toContain("Wanted as ");
		expect(asked).toEqual([]);
	});
});
