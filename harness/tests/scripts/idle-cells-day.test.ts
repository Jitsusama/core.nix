import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	CLOSE_OFFERS,
	countingMarker,
	idleDayPath,
	offeredSign,
} from "../../extensions/observability-workflow/idle-day.ts";
import {
	countHere,
	formatIdleCells,
	idleCells,
} from "../../scripts/idle-cells.ts";
import {
	DAY_MOST_BYTES,
	type DaySums,
	daySums,
	daySumsAt,
	daySumsFrom,
	daysLine,
	isDaySums,
	readDays,
	SAMPLES_MOST,
	sumDays,
	writeSums,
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

/**
 * A machine's day: a start, two wakes from a park, one by context
 * alone that only set a wait again, and one by a job; the last cold.
 */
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
					delivered("14:00:00", [{ intent: "fyi", to: ["#harbour"] }]),
					call("14:00:05", { cost: 0.5, tools: [{ name: "standing" }] }),
					call("14:00:10", { cost: 1.5 }),
					said("16:00:00", JOB),
					call("16:00:01", { read: 0, write: 100_000, cost: 2 }),
				]),
			],
		]),
		logsUnread: 2,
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
		logsUnread: 0,
		...over,
	};
}

describe("a machine's day of idle cells as sums", () => {
	it("says each sum as the count it comes from says it", () => {
		const count = kestrelsDay();
		const s = count.sums;
		expect(daySums(count)).toEqual({
			schema: "idle-day.v1",
			day: DAY,
			machine: "kestrel",
			at: count.at,
			cells: 1,
			restHours: Number(s.idleHours.toFixed(2)),
			heldHours: Number((s.idleHours - s.parkedHours).toFixed(2)),
			cost: 5.1,
			wakes: 5,
			cold: { wakes: 1, cost: 2 },
			nothing: { wakes: 4, cost: 3.1 },
			waited: { wakes: 1, cost: 2 },
			notMeant: { wakes: 1, cost: 2 },
			parked: {
				wakes: 2,
				cost: 1,
				actMs: [20_500, 30_500],
				first: [0.25, 0.75],
			},
			logsUnread: 2,
		});
		expect(
			[s.idleHours > s.parkedHours, s.parkedHours > 0],
			"the day held both rest with a process and rest parked",
		).toEqual([true, true]);
	});

	it("writes what it reads, in less than a file may hold", () => {
		const sums = daySums(kestrelsDay());
		expect(daySumsFrom(JSON.stringify(sums))).toEqual(sums);
		expect(JSON.stringify(sums).length).toBeLessThan(DAY_MOST_BYTES);
	});

	it("carries no session, address or path of the machine", () => {
		const text = JSON.stringify(daySums(kestrelsDay()));
		expect(text).not.toContain("awake");
		expect(text).not.toContain("TERN");
		expect(text).not.toContain("/");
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
						// Each takes a second longer than the last, from ten.
						...Array.from({ length: 100 }, (_, nth) => [
							...woken(`${minute(nth)}:00`),
							call(`${minute(nth)}:${10 + Math.floor(nth / 2.5)}`),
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
		const steps = actMs.slice(1).map((ms, nth) => ms - (actMs[nth] ?? 0));
		expect(
			[Math.min(...steps), Math.max(...steps)],
			"no stretch of them is skipped: each step is one or two seconds",
		).toEqual([1000, 2000]);
	});

	it.each([
		["another schema", { schema: "idle-day.v2" }],
		["a day that is no date", { day: "yesterday" }],
		["a machine's name no node takes", { machine: "a b/../c" }],
		["a time that is none", { at: "soon" }],
		["a count below zero", { wakes: -1 }],
		["half a wake", { wakes: 9.5 }],
		["a sum that is no number", { cost: "12" }],
		["a cost past any day's", { cost: 1e300 }],
		["more cells than a machine holds", { cells: 1e9 }],
		["more hours at rest than its cells had in the day", { restHours: 73 }],
		["more hours holding a process than at rest", { heldHours: 41 }],
		["more cold wakes than wakes", { cold: { wakes: 10, cost: 4 } }],
		["a tally costing more than the day", { nothing: { wakes: 1, cost: 13 } }],
		["a tally with a field missing", { cold: { wakes: 2 } }],
		["no word of logs left unread", { logsUnread: undefined }],
		[
			"more times than a day carries",
			{
				wakes: 40,
				parked: {
					wakes: 40,
					cost: 1,
					actMs: Array.from({ length: SAMPLES_MOST + 1 }, () => 1),
					first: [],
				},
			},
		],
		[
			"more times than it had wakes from a park",
			{ parked: { wakes: 1, cost: 0.1, actMs: [1, 2], first: [] } },
		],
		[
			"a time longer than a week",
			{ parked: { wakes: 1, cost: 0.1, actMs: [8 * 86_400_000], first: [] } },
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
			wakes: 14,
			cold: { wakes: 3, cost: 6 },
			nothing: { wakes: 5, cost: 3.6 },
			logsUnread: 2,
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
		const line = daysLine(
			DAY,
			sumDays(DAY, [daySums(kestrelsDay()), ospreysDay()]),
		);
		expect(line).toMatch(
			/^- \*\*Across the other machines that said their 2026-11-12:\*\* 2 of them, 4 cells, /,
		);
		expect(line).toContain("14 wakes: 3 cold for $6.00;");
		expect(line).toContain(
			"those 3 took a median of 20.5 seconds to the cell's first act, the first call a median of $0.25",
		);
		expect(line).toContain(
			"The machines: kestrel, osprey. They left 2 logs unread, so the sum is short of those.",
		);
	});

	it("says so where no machine has said the day", () => {
		expect(daysLine(DAY, undefined)).toBe(
			"- **Across the other machines that said their 2026-11-12:** none has said it here yet.",
		);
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
	function gathered(machine: string, text: string, day = DAY): string {
		mkdirSync(join(root, machine), { recursive: true });
		const path = join(root, machine, `${day}.idle.json`);
		writeFileSync(path, text);
		return path;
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

	it("leave out a folder no machine is named as, and a file that is a link or a folder", () => {
		gathered("a machine", JSON.stringify(ospreysDay()));
		const real = gathered("osprey", JSON.stringify(ospreysDay()), "kept");
		mkdirSync(join(root, "skiff"));
		symlinkSync(real, join(root, "skiff", `${DAY}.idle.json`));
		mkdirSync(join(root, "tern", `${DAY}.idle.json`), { recursive: true });
		writeFileSync(join(root, "stray"), "no folder");
		expect(daySumsAt(real), "the file itself reads").toEqual(ospreysDay());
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
		expect(formatIdleCells(count)).not.toContain("Across the other machines");
	});

	it("are summed by the count for its day and the day before, this machine's own left out", async () => {
		const asked: string[] = [];
		const count = await countHere(
			"2099-01-02",
			Date.parse("2099-01-03T00:00:00.000Z"),
			() => [],
			(day) => {
				asked.push(day);
				return day === "2099-01-02"
					? [ospreysDay({ day, machine: hostname(), wakes: 500 })]
					: [
							ospreysDay({ day }),
							ospreysDay({ day, machine: hostname(), wakes: 500 }),
						];
			},
		);
		expect(asked).toEqual(["2099-01-02", "2099-01-01"]);
		expect(
			count.days?.map(({ day, sum }) => [day, sum?.machines, sum?.wakes]),
			"its own gathered day is in neither, so the first has none",
		).toEqual([
			["2099-01-02", undefined, undefined],
			["2099-01-01", ["osprey"], 9],
		]);
		const report = formatIdleCells(count);
		expect(report).toContain(
			"- **Across the other machines that said their 2099-01-02:** none has said it here yet.",
		);
		expect(report).toContain(
			"- **Across the other machines that said their 2099-01-01:** 1 of them",
		);
	});
});

describe("the count run to write a day's sums", () => {
	let home: string;
	beforeEach(() => {
		home = mkdtempSync(join(tmpdir(), "idle-sums-"));
	});
	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("writes them whole where the machine keeps them, and takes its claim away", () => {
		const folder = join(home, "idle-day");
		mkdirSync(folder);
		const path = idleDayPath(DAY, folder);
		writeFileSync(countingMarker(path), "1\n");

		expect(writeSums(kestrelsDay(), folder)).toBe(path);

		expect(daySumsAt(path)).toEqual(daySums(kestrelsDay()));
		expect(existsSync(countingMarker(path)), "its claim is gone").toBe(false);
	});

	/** Run the script as a session starts it, on a machine with no logs. */
	function run(day: string): { status: number; out: string } {
		const script = fileURLToPath(
			new URL("../../scripts/idle-cells.ts", import.meta.url),
		);
		try {
			const out = execFileSync(
				process.execPath,
				[
					"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
					script,
					"--day",
					day,
					"--sums",
				],
				{
					env: {
						...process.env,
						XDG_STATE_HOME: join(home, "state"),
						PI_CODING_AGENT_DIR: join(home, "agent"),
					},
					encoding: "utf8",
					stdio: ["ignore", "pipe", "pipe"],
				},
			);
			return { status: 0, out };
		} catch (error) {
			const failed = error as { status?: number; stderr?: string };
			return { status: failed.status ?? -1, out: failed.stderr ?? "" };
		}
	}

	it("counts a closed day and writes a file home would keep", () => {
		const ran = run(DAY);
		expect(ran.out).toMatch(/^Wrote the sums of 2026-11-12 to /);
		const [first = ""] = ran.out.split("\n");
		const path = first.replace(/^.* to (.*)\.$/, "$1");
		expect(path, "under the state home it was told").toMatch(
			new RegExp(`^${join(home, "state")}/.*/idle-day/${DAY}\\.json$`),
		);
		const text = readFileSync(path, "utf8");
		expect(daySumsFrom(text)).toMatchObject({
			schema: "idle-day.v1",
			day: DAY,
			machine: hostname(),
			cells: 0,
			wakes: 0,
		});
		// No node here says this machine's first realm is the work realm.
		expect(ran.out).toContain(
			"- waits-on-one: left out: this machine's mesh is not the work realm's",
		);
		expect(
			readFileSync(offeredSign(path), "utf8").trim().split("\n"),
			"the sign names each section this close offers, left out or not",
		).toEqual([...CLOSE_OFFERS]);
	}, 30_000);

	it("writes the day's waits on one cell or machine where another machine's run reads them", () => {
		mkdirSync(join(home, "state", "mycelium"), { recursive: true });
		writeFileSync(join(home, "state", "mycelium", "realm"), "work\n");
		const ran = run(DAY);
		expect(ran.out).toMatch(/\n- waits-on-one: written, \d+ rows\n/);
		// A cloud room runs no daily measure, so this close is the one
		// start its count of the strains its sessions sensed has.
		expect(ran.out).toContain("\n- strains-sensed: written, 1 rows\n");
		const [counts] = readdirSync(join(home, "state"), {
			recursive: true,
			encoding: "utf8",
		}).filter((name) => name.endsWith(`counts/${DAY}/waits-on-one.json`));
		const written: unknown = JSON.parse(
			readFileSync(join(home, "state", counts ?? ""), "utf8"),
		);
		expect(written).toMatchObject({ section: "waits-on-one", day: DAY });
		const days = (written as { rows: { kind: string; day?: string }[] }).rows
			.filter((row) => row.kind === "day")
			.map((row) => row.day);
		expect(days, "the seven days that end with the closed one").toEqual([
			"2026-11-06",
			"2026-11-07",
			"2026-11-08",
			"2026-11-09",
			"2026-11-10",
			"2026-11-11",
			DAY,
		]);
	}, 30_000);

	it("refuses a day that hasn't closed, before it counts", () => {
		const today = new Date().toISOString().slice(0, 10);
		const ran = run(today);
		expect([ran.status, ran.out.trim()]).toEqual([
			2,
			`${today} hasn't closed, so its sums aren't written.`,
		]);
		expect(existsSync(join(home, "state")), "nothing was written").toBe(false);
	}, 30_000);
});
