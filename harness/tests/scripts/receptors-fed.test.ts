import { describe, expect, it } from "vitest";
import {
	formatReceptors,
	receptorsOf,
	receptorsSection,
} from "../../scripts/receptors-fed.ts";

const NOW = Date.parse("2026-12-16T12:07:00Z");

/** A receptor's line in a node's list of cells. */
function receptor(source: string, more: Record<string, unknown> = {}): string {
	return JSON.stringify({
		kind: "cell",
		name: `${source}@skiff`,
		type: "receptor",
		title: "A receptor",
		machine: "skiff",
		state: "reading",
		networks: [`receptor.${source}`],
		...more,
	});
}

/** A session's line, which is no receptor's. */
const SESSION = JSON.stringify({
	kind: "cell",
	name: "HARBOR",
	type: "session",
	title: "A session whose title names calendar@skiff",
	machine: "skiff",
});

describe("receptorsOf", () => {
	it("keeps each receptor's counts and no other cell", () => {
		const cells = [
			SESSION,
			receptor("slack", {
				counts: { hour: 2, today: 40, addressed: 3 },
				wanted: 5,
				sensed_by: 2,
				fed: { hour: 1, today: 9 },
			}),
			receptor("calendar", {
				counts: { hour: 0, today: 12, addressed: 12 },
				wanted: 1,
				sensed_by: 1,
				fed: { hour: 0, today: 4 },
			}),
			"",
			"not a cell's line",
		].join("\n");

		const rows = receptorsOf(cells, "harbour", (source) =>
			source === "calendar" ? 1440 : undefined,
		);

		expect(rows).toEqual([
			{
				realm: "harbour",
				source: "calendar",
				state: "reading",
				brought: 12,
				wanted: 1,
				sensedBy: 1,
				fedHour: 0,
				fedDay: 4,
				rounds: 1440,
			},
			{
				realm: "harbour",
				source: "slack",
				state: "reading",
				brought: 40,
				wanted: 5,
				sensedBy: 2,
				fedHour: 1,
				fedDay: 9,
				rounds: undefined,
			},
		]);
	});

	it("says no count where the node said none, and unheard with no state", () => {
		const [row] = receptorsOf(
			receptor("mail", { state: undefined, wanted: "many", fed: [] }),
			"harbour",
		);

		expect(row).toMatchObject({
			source: "mail",
			state: "unheard",
			brought: undefined,
			wanted: undefined,
			sensedBy: undefined,
			fedHour: undefined,
			fedDay: undefined,
		});
	});

	it("leaves out a receptor whose name is no source's", () => {
		const cells = [
			receptor("calls"),
			JSON.stringify({ type: "receptor", name: "| planted |@skiff" }),
			JSON.stringify({ type: "receptor", name: 7 }),
		].join("\n");

		expect(receptorsOf(cells, "harbour").map((row) => row.source)).toEqual([
			"calls",
		]);
	});
});

describe("formatReceptors", () => {
	it("says how many are sensed and fed, a row a receptor, and what is known wrong", () => {
		const section = receptorsSection(
			NOW,
			["harbour"],
			() =>
				[
					receptor("calendar", {
						counts: { hour: 0, today: 12, addressed: 12 },
						wanted: 1,
						sensed_by: 2,
						fed: { hour: 1, today: 6 },
					}),
					receptor("mail", { wanted: 0, sensed_by: 0 }),
				].join("\n"),
			(source, since) =>
				source === "calendar" && since === NOW - 86_400_000 ? 1438 : undefined,
		);

		expect(section).toContain(
			"## What the Receptors Fed, as of 2026-12-16T12:07Z",
		);
		expect(section).toContain(
			"1 of 2 receptors are sensed by a cell, and their nodes fed cells 6 times in the last day.",
		);
		expect(section).toContain(
			"| harbour | calendar | reading | 12 | 1 | 2 | 1 | 6 | 1438 |",
		);
		expect(section).toContain(
			"| harbour | mail | reading | – | 0 | 0 | – | – | – |",
		);
		expect(section).toContain("Known wrong: cells sensing is of the minute");
	});

	it("says a node that couldn't be asked, beside those that could", () => {
		const section = receptorsSection(
			NOW,
			["harbour", "reef"],
			(realm) => {
				if (realm === "reef") throw new Error("nothing answers\nat its socket");
				return receptor("calls", { sensed_by: 0 });
			},
			() => undefined,
		);

		expect(section).toContain("| harbour | calls | reading |");
		expect(section).toContain(
			"The node of reef couldn't be asked: nothing answers",
		);
		expect(section).not.toContain("at its socket");
	});

	it("says so where no node serves a realm or none says a receptor", () => {
		expect(formatReceptors([], NOW)).toContain(
			"No mycelium node serves a realm on this machine.",
		);
		expect(receptorsSection(NOW, ["harbour"], () => SESSION)).toContain(
			"No node here says a receptor.",
		);
	});
});
