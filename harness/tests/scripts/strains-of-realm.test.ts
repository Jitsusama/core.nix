/**
 * The strains sensed on a day: counted on a machine from its own
 * record, written where a run from another machine reads them, and
 * read from every machine's file of the day.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	dayIn,
	formatStrains,
	type StrainsOfDay,
	sharedStrains,
	strainsCounted,
	strainsOfDay,
	strainsOfRealm,
	strainsRealmSection,
} from "../../scripts/strains-of-realm.ts";

const DAY = "2026-12-17";

/** A line of the record at `time` of the day. */
const line = (time: string, strain: string, moved: string, more = {}) => ({
	at: `${DAY}T${time}Z`,
	strain,
	moved,
	...more,
});

/** A day as a machine's sessions kept it: four kinds, one this code knows none of. */
const KEPT = [
	line("00:00:19", "strain/overloaded/KESTRL", "stands", {
		since: "2026-12-16T12:09:49Z",
	}),
	line("13:51:49", "strain/overloaded/KESTRL", "putting", { need: "a" }),
	line("13:51:50", "strain/overloaded/KESTRL", "needed", {
		need: "a",
		took: "OSPREY",
	}),
	line("04:00:00", "strain/overloaded/TERN01", "stands"),
	line("04:00:02", "strain/overloaded/TERN01", "unneeded", { why: "none" }),
	line("04:12:00", "strain/overloaded/TERN01", "needed", {
		need: "b",
		started: "221afaaf@skiff",
	}),
	line("09:00:00", "strain/overloaded/TERN01", "eased", { why: "fell" }),
	line("01:06:06", "strain/still/SKIFF1", "stands", { rested: 3849 }),
	line("01:06:06", "strain/still/SKIFF1", "needed", { took: "SKIFF1" }),
	line("00:30:50", "strain/refused/pain-393f04e717", "stands"),
	line("00:31:31", "strain/refused/pain-393f04e717", "needed", {
		took: "HARBOR",
	}),
	line("02:00:00", "strain/overloaded/HARBOR", "stands"),
	line("02:00:00", "strain/overloaded/HARBOR", "unneeded", {
		why: "a stop of the person's stands",
		held: true,
	}),
	line("03:00:00", "strain/a-kind-of-its-own/x", "stands"),
	"a line cut short",
	{ at: `${DAY}T05:00:00Z`, moved: "stands" },
];

const counted = strainsCounted(KEPT);

describe("a day of a machine's record of strains", () => {
	// One that stands since an earlier day was sensed then: its need at
	// 13:51Z is a need, and is not said to have waited since midnight.
	it("counts each kind's strains by what came of them", () => {
		expect(counted.overloaded).toEqual({
			sensed: 2,
			stood: 1,
			needed: 2,
			within: 0,
			slowest: 720,
			unneeded: 1,
			held: 1,
			started: 1,
			eased: 1,
		});
		expect(counted.still).toMatchObject({ sensed: 1, needed: 1, within: 1 });
		expect(counted.refused).toMatchObject({
			sensed: 1,
			needed: 1,
			slowest: 41,
		});
	});

	it("counts a kind this code knows none of as another, and no line that says no strain", () => {
		expect(counted.another).toMatchObject({ sensed: 1, needed: 0 });
		expect(Object.keys(counted).sort()).toEqual([
			"another",
			"overloaded",
			"refused",
			"still",
		]);
	});

	it("says the day as a section, the most sensed kind first", () => {
		const section = formatStrains(DAY, counted);

		expect(section).toContain("## Strains Sensed Here, 2026-12-17\n");
		expect(section).toContain(
			"5 were sensed, 4 became a need a cell took or a turn of the cell's own, 2 of them within five minutes of being sensed, and a cell was started for 1.",
		);
		expect(section).toContain(
			[
				"| overloaded | 2 | 1 | 2 | 0 | 720 | 1 | 1 | 1 | 1 |",
				"| another | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |",
			].join("\n"),
		);
	});

	it("says a day of none in a sentence", () => {
		expect(formatStrains(DAY, {})).toContain(
			"This machine's record of strains holds none for the day.",
		);
	});
});

describe("a machine's day, where a run from another machine reads it", () => {
	const shared = sharedStrains(DAY, counted);

	it("is the day's own row and a row a kind, of numbers alone", () => {
		expect(shared.name).toBe("strains-sensed");
		expect(shared.rows.map((row) => row.kind)).toEqual([
			"day",
			"overloaded",
			"still",
			"refused",
			"another",
		]);
		expect(shared.rows[0]).toMatchObject({
			day: DAY,
			sensed: 5,
			needed: 4,
			within: 2,
			slowest: 720,
			started: 1,
		});
	});

	it("holds only what the section's list lets a count say", () => {
		expect(
			notHeld(shared.rows, wordsOf("strains-sensed") ?? [], undefined),
			"why the rows may not be written",
		).toBeUndefined();
	});

	it("says no cell's address, need or reason", () => {
		const said = JSON.stringify(shared);

		for (const word of ["KESTRL", "pain-393f04e717", "221afaaf", "stop"]) {
			expect(said, word).not.toContain(word);
		}
	});
});

describe("the section of a machine's own day", () => {
	let mesh: string;

	beforeEach(() => {
		mesh = mkdtempSync(join(tmpdir(), "strains-"));
		mkdirSync(join(mesh, "strain"));
		writeFileSync(
			join(mesh, "strain", `${DAY}.jsonl`),
			`${KEPT.map((one) => JSON.stringify(one)).join("\n")}\n{"at":"cut sh`,
		);
	});

	afterEach(() => rmSync(mesh, { recursive: true, force: true }));

	it("is read from the day's file of the record, a line cut short left out", () => {
		const { section, counted: offered } = strainsOfDay(
			DAY,
			mesh,
			() => undefined,
		);

		expect(section).toContain("5 were sensed");
		expect(offered).toEqual(sharedStrains(DAY, counted));
	});

	it("is a day of none where the record keeps no file of the day", () => {
		const { section, counted: offered } = strainsOfDay(
			"2026-12-10",
			mesh,
			() => undefined,
		);

		expect(section).toContain("holds none for the day");
		expect(offered).toMatchObject({ rows: [{ kind: "day", sensed: 0 }] });
	});

	it("stays on a machine whose mesh is not the work realm's", () => {
		const { section, counted: offered } = strainsOfDay(
			DAY,
			mesh,
			() => "this machine's mesh is not the work realm's",
		);

		expect(section).toContain("Not counted: this machine's mesh is not");
		expect(offered).toEqual({
			name: "strains-sensed",
			leftOut: "this machine's mesh is not the work realm's",
		});
	});

	it("says a record that can't be read in the section's place, and offers no row", () => {
		const { section, counted: offered } = strainsOfDay(
			DAY,
			join(mesh, "strain", `${DAY}.jsonl`),
			() => undefined,
		);

		expect(section).toContain("Not counted this time: ");
		expect(offered).toEqual({
			name: "strains-sensed",
			leftOut: "it wasn't counted this time",
		});
	});
});

/** A machine's file of the day, as its count writes it. */
function file(
	of: StrainsOfDay = counted,
	over: Record<string, unknown> = {},
): string {
	return JSON.stringify({
		schema: "pi.counts/1",
		section: "strains-sensed",
		day: DAY,
		rows: sharedStrains(DAY, of).rows,
		...over,
	});
}

describe("a machine's answer", () => {
	it("gives each kind of the day", () => {
		expect(dayIn(file(), DAY)).toEqual(counted);
	});

	it("is unread where it is another count's file", () => {
		expect(dayIn(file(counted, { section: "waits-on-one" }), DAY)).toBe(
			"its answer is no count of this day",
		);
	});

	it("is unread, with no word of it said, where a row holds a sentence", () => {
		const why = dayIn(
			file(counted, {
				rows: [{ kind: "day", day: DAY, sensed: "KESTRL is put too much" }],
			}),
			DAY,
		);

		expect(why).toContain('the column "sensed" of row 1');
		expect(why).not.toContain("KESTRL");
	});
});

describe("the realm's day", () => {
	const still: StrainsOfDay =
		counted.still === undefined ? {} : { still: counted.still };
	const ask = async (machine: string) =>
		({
			kestrel: file(),
			osprey: file(still),
			gull: file({}),
			skiff: "not a file",
		})[machine];
	const machines = ["kestrel", "tern", "osprey", "gull", "skiff"];

	it("says each kind over the realm, the machines with anything and who gave none", async () => {
		const report = await strainsOfRealm(DAY, machines, ask);

		expect(report).toContain("# Strains Sensed Across the Realm, 2026-12-17\n");
		expect(report).toContain(
			"3 of the 5 machines asked gave their day. Each counts what its own sessions' harnesses sensed of themselves: 6 strains were sensed, 5 became a need a cell took or a turn of the cell's own, 3 of them within five minutes of being sensed, and a cell was started for 1.",
		);
		expect(report).toContain(
			[
				"| overloaded | 2 | 1 | 2 | 0 | 720 | 1 | 1 | 1 | 1 |",
				"| still | 2 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | 0 |",
			].join("\n"),
		);
		expect(report).toContain(
			"| **All 3** | 6 | 1 | 5 | 3 | 720 | 1 | 1 | 1 | 1 |",
		);
		expect(report).toContain(
			[
				"| kestrel | 5 | 1 | 4 | 2 | 720 | 1 | 1 | 1 | 1 |",
				"| osprey | 1 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |",
			].join("\n"),
		);
		expect(report, "a day of none is no row").not.toContain("| gull |");
		expect(report).toContain("1 of them gave a day with no strain sensed.\n");
		expect(report).toContain(
			"- 1: it gave no file of the day, or no answer (tern)\n",
		);
		expect(report).toContain("- 1: its answer is no file of a count (skiff)\n");
	});

	it("is the report under a heading one step down, as a section of the daily measure", async () => {
		const section = await strainsRealmSection(DAY, () => ["kestrel"], ask);

		expect(section).toContain(
			"## Strains Sensed Across the Realm, 2026-12-17\n",
		);
		expect(section).toContain("1 of the 1 machines asked gave their day.");
	});

	it("says a node that lists no machines in the section's place", async () => {
		const section = await strainsRealmSection(DAY, () => undefined, ask);

		expect(section).toContain("This machine's node lists no machines to ask.");
	});
});
