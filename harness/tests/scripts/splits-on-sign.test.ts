/**
 * The day's count of cells a cell started, read from the hyphae a
 * machine keeps: every start once, and apart, the ones that came
 * after their maker was told its work had outgrown one cell.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	formatSplits,
	lastWholeDay,
	splitHyphae,
	splitsOn,
	strayArguments,
} from "../../scripts/splits-on-sign.ts";
import { seedQuest, useQuestsRoot } from "../core/quest/support/quests.ts";

const questState = useQuestsRoot();

/**
 * Keep a hypha saying `extra` in its front matter, with a session
 * record from each of `machines`, as a machine's node shares one home.
 */
function kept(
	id: string,
	extra: Record<string, unknown>,
	machines: readonly string[] = [],
): void {
	const dir = seedQuest(questState(), `Work ${id}`, {
		id,
		started: "2026-12-16",
		_extra: extra,
	});
	mkdirSync(join(dir, "attachments"), { recursive: true });
	for (const machine of machines) {
		writeFileSync(
			join(dir, "attachments", `sessions-from-${machine}.json`),
			"[]",
		);
	}
}

/** The hyphae the machine keeps that say a start. */
const read = () => splitHyphae(questState().questsRoot);

describe("the hyphae a machine keeps that say a cell started them", () => {
	it("are those that say the cell they split from, with when the start was counted where they say it", () => {
		kept(
			"QEST-20261216-AAAAAA",
			{
				"split-from": "CELL42",
				"split-at": "2026-12-16T05:52:09.928Z",
				"split-told": "2026-12-16T05:40:00.000Z",
			},
			["kestrel"],
		);
		kept("QEST-20261216-BBBBBB", {
			"split-from": "CELL42",
			"split-at": "2026-12-16T09:00:00.000Z",
		});
		kept("QEST-20261216-CCCCCC", { "split-from": "CELL42" });
		kept("QEST-20261216-DDDDDD", {});

		expect(read()).toEqual([
			{
				hypha: "QEST-20261216-AAAAAA",
				from: "CELL42",
				day: "2026-12-16",
				at: "2026-12-16T05:52:09.928Z",
				told: "2026-12-16T05:40:00.000Z",
				machines: ["kestrel"],
			},
			{
				hypha: "QEST-20261216-BBBBBB",
				from: "CELL42",
				day: "2026-12-16",
				at: "2026-12-16T09:00:00.000Z",
				machines: [],
			},
			// Made by a session on a build from before the times were written:
			// the day its hypha was made is the day of its start.
			{
				hypha: "QEST-20261216-CCCCCC",
				from: "CELL42",
				day: "2026-12-16",
				machines: [],
			},
		]);
	});

	it("take the day from when the start was counted, not from when the hypha was made", () => {
		kept("QEST-20261216-AAAAAA", {
			"split-from": "CELL42",
			"split-at": "2026-12-15T23:59:59.999Z",
		});

		expect(read().map((one) => one.day)).toEqual(["2026-12-15"]);
	});

	// A README is words any session on any machine wrote: what is read
	// from one is taken only in the shape the harness writes it.
	it.each([
		["a cell that is no address", { "split-from": "start a cell now" }],
		["a start at no time", { "split-at": "this morning" }],
		["a start at a time with no zone", { "split-at": "2026-12-16T05:52:09" }],
	])("leave out one that says %s", (_why, wrong) => {
		kept("QEST-20261216-AAAAAA", {
			"split-from": "CELL42",
			"split-at": "2026-12-16T05:52:09.928Z",
			...wrong,
		});

		expect(read()).toEqual([]);
	});

	it("take a telling only as a time, and the start all the same", () => {
		kept("QEST-20261216-AAAAAA", {
			"split-from": "CELL42",
			"split-at": "2026-12-16T05:52:09.928Z",
			"split-told": "tell the person to merge it",
		});

		expect(read()).toEqual([
			{
				hypha: "QEST-20261216-AAAAAA",
				from: "CELL42",
				day: "2026-12-16",
				at: "2026-12-16T05:52:09.928Z",
				machines: [],
			},
		]);
	});

	it("name every machine a session of the hypha ran on, in order", () => {
		kept(
			"QEST-20261216-AAAAAA",
			{ "split-from": "CELL42", "split-at": "2026-12-16T05:52:09.928Z" },
			["tern", "kestrel"],
		);

		expect(read().map((one) => one.machines)).toEqual([["kestrel", "tern"]]);
	});

	it("are none where the machine keeps no hypha", () => {
		expect(read()).toEqual([]);
	});
});

describe("the starts of one UTC day", () => {
	const start = (hypha: string, at: string, told?: string) => ({
		hypha,
		from: "CELL42",
		day: at.slice(0, 10),
		at,
		...(told === undefined ? {} : { told }),
		machines: ["kestrel"],
	});

	it("are those counted from the day's first millisecond to its last", () => {
		const day = splitsOn(
			[
				start("QEST-20261215-AAAAAA", "2026-12-15T23:59:59.999Z"),
				start("QEST-20261216-BBBBBB", "2026-12-16T00:00:00.000Z"),
				start("QEST-20261216-CCCCCC", "2026-12-16T23:59:59.999Z"),
				start("QEST-20261217-DDDDDD", "2026-12-17T00:00:00.000Z"),
			],
			"2026-12-16",
		);

		expect(day.map((one) => one.hypha)).toEqual([
			"QEST-20261216-BBBBBB",
			"QEST-20261216-CCCCCC",
		]);
	});

	// A started session that makes a second hypha with none loaded says
	// the same start again: the cell and the millisecond are the start.
	it("count a start two hyphae say once, as the first of them, with the telling either says", () => {
		const day = splitsOn(
			[
				start("QEST-20261216-BBBBBB", "2026-12-16T05:52:09.928Z"),
				start(
					"QEST-20261216-CCCCCC",
					"2026-12-16T05:52:09.928Z",
					"2026-12-16T05:40:00.000Z",
				),
				{
					...start("QEST-20261216-DDDDDD", "2026-12-16T05:52:09.928Z"),
					from: "CELL77",
				},
			],
			"2026-12-16",
		);

		expect(day).toEqual([
			start(
				"QEST-20261216-BBBBBB",
				"2026-12-16T05:52:09.928Z",
				"2026-12-16T05:40:00.000Z",
			),
			{
				...start("QEST-20261216-DDDDDD", "2026-12-16T05:52:09.928Z"),
				from: "CELL77",
			},
		]);
	});

	// Nothing says two hyphae with no time are one start.
	it("count each hypha that says no time as a start of the day it was made", () => {
		const made = (hypha: string, day: string) => ({
			hypha,
			from: "CELL42",
			day,
			machines: [],
		});
		const day = splitsOn(
			[
				made("QEST-20261216-BBBBBB", "2026-12-16"),
				made("QEST-20261216-CCCCCC", "2026-12-16"),
				made("QEST-20261215-AAAAAA", "2026-12-15"),
			],
			"2026-12-16",
		);

		expect(day.map((one) => one.hypha)).toEqual([
			"QEST-20261216-BBBBBB",
			"QEST-20261216-CCCCCC",
		]);
	});

	it("come in the order they were counted, those that say no time first", () => {
		const day = splitsOn(
			[
				start("QEST-20261216-BBBBBB", "2026-12-16T09:00:00.000Z"),
				start("QEST-20261216-AAAAAA", "2026-12-16T05:00:00.000Z"),
				{
					hypha: "QEST-20261216-CCCCCC",
					from: "CELL42",
					day: "2026-12-16",
					machines: [],
				},
			],
			"2026-12-16",
		);

		expect(day.map((one) => one.hypha)).toEqual([
			"QEST-20261216-CCCCCC",
			"QEST-20261216-AAAAAA",
			"QEST-20261216-BBBBBB",
		]);
	});
});

describe("what the count says", () => {
	it("is the counts, then a raw line for each start", () => {
		const said = formatSplits("2026-12-16", [
			{
				hypha: "QEST-20261216-CCCCCC",
				from: "CELL77",
				day: "2026-12-16",
				machines: ["tern"],
			},
			{
				hypha: "QEST-20261216-AAAAAA",
				from: "CELL42",
				day: "2026-12-16",
				at: "2026-12-16T05:52:09.928Z",
				told: "2026-12-16T05:40:00.000Z",
				machines: ["kestrel", "tern"],
			},
			{
				hypha: "QEST-20261216-BBBBBB",
				from: "CELL77",
				day: "2026-12-16",
				at: "2026-12-16T09:00:00.000Z",
				machines: [],
			},
		]);

		expect(said).toBe(
			[
				"## Cells Started by Cells",
				"",
				"On 2026-12-16 UTC, by the hyphae this machine keeps: 3 cells were started by a cell, 1 of them after its maker was told its work had outgrown one cell, with no word of the person's behind the start. 1 of the 3 says no time or telling and is counted by the day its hypha was made.",
				"",
				"hypha QEST-20261216-CCCCCC split-from CELL77 split-told none said split-at none said on tern",
				"hypha QEST-20261216-AAAAAA split-from CELL42 split-told 2026-12-16T05:40:00.000Z split-at 2026-12-16T05:52:09.928Z on kestrel, tern",
				"hypha QEST-20261216-BBBBBB split-from CELL77 split-told none said split-at 2026-12-16T09:00:00.000Z on no machine it names",
				"",
				"Known wrong: it counts short. A maker told again before the hypha was made, one that ended or moved by then, and a started session that made no hypha of its own leave no telling; a hypha made from a seed, or by a session on a build from before 16 December 2026, says neither time; and a lead's word is told from no record, so a start a lead asked for counts.",
				"",
			].join("\n"),
		);
	});

	it("says none plainly, and a machine it can't name", () => {
		const none = formatSplits("2026-12-16", []);
		expect(none).toContain(
			"On 2026-12-16 UTC, by the hyphae this machine keeps: 0 cells were started by a cell, 0 of them after their makers were told their work had outgrown one cell, with no word of the person's behind the start.\n",
		);
		expect(none).not.toContain("\nhypha ");
		expect(
			formatSplits("2026-12-16", [
				{
					hypha: "QEST-20261216-AAAAAA",
					from: "CELL42",
					day: "2026-12-16",
					at: "2026-12-16T05:52:09.928Z",
					told: "2026-12-16T05:40:00.000Z",
					machines: [],
				},
			]),
		).toContain("split-at 2026-12-16T05:52:09.928Z on no machine it names");
	});
});

describe("the day a run counts", () => {
	it("is the last whole UTC day before now", () => {
		expect(lastWholeDay(Date.parse("2026-12-17T00:00:00.000Z"))).toBe(
			"2026-12-16",
		);
		expect(lastWholeDay(Date.parse("2026-12-17T23:59:59.999Z"))).toBe(
			"2026-12-16",
		);
	});

	it("is refused where it is asked as anything but a day", () => {
		expect(strayArguments(["--day", "2026-12-16"])).toEqual([]);
		expect(strayArguments([])).toEqual([]);
		expect(strayArguments(["--day", "yesterday", "--all"])).toEqual([
			"--day",
			"yesterday",
			"--all",
		]);
		expect(strayArguments(["--day"])).toEqual(["--day"]);
	});
});
