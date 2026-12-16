import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	countHere,
	formatIdleCells,
	idleCells,
} from "../../scripts/idle-cells.ts";
import {
	DAY_MOST_BYTES,
	type DaySums,
	daySums,
	daySumsFrom,
	daysLines,
	isDaySums,
	readDays,
	SAMPLES_MOST,
	sumDays,
} from "../../scripts/idle-cells-day.ts";
import {
	call,
	counted,
	DAY,
	delivered,
	HOUR_MS,
	JOB,
	NOW,
	parkWoke,
	said,
} from "./idle-cells-lines.ts";

/** A park that a question to the cell ended at `clock`. */
function woken(clock: string): string[] {
	return [
		parkWoke(clock, HOUR_MS),
		delivered(clock, [{ intent: "question", to: ["@TERN"] }]),
	];
}

/** A machine's day: a start, two wakes from a park and one by a job, no run calling a tool. */
function kestrelsDay() {
	return idleCells({
		day: DAY,
		now: NOW,
		machine: "kestrel",
		logs: new Map([
			[
				"awake",
				counted([
					call("08:00:00"),
					...woken("10:00:00"),
					call("10:00:20", { cost: 0.25 }),
					...woken("12:00:00"),
					call("12:00:30", { cost: 0.75 }),
					said("16:00:00", JOB),
					call("16:00:01"),
				]),
			],
		]),
		live: [],
	});
}

/** A day's sums as another machine wrote them, with `over` in place. */
function ospreysDay(over: Partial<DaySums> = {}): DaySums {
	return {
		schema: "idle-day.v1",
		day: DAY,
		machine: "osprey",
		at: "2026-11-13T00:12:00.000Z",
		cells: 3,
		restHours: 40,
		heldHours: 10,
		cost: 12.5,
		wakes: 9,
		cold: { wakes: 2, cost: 4 },
		nothing: { wakes: 1, cost: 0.5 },
		waited: { wakes: 0, cost: 0 },
		notMeant: { wakes: 1, cost: 0.25 },
		parked: { wakes: 1, cost: 0.1, actMs: [10_500], first: [0.1] },
		...over,
	};
}

describe("a machine's day of idle cells as sums", () => {
	it("says the day in numbers, with each parked wake's time and first cost", () => {
		const sums = daySums(kestrelsDay());
		expect(sums).toMatchObject({
			schema: "idle-day.v1",
			day: DAY,
			machine: "kestrel",
			cells: 1,
			wakes: 4,
			nothing: { wakes: 4 },
			parked: {
				wakes: 2,
				cost: 1,
				actMs: [20_500, 30_500],
				first: [0.25, 0.75],
			},
		});
		expect(isDaySums(sums), "what it writes is what it reads").toBe(true);
		expect(JSON.stringify(sums).length).toBeLessThan(DAY_MOST_BYTES);
	});

	it("carries no session, address or path of the machine", () => {
		const said = JSON.stringify(daySums(kestrelsDay()));
		expect(said).not.toContain("awake");
		expect(said).not.toContain("TERN");
		expect(said).not.toContain("/");
	});

	it("thins the times it carries evenly where there were more than it holds", () => {
		/** The hour and minute of the `nth` park: twenty an hour from one o'clock. */
		const minute = (nth: number) =>
			`0${Math.floor(nth / 20) + 1}:${String((nth % 20) * 3).padStart(2, "0")}`;
		const count = idleCells({
			day: DAY,
			now: NOW,
			machine: "kestrel",
			logs: new Map([
				[
					"awake",
					counted([
						call("00:30:00"),
						...Array.from({ length: 100 }, (_, nth) => [
							...woken(`${minute(nth)}:00`),
							call(`${minute(nth)}:${10 + (nth % 40)}`),
						]).flat(),
					]),
				],
			]),
			live: [],
		});
		const { actMs } = daySums(count).parked;
		expect(actMs).toHaveLength(SAMPLES_MOST);
		expect([actMs[0], actMs.at(-1)], "the least and the most are kept").toEqual(
			[10_500, 49_500],
		);
	});

	it.each([
		["another schema", { schema: "idle-day.v2" }],
		["a day that is no date", { day: "yesterday" }],
		["a machine's name no node takes", { machine: "a b/../c" }],
		["a time that is none", { at: "soon" }],
		["a count below zero", { wakes: -1 }],
		["a sum that is no number", { cost: "12" }],
		["a tally with a field missing", { cold: { wakes: 2 } }],
		[
			"more times than a day carries",
			{
				parked: {
					wakes: 40,
					cost: 1,
					actMs: Array.from({ length: SAMPLES_MOST + 1 }, () => 1),
					first: [],
				},
			},
		],
		[
			"a time that is words",
			{ parked: { wakes: 1, cost: 1, actMs: ["now"], first: [] } },
		],
	])("reads %s as no day's sums", (what, over) => {
		expect(isDaySums({ ...ospreysDay(), ...over }), what).toBe(false);
	});

	it("reads a file's text, and none that is too long or no JSON", () => {
		const text = JSON.stringify(ospreysDay());
		expect(daySumsFrom(text)).toEqual(ospreysDay());
		expect(daySumsFrom(`${text}${" ".repeat(DAY_MOST_BYTES)}`)).toBeUndefined();
		expect(daySumsFrom("{")).toBeUndefined();
		expect(daySumsFrom("[]")).toBeUndefined();
	});
});

describe("several machines' days as one", () => {
	it("adds the sums, and takes the middle of every time carried", () => {
		const sum = sumDays(DAY, [daySums(kestrelsDay()), ospreysDay()]);
		expect(sum).toMatchObject({
			machines: ["kestrel", "osprey"],
			cells: 4,
			wakes: 13,
			cold: { wakes: 2, cost: 4 },
			nothing: { wakes: 5 },
			parked: { wakes: 3, meant: 3, actMedianMs: 20_500, firstMedian: 0.25 },
		});
	});

	it("counts a machine once, by its newest, and no other day", () => {
		const sum = sumDays(DAY, [
			ospreysDay({ wakes: 1 }),
			ospreysDay({ wakes: 5, at: "2026-11-13T06:00:00.000Z" }),
			ospreysDay({ day: "2026-11-11", machine: "skiff", wakes: 100 }),
		]);
		expect([sum?.machines, sum?.wakes]).toEqual([["osprey"], 5]);
		expect(sumDays("2026-11-10", [ospreysDay()])).toBeUndefined();
	});

	it("says them as one line that names how many machines and which", () => {
		const [line, ...more] = daysLines(
			DAY,
			sumDays(DAY, [daySums(kestrelsDay()), ospreysDay()]),
		);
		expect(more).toEqual([]);
		expect(line).toMatch(
			/^- \*\*Across the machines that said their 2026-11-12:\*\* 2 of them, 4 cells, /,
		);
		expect(line).toContain("13 wakes: 2 cold for $4.00;");
		expect(line).toContain(
			"those 3 took a median of 20.5 seconds to the cell's first act, the first call a median of $0.25",
		);
		expect(line).toContain("The machines: kestrel, osprey.");
		expect(daysLines(DAY, undefined), "none gathered, no line").toEqual([]);
	});
});

describe("the days gathered from other machines", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "humus-"));
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	/** Keep `text` as `machine`'s sums of the day, as the gatherer files them. */
	function gathered(machine: string, text: string, day = DAY): void {
		mkdirSync(join(root, machine), { recursive: true });
		writeFileSync(join(root, machine, `${day}.idle.json`), text);
	}

	it("are read a folder a machine, each as its folder's machine", () => {
		gathered("osprey", JSON.stringify(ospreysDay({ machine: "kestrel" })));
		gathered("skiff", JSON.stringify(ospreysDay({ wakes: 2 })));
		const days = readDays(DAY, root) ?? [];
		expect(days.map((one) => [one.machine, one.wakes]).sort()).toEqual([
			["osprey", 9],
			["skiff", 2],
		]);
	});

	it("leave out a file of another day, of another shape or too long", () => {
		gathered("osprey", JSON.stringify(ospreysDay({ day: "2026-11-11" })));
		gathered("skiff", JSON.stringify({ schema: "idle-day.v1" }));
		gathered("tern", `${JSON.stringify(ospreysDay())}${" ".repeat(4096)}`);
		gathered("kestrel", JSON.stringify(ospreysDay()), "2026-11-11");
		expect(readDays(DAY, root)).toEqual([]);
	});

	it("are none where no such folder stands, and the count then says no line", async () => {
		expect(readDays(DAY, join(root, "none"))).toBeUndefined();
		const count = await countHere(
			"2099-01-01",
			Date.parse("2099-01-02T00:00:00.000Z"),
			() => [],
			() => undefined,
		);
		expect(count.days).toBeUndefined();
		expect(formatIdleCells(count)).not.toContain("Across the machines");
	});

	it("are summed with this machine's own day by the count, its own counted here", async () => {
		const day = "2099-01-01";
		const count = await countHere(
			day,
			Date.parse("2099-01-02T00:00:00.000Z"),
			() => [],
			() => [
				ospreysDay({ day }),
				ospreysDay({ day, machine: hostname(), wakes: 500 }),
			],
		);
		expect(count.days?.machines).toEqual([hostname(), "osprey"].sort());
		expect(count.days?.wakes, "its own gathered day is not added").toBe(9);
		expect(formatIdleCells(count)).toContain(
			`- **Across the machines that said their ${day}:** 2 of them`,
		);
	});
});
