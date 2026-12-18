/**
 * The day's count of overlaps between cells, read from the hyphae a
 * machine keeps: the hyphae sessions were told they share and whether
 * each said what it holds, who found each overlap a cell settled, and
 * how long a telling stood before its cell said.
 */

import { describe, expect, it } from "vitest";
import { keepOverlap, type OverlapLine } from "../../lib/mesh/overlap.ts";
import {
	formatOverlaps,
	overlapsKept,
	overlapsOn,
} from "../../scripts/overlaps-day.ts";
import { seedQuest, useQuestsRoot } from "../core/quest/support/quests.ts";

const questState = useQuestsRoot();

const DAY = "2026-12-17";
const SHARED = "QEST-20261217-AAAAAA";
const OTHER = "QEST-20261217-BBBBBB";

/** A time of the day, by its clock. */
const at = (clock: string, day = DAY) => `${day}T${clock}.000Z`;

/** A harness told `cell` of `others`, about the shared hypha unless said. */
function told(
	clock: string,
	cell: string,
	others: readonly string[],
	about = "quest",
	day = DAY,
): OverlapLine {
	return {
		kind: "told",
		at: at(clock, day),
		quest: SHARED,
		cell,
		session: `session-of-${cell}`,
		about,
		with: others,
	};
}

/** `cell` said what it holds of what it shares with `others`. */
function holds(
	clock: string,
	cell: string,
	others: readonly string[],
	said: Partial<Pick<OverlapLine & { kind: "holds" }, "how" | "found">> & {
		about?: string;
	} = {},
): OverlapLine {
	return {
		kind: "holds",
		at: at(clock),
		quest: SHARED,
		cell,
		session: `session-of-${cell}`,
		about: said.about ?? "quest",
		with: others,
		how: said.how ?? "part",
		holds: "its own lane",
		found: said.found ?? "cells",
	};
}

/** The day's count of one hypha's `lines`. */
const counted = (lines: readonly OverlapLine[], hypha = SHARED) =>
	overlapsOn([{ hypha, lines }], DAY);

describe("the overlaps a machine's hyphae keep", () => {
	it("are every line every machine wrote of each hypha, by the hypha's id", () => {
		const one = seedQuest(questState(), "Work one", { id: SHARED });
		seedQuest(questState(), "Work two", { id: OTHER });
		keepOverlap(one, told("10:00:00", "CELL01", ["CELL02"]), "kestrel");
		keepOverlap(one, told("10:00:05", "CELL02", ["CELL01"]), "osprey");

		const kept = overlapsKept(questState().questsRoot);

		expect(
			kept.map(({ hypha, lines }) => [hypha, lines.map((line) => line.cell)]),
		).toEqual([[SHARED, ["CELL01", "CELL02"]]]);
	});
});

describe("the hyphae sessions were told they share on a day", () => {
	it("are settled where every session told has said, and name the silent ones where not", () => {
		const settled = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			told("10:00:05", "CELL02", ["CELL01"]),
			holds("10:00:30", "CELL01", ["CELL02"], { how: "whole" }),
			holds("10:01:00", "CELL02", ["CELL01"]),
		]);
		const open = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			told("10:00:05", "CELL02", ["CELL01"]),
			holds("10:00:30", "CELL01", ["CELL02"]),
		]);

		expect([settled.shared, open.shared]).toEqual([
			[
				{
					hypha: SHARED,
					told: ["CELL01", "CELL02"],
					unsaid: [],
					settled: true,
				},
			],
			[
				{
					hypha: SHARED,
					told: ["CELL01", "CELL02"],
					unsaid: ["CELL02"],
					settled: false,
				},
			],
		]);
	});

	it("are not settled where two sessions each say the whole, nor where all say none", () => {
		const twoWhole = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			told("10:00:05", "CELL02", ["CELL01"]),
			holds("10:00:30", "CELL01", ["CELL02"], { how: "whole" }),
			holds("10:01:00", "CELL02", ["CELL01"], { how: "whole" }),
		]);
		const allNone = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			told("10:00:05", "CELL02", ["CELL01"]),
			holds("10:00:30", "CELL01", ["CELL02"], { how: "none" }),
			holds("10:01:00", "CELL02", ["CELL01"], { how: "none" }),
		]);

		expect(
			[twoWhole, allNone].map(({ shared }) =>
				shared.map((one) => [one.unsaid, one.settled]),
			),
		).toEqual([[[[], false]], [[[], false]]]);
	});

	it("leave out a hypha told of on another day, and a saying after the day's end", () => {
		const before = counted([
			told("10:00:00", "CELL01", ["CELL02"], "quest", "2026-12-16"),
		]);
		const late = overlapsOn(
			[
				{
					hypha: SHARED,
					lines: [
						told("10:00:00", "CELL01", ["CELL02"]),
						{
							...holds("00:00:10", "CELL01", ["CELL02"]),
							at: at("00:00:10", "2026-12-18"),
						},
					],
				},
			],
			DAY,
		);

		expect([before.shared, late.shared.map((one) => one.unsaid)]).toEqual([
			[],
			[["CELL01"]],
		]);
	});
});

describe("what cells said they hold on a day", () => {
	it("is the harness's finding where a telling came before, whatever the cell said, with the seconds between", () => {
		const { sayings } = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			holds("10:00:17", "CELL01", ["CELL02"], { found: "hub" }),
		]);

		expect(sayings).toEqual([
			{
				hypha: SHARED,
				cell: "CELL01",
				onHypha: true,
				how: "part",
				found: "harness",
				said: "hub",
				seconds: 17,
				again: false,
			},
		]);
	});

	it("is the harness's finding where the other cell was the one told, whatever the telling was about", () => {
		const { sayings } = counted([
			told("10:00:00", "CELL02", ["CELL01"]),
			holds("10:02:00", "CELL01", ["CELL02"], { about: "the same file" }),
		]);

		expect(sayings.map((one) => [one.onHypha, one.found, one.seconds])).toEqual(
			[[false, "harness", 120]],
		);
	});

	it("keeps the finder its cell said and no time where no telling of the two came before", () => {
		const { sayings } = counted([
			told("10:00:00", "CELL01", ["CELL09"]),
			told("10:00:30", "CELL01", ["CELL02"]),
			holds("10:00:17", "CELL01", ["CELL02"], { found: "hub" }),
			holds("10:05:00", "CELL03", ["CELL04"], {
				about: "one outcome",
				found: "merge",
			}),
		]);

		expect(sayings.map((one) => [one.cell, one.found, one.seconds])).toEqual([
			["CELL01", "hub", undefined],
			["CELL03", "merge", undefined],
		]);
	});

	it("is said again, and timed once, where its cell had said of the same thing before", () => {
		const { sayings } = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			holds("10:00:17", "CELL01", ["CELL02"]),
			holds("10:30:00", "CELL01", ["CELL02"]),
		]);

		expect(sayings.map((one) => [one.again, one.seconds])).toEqual([
			[false, 17],
			[true, undefined],
		]);
	});
});

describe("the tellings of a day", () => {
	it("are counted by what each is about, one that named no cell apart", () => {
		const { tellings } = counted([
			told("10:00:00", "CELL01", ["CELL02"]),
			told("10:01:00", "CELL01", ["CELL03"], "heads"),
			told("10:02:00", "CELL01", ["CELL03", "CELL04"], "heads"),
			told("10:03:00", "CELL01", ["CELL05"], "crowded"),
			told("10:04:00", "CELL01", ["CELL06"], "outcome"),
			told("10:05:00", "CELL01", [], "outcome"),
			told("10:06:00", "CELL01", ["CELL07"], "heads", "2026-12-18"),
		]);

		expect(tellings).toEqual({
			hypha: 1,
			heads: 2,
			crowded: 1,
			outcome: 1,
			none: 1,
		});
	});
});

describe("the section a measure says of a day's overlaps", () => {
	it("says the counts, then a raw line a hypha and a saying, then where it runs short", () => {
		const section = formatOverlaps(
			overlapsOn(
				[
					{
						hypha: SHARED,
						lines: [
							told("10:00:00", "CELL01", ["CELL02"]),
							told("10:00:05", "CELL02", ["CELL01"]),
							holds("10:00:17", "CELL01", ["CELL02"], { found: "hub" }),
							told("11:00:00", "CELL01", ["CELL09"], "heads"),
						],
					},
					{
						hypha: OTHER,
						lines: [
							holds("12:00:00", "CELL03", ["CELL04"], {
								about: "one outcome",
								found: "merge",
							}),
						],
					},
				],
				DAY,
			),
		);

		expect(section.split("\n")).toEqual([
			"## Overlaps Between Cells",
			"",
			"On 2026-12-17 UTC, by the hyphae this machine keeps: a harness told the sessions of 1 hypha that they share it, 0 settled by the day's end (every session told has said what it holds, at most one the whole and not all none) and 1 not, with 1 session told and silent. Tellings that named a cell: 2 of a shared hypha, 1 of pushed heads git can't join, 0 of a file many cells change, 0 of a new hypha's nearest work; 0 more looked for nearest work and named none.",
			"",
			"Cells said what they hold 2 times, 0 of them saying again. Found by a harness: 1; by the cells: 0; by a hub: 0; by the person: 0; at a merge: 1. A saying a telling came before is counted the harness's finding whatever its cell said: 1 said otherwise. From a telling to its cell's first saying: 17 s in the middle and 17 s at the longest, over 1.",
			"",
			`hypha ${SHARED} told CELL01, CELL02 silent CELL02 settled no`,
			"",
			`said CELL01 of hypha ${SHARED} its own hypha, part, found harness (said hub), 17 s after its telling`,
			`said CELL03 of hypha ${OTHER} work across hyphae, part, found merge, no telling before it`,
			"",
			"Known wrong: it counts only what the record holds. A session on a harness from before 17 December 2026 was told nothing and is counted nowhere; a session that ended untold, one past a down link and one parked leave a shared hypha uncounted; a hypha whose overlaps file was moved to its scratch folder is read as empty; a clash told by a change's number alone keeps no line; an overlap found at a merge, by a hub or by the person is counted only where a cell said so with mesh_settle; whether a session told was still live at the day's end is not read; and this machine reads only the hyphae its node has been sent.",
			"",
		]);
	});

	it("says a day with nothing kept in one sentence, and still where it runs short", () => {
		const section = formatOverlaps(overlapsOn([], DAY)).split("\n");

		expect(section.slice(0, 4)).toEqual([
			"## Overlaps Between Cells",
			"",
			"On 2026-12-17 UTC, by the hyphae this machine keeps: no harness told a session of an overlap and no cell said what it holds of one.",
			"",
		]);
		expect(section[4]).toMatch(/^Known wrong: /);
	});
});
