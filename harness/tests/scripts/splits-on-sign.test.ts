/**
 * The day's count of cells a cell started, read from the hyphae a
 * machine keeps: every start once, and apart, the ones that came
 * after their maker was told its work had outgrown one cell.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	formatSplits,
	lastWholeDay,
	recordedSplits,
	splitHyphae,
	splitsOn,
	splitsTogether,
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

/** Where the count says it runs short, as every count ends. */
const KNOWN_WRONG =
	"Known wrong: it counts short. A maker told again before the hypha was made, one that ended or moved by then, and a started session that made no hypha of its own leave no telling; a hypha made from a seed, or by a session on a build from before 16 December 2026, says neither time; a lead's word is told from no record, so a start a lead asked for counts; and the record of tellings is this machine's alone, so a start a session on another machine made is counted only by the hypha it left.";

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

describe("the starts a machine's own record of tellings keeps", () => {
	/** A day's file of the record holding `lines`, and the folder it is in. */
	function record(day: string, lines: readonly unknown[]): string {
		const dir = mkdtempSync(join(tmpdir(), "outgrown-"));
		const text = lines.map((line) =>
			typeof line === "string" ? line : JSON.stringify(line),
		);
		writeFileSync(join(dir, `${day}.jsonl`), `${text.join("\n")}\n`);
		return dir;
	}

	const split = (more: Record<string, unknown>) => ({
		kind: "split",
		session: "01a27d0e-0000-7000-8000-000000000001",
		cell: "CELL42",
		at: "2026-12-16T07:04:42.118Z",
		told_at: "2026-12-16T06:48:45.000Z",
		...more,
	});

	it("are the day's lines of a start, with the telling each came after and where it is held", () => {
		const dir = record("2026-12-16", [
			{ kind: "outgrown", cell: "CELL42", at: "2026-12-16T06:48:45.000Z" },
			split({ machine: "kestrel", held: "8eecf0d4" }),
			split({ cell: "CELL77", at: "2026-12-16T05:00:00.000Z", told_at: null }),
			split({ at: "2026-12-16T09:00:00.000Z", by: "spawn" }),
		]);

		expect(recordedSplits(dir, "2026-12-16")).toEqual([
			{ from: "CELL77", at: "2026-12-16T05:00:00.000Z" },
			{
				from: "CELL42",
				at: "2026-12-16T07:04:42.118Z",
				told: "2026-12-16T06:48:45.000Z",
				held: "8eecf0d4",
				machine: "kestrel",
			},
			{
				from: "CELL42",
				at: "2026-12-16T09:00:00.000Z",
				told: "2026-12-16T06:48:45.000Z",
			},
		]);
	});

	it("take each line only in the shape the harness writes it", () => {
		const dir = record("2026-12-16", [
			"{torn",
			"",
			split({ cell: "not an address" }),
			split({ at: "soon" }),
			split({ at: "2026-12-17T00:00:00.000Z" }),
			split({ told_at: "2026-12-16T08:00:00.000Z" }),
			split({
				at: "2026-12-16T10:00:00.000Z",
				told_at: "before",
				held: "a hold; rm -rf",
				machine: "../elsewhere",
			}),
		]);

		expect(recordedSplits(dir, "2026-12-16")).toEqual([
			{ from: "CELL42", at: "2026-12-16T07:04:42.118Z" },
			{ from: "CELL42", at: "2026-12-16T10:00:00.000Z" },
		]);
	});

	it("are none where the record keeps no file for the day, or the day is no day", () => {
		const dir = record("2026-12-16", [split({})]);

		expect(recordedSplits(dir, "2026-12-15")).toEqual([]);
		expect(recordedSplits(dir, "../2026-12-16")).toEqual([]);
		expect(recordedSplits(join(dir, "missing"), "2026-12-16")).toEqual([]);
	});
});

describe("the day's count from the hyphae and the record together", () => {
	const hypha = (id: string, from: string, told?: string) => ({
		hypha: `QEST-20261216-${id}`,
		from,
		day: "2026-12-16",
		at: "2026-12-16T07:05:00.000Z",
		...(told === undefined ? {} : { told }),
		machines: [],
	});
	const kept = (from: string, told?: string) => ({
		from,
		at: "2026-12-16T07:04:42.118Z",
		...(told === undefined ? {} : { told }),
	});
	const TOLD = "2026-12-16T06:48:45.000Z";

	it("takes each maker's starts as the greater of the two, so a start both say is counted once", () => {
		const together = splitsTogether(
			[
				hypha("AAAAAA", "CELL42", TOLD),
				hypha("BBBBBB", "CELL77"),
				hypha("CCCCCC", "CELL77"),
			],
			[kept("CELL42", TOLD), kept("CELL42", TOLD), kept("CELL42")],
		);

		expect(together).toEqual({ started: 5, told: 2 });
	});

	it("is the hyphae's own count where the record keeps nothing, and the record's where no hypha says a start", () => {
		expect(splitsTogether([hypha("AAAAAA", "CELL42", TOLD)], [])).toEqual({
			started: 1,
			told: 1,
		});
		expect(splitsTogether([], [kept("CELL42"), kept("CELL77", TOLD)])).toEqual({
			started: 2,
			told: 1,
		});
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
				"This machine's own record of tellings keeps no cell a session here started that day.",
				"",
				KNOWN_WRONG,
				"",
			].join("\n"),
		);
	});

	it("says the machine's own record beside the hyphae, a raw line for each start it keeps, and the two together", () => {
		const said = formatSplits(
			"2026-12-16",
			[
				{
					hypha: "QEST-20261216-AAAAAA",
					from: "CELL77",
					day: "2026-12-16",
					machines: ["tern"],
				},
			],
			[
				{
					from: "CELL42",
					at: "2026-12-16T07:04:42.118Z",
					told: "2026-12-16T06:48:45.000Z",
					held: "8eecf0d4",
					machine: "kestrel",
				},
				{ from: "CELL42", at: "2026-12-16T09:00:00.000Z" },
			],
		);

		expect(said).toBe(
			[
				"## Cells Started by Cells",
				"",
				"On 2026-12-16 UTC, by the hyphae this machine keeps: 1 cells were started by a cell, 0 of them after their makers were told their work had outgrown one cell, with no word of the person's behind the start. 1 of the 1 says no time or telling and is counted by the day its hypha was made.",
				"",
				"hypha QEST-20261216-AAAAAA split-from CELL77 split-told none said split-at none said on tern",
				"",
				"By this machine's own record of tellings, cells that sessions here started that day: 2, of which after a telling: 1. The record doesn't say whether a word of the person's stood beside a start. With each maker's starts taken as the greater of what the hyphae and the record say, so that none is counted twice, cells started by a cell: 3, of which after a telling: 1.",
				"",
				"record split-from CELL42 told 2026-12-16T06:48:45.000Z at 2026-12-16T07:04:42.118Z held 8eecf0d4 on kestrel",
				"record split-from CELL42 told none at 2026-12-16T09:00:00.000Z held none said on no machine it names",
				"",
				KNOWN_WRONG,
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
