/**
 * A cell's own overload read as a strain: what counts as put to a
 * cell, where the bars stand, the words its need says and the record
 * kept of each move.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	easedFrom,
	heardBy,
	keepStrain,
	medianHeard,
	OVERLOADED_FROM,
	OVERLOADED_TIMES,
	overloadedKey,
	overloadSaid,
	type StrainLine,
	standsIn,
	standsOverloaded,
	strainFile,
	strainsKept,
} from "../../../lib/mesh/strain.ts";

/** Noon UTC on the day every line here is kept. */
const AT = Date.UTC(2026, 11, 16, 12, 0, 0);

/** A message to these groups. */
const to = (...groups: string[]) => ({ to: groups });

describe("what is counted as put to a cell", () => {
	it("counts for nobody a message that names more cells than one is put to", () => {
		const many = ["@AAAAAA", "@BBBBBB", "@CCCCCC", "@DDDDDD", "@EEEEEE"];

		expect([...heardBy([to(...many)]).keys()]).toHaveLength(many.length);
		expect([...heardBy([to(...many, "@FFFFFF")])]).toEqual([]);
	});

	it("counts each address a message names once, and no group", () => {
		const by = heardBy([
			to("@KESTRL"),
			to("@KESTRL", "@OSPREY", "#quest/kestrl"),
			to("@KESTRL", "@KESTRL"),
			to("#all"),
		]);

		expect([...by]).toEqual([
			["KESTRL", 3],
			["OSPREY", 1],
		]);
	});

	it("takes the upper middle cell as the median, and one where none was sent", () => {
		expect(
			medianHeard(
				new Map([
					["A", 1],
					["B", 9],
					["C", 4],
					["D", 6],
				]),
			),
		).toBe(6);
		expect(medianHeard(new Map())).toBe(1);
	});
});

describe("where a cell stands overloaded", () => {
	it("stands from the floor up, where that is the bar's times the median", () => {
		expect(standsOverloaded(OVERLOADED_FROM, 6), "at the floor").toBe(true);
		expect(standsOverloaded(OVERLOADED_FROM - 1, 6), "one under it").toBe(
			false,
		);
	});

	it("stands for no cell a loud realm's median cell is near", () => {
		const median = OVERLOADED_FROM / OVERLOADED_TIMES + 1;

		expect(
			standsOverloaded(OVERLOADED_FROM, median),
			"at the floor, under the median's times",
		).toBe(false);
		expect(
			standsOverloaded(median * OVERLOADED_TIMES, median),
			"at the median's times",
		).toBe(true);
	});

	it("eases only under half the floor", () => {
		expect(easedFrom(OVERLOADED_FROM / 2), "at half the floor").toBe(false);
		expect(easedFrom(OVERLOADED_FROM / 2 - 1), "one under half").toBe(true);
	});
});

describe("what an overloaded cell's need says", () => {
	const said = overloadSaid({ cell: "KESTRL", heard: 73, median: 6 });

	it("says the counts and whose harness put it, with nobody's word", () => {
		expect(said).toContain(
			"KESTRL was sent 73 messages by address in the last hour, where the median cell was sent 6",
		);
		expect(said).toContain("with no turn of its model and nobody's word");
	});

	it("offers and orders nothing, and asks no answer of its taker", () => {
		expect(said).toContain("It is an offer and orders nothing");
		expect(said).toContain("Send KESTRL nothing that only says you read this");
	});
});

describe("the record a strain's moves are kept in", () => {
	let dir: string;
	const key = overloadedKey("KESTRL");
	const stands: StrainLine = {
		at: "2026-12-16T12:00:00Z",
		strain: key,
		moved: "stands",
		heard: 73,
		median: 6,
	};

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "mesh-strain-"));
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("keeps a line a move in its UTC day's file", async () => {
		await keepStrain(dir, AT, stands);

		expect(strainFile(dir, AT)).toBe(join(dir, "strain", "2026-12-16.jsonl"));
		expect(readFileSync(strainFile(dir, AT), "utf8")).toBe(
			`${JSON.stringify(stands)}\n`,
		);
	});

	it("reads back the day's lines and the day before's, passing over a torn one", async () => {
		await keepStrain(dir, AT - 24 * 3_600_000, { ...stands, heard: 61 });
		await keepStrain(dir, AT, stands);
		writeFileSync(strainFile(dir, AT), '{"at":"2026-12-16T12:0', {
			flag: "a",
		});

		const kept = await strainsKept(dir, AT);

		expect(kept.map((line) => line.heard)).toEqual([61, 73]);
	});

	it("keeps nothing read where no day's file is there", async () => {
		expect(await strainsKept(dir, AT)).toEqual([]);
	});

	it("says a strain stands from its last stands line until it eased", () => {
		const needed: StrainLine = {
			at: "2026-12-16T12:00:05Z",
			strain: key,
			moved: "needed",
			need: "KESTRL/abc.123456",
			took: "OSPREY",
		};
		const eased: StrainLine = {
			at: "2026-12-16T13:10:00Z",
			strain: key,
			moved: "eased",
			heard: 12,
			stood: 4200,
			why: "fell",
		};
		const other = { ...stands, strain: overloadedKey("OSPREY") };

		expect(standsIn([other], key, AT), "another cell's").toEqual({
			neededToday: false,
		});
		expect(standsIn([stands], key, AT)).toEqual({
			since: Date.parse(stands.at),
			tried: 0,
			neededToday: false,
		});
		expect(standsIn([stands, needed], key, AT)).toEqual({
			since: Date.parse(stands.at),
			tried: 0,
			neededToday: true,
		});
		expect(standsIn([stands, needed, eased], key, AT)).toEqual({
			neededToday: true,
		});
	});

	it("counts the tries since it stood that put no need", () => {
		const unneeded: StrainLine = {
			at: "2026-12-16T12:00:05Z",
			strain: key,
			moved: "unneeded",
			why: "no node answered",
		};

		expect(standsIn([unneeded, stands, unneeded, unneeded], key, AT)).toEqual({
			since: Date.parse(stands.at),
			tried: 2,
			neededToday: false,
		});
	});

	it("counts a need put the day before as none of today's", () => {
		const yesterday: StrainLine = {
			at: "2026-12-15T23:50:00Z",
			strain: key,
			moved: "needed",
			need: "KESTRL/abc.123456",
			took: "OSPREY",
		};

		expect(standsIn([yesterday], key, AT)).toEqual({ neededToday: false });
	});
});
