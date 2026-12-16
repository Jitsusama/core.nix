/**
 * The day's load of every cell, read from logs and messages on disk.
 */
import { mkdirSync, mkdtempSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	type LoadMark,
	MOST_UNASKED_AN_HOUR,
	type SaidLoad,
	saidWith,
} from "../../lib/mesh/load.ts";
import {
	cellHours,
	dayLoad,
	formatDay,
	formatRealm,
	formatSpread,
	loadSection,
	logsBetween,
	marksOf,
	messagesOf,
	presencesIn,
	saidCells,
	talkShare,
} from "../../scripts/cell-load.ts";

const DAY = "2026-12-15";
const since = Date.parse(`${DAY}T00:00:00Z`);
const until = since + 24 * 60 * 60 * 1000;
const at = (hour: number) => since + hour * 60 * 60 * 1000 + 1;

function handed(
	hour: number,
	heard: number,
	awaited = 0,
	beside = 0,
): LoadMark {
	return {
		kind: "handed",
		at: at(hour),
		heard,
		awaited,
		beside,
		glanced: 0,
		asked: false,
	};
}

/** What a cell's presence says once it has counted these marks. */
function said(marks: readonly LoadMark[]): SaidLoad | undefined {
	return marks.reduce<SaidLoad | undefined>(saidWith, undefined);
}

describe("a day as presences say it", () => {
	const presences: unknown[] = [
		{
			addresses: ["KESTRL"],
			machine: "kestrel",
			load: said([handed(3, 4), handed(4, 2)]),
		},
		{
			addresses: ["OSPREY", "#harness"],
			machine: "osprey",
			load: said([
				handed(5, MOST_UNASKED_AN_HOUR + 5, 0, 7),
				{ kind: "shed", at: at(5), shed: 2 },
				handed(6, 1),
			]),
		},
		// Another day's count: it says nothing of this one.
		{ addresses: ["SKIFFA"], load: said([handed(49, 3)]) },
		// From before cells said their load, and one that says it out of shape.
		{ addresses: ["TERNAA"] },
		{ addresses: ["HERONA"], load: { now: "busy" } },
		"no presence",
	];

	it("is each cell's own count, the cell longest over a bar first", () => {
		const { cells, silent } = saidCells(presences, DAY);

		expect(cells.map((one) => [one.cell, one.machine])).toEqual([
			["OSPREY", "osprey"],
			["KESTRL", "kestrel"],
		]);
		expect(silent).toBe(4);
		expect(cells[0]?.load).toMatchObject({
			heard: MOST_UNASKED_AN_HOUR + 6,
			beside: 7,
			shed: 2,
			overHours: 1,
			peak: { hour: `${DAY}T05`, heard: MOST_UNASKED_AN_HOUR + 5 },
		});
	});

	it("reads as the four counts and the worst cells", () => {
		const report = formatRealm(
			DAY,
			saidCells(presences, DAY),
			{ messages: 40, busiest: ["OSPREY", "KESTRL"], share: 0.25 },
			"skiff",
		);

		expect(report).toContain(
			`${DAY} (UTC), what each cell's presence says, as skiff holds them: 2 cells said their day, 4 presences said none.`,
		);
		expect(report).toContain(
			"Most heard by one cell in its heaviest hour: 20, 20 of them unasked (OSPREY, 05h).",
		);
		expect(report).toContain("Over a bar: 1 cell-hours, 1 cells (aim 0).");
		expect(report).toContain(
			"Handed over that bear on nothing the cell holds: 7 of 27 heard; cut to a line for want of room: 2.",
		);
		expect(report).toContain(
			"Busiest five's share of talk: 25.0% of 40 messages (OSPREY, KESTRL; aim under 15%).",
		);
		expect(report).toMatch(/Worst 2 cells:\n {2}OSPREY\s+over 1h.*osprey\n/);
	});

	it("says so where no cell said its day", () => {
		const report = formatRealm(
			"2026-12-01",
			saidCells(presences, "2026-12-01"),
			undefined,
			"skiff",
		);

		expect(report).toContain("0 cells said their day, 6 presences said none.");
		expect(report).toContain("No cell said it heard anything.");
		expect(report).toContain(
			"No message of that day is in this machine's mesh.",
		);
		expect(report).not.toContain("Worst");
	});

	it("is read from every whole presence in the mesh's folder", () => {
		const folder = mkdtempSync(join(tmpdir(), "cell-load-presence-"));
		writeFileSync(join(folder, "s-kestrel.json"), '{"addresses":["KESTRL"]}');
		writeFileSync(join(folder, "s-osprey.json"), "{ half");
		writeFileSync(join(folder, "notes.txt"), "no presence");

		expect(presencesIn(folder)).toEqual([{ addresses: ["KESTRL"] }]);
		expect(presencesIn(join(folder, "none"))).toEqual([]);
	});
});

describe("a day's cell-hours", () => {
	const marks = new Map<string, LoadMark[]>([
		["KESTRL", [handed(3, 4), handed(3, 40, 30), handed(30, 99)]],
		[
			"OSPREY",
			[
				handed(5, MOST_UNASKED_AN_HOUR + 5),
				{ kind: "shed", at: at(5), shed: 2 },
			],
		],
	]);
	const hours = cellHours(marks, DAY);

	it("are each cell's hours of that day alone, the worst first", () => {
		expect(
			hours.map((hour) => [hour.cell, hour.hour, hour.heard, hour.over]),
		).toEqual([
			["OSPREY", `${DAY}T05`, MOST_UNASKED_AN_HOUR + 5, ["unasked"]],
			["KESTRL", `${DAY}T03`, 44, []],
		]);
	});

	it("give the day's counts and say them as a report", () => {
		const talk = talkShare([
			{ from: "KESTRL", to: ["@OSPREY", "#repo/skiff"] },
			{ from: "TERN00", to: ["#repo/skiff"] },
		]);
		const load = dayLoad(DAY, hours, talk);

		expect(load).toMatchObject({
			cells: 2,
			hoursOver: 1,
			cellsOver: 1,
			heard: 64,
			shed: 2,
			mostHeard: { cell: "KESTRL", heard: 44 },
		});
		const report = formatDay(load, "kestrel");
		expect(report).toContain(
			`${DAY} (UTC), the logs on kestrel: 2 cells, 2 cell-hours.`,
		);
		expect(report).toContain(
			"Most heard by one cell in an hour: 44, 14 of them unasked (KESTRL, 03h).",
		);
		expect(report).toContain("Over a bar: 1 cell-hours, 1 cells (aim 0).");
		expect(report).toContain(
			"Busiest five's share of talk: 100.0% of 2 messages",
		);
		expect(report).toContain("OSPREY    05h  heard 20 (20 unasked)");
		expect(report).toContain("OVER unasked");
		expect(formatSpread(hours)).toContain("of those, unasked: p50 20");
	});

	it("say so where the day holds no hour and no message", () => {
		const report = formatDay(dayLoad(DAY, [], undefined), "kestrel");
		expect(report).toContain("No cell here heard anything.");
		expect(report).toContain(
			"No message of that day is in this machine's mesh.",
		);
	});
});

describe("the share of talk", () => {
	it("is of messages to or from the five addresses touched most, groups left out", () => {
		const one = (from: string, ...to: string[]) => ({ from, to });
		const talk = talkShare([
			...["A", "B", "C", "D", "E"].flatMap((hub) => [
				one(hub, "@Z"),
				one(hub, "@Z"),
			]),
			one("F", "#all"),
			one("G", "#all"),
		]);

		expect(talk?.busiest).toEqual(["Z", "A", "B", "C", "D"]);
		expect(talk?.messages).toBe(12);
		expect(talk?.share).toBeCloseTo(10 / 12);
		expect(talkShare([])).toBeUndefined();
	});
});

describe("what is read from disk", () => {
	const root = mkdtempSync(join(tmpdir(), "cell-load-"));
	const line = (hour: number) =>
		JSON.stringify({
			type: "custom_message",
			customType: "mesh",
			details: {
				messages: [{}],
				glanced: [],
				turn: false,
				why: ["sent to this peer"],
			},
			timestamp: new Date(at(hour)).toISOString(),
		});

	it("is the logs written in the span, one folder down too, and their marks within it", async () => {
		const sessions = join(root, "sessions");
		mkdirSync(join(sessions, "--skiff--"), { recursive: true });
		const top = join(
			sessions,
			"2026-12-14T23-00-00-000Z_aaaaaaaa-0000-0000-0000-00000000aaaa.jsonl",
		);
		const below = join(
			sessions,
			"--skiff--",
			"2026-12-15T02-00-00-000Z_bbbbbbbb-0000-0000-0000-00000000bbbb.jsonl",
		);
		const old = join(
			sessions,
			"2026-12-01T00-00-00-000Z_cccccccc-0000-0000-0000-00000000cccc.jsonl",
		);
		const later = join(
			sessions,
			"2026-12-16T00-00-00-001Z_dddddddd-0000-0000-0000-00000000dddd.jsonl",
		);
		writeFileSync(top, `${line(-1)}\n${line(1)}\n${line(1)}\n`);
		writeFileSync(below, `${line(4)}\n${line(25)}\n`);
		writeFileSync(old, `${line(2)}\n`);
		writeFileSync(later, `${line(26)}\n`);
		writeFileSync(join(sessions, "notes.txt"), "no log");
		const longAgo = new Date(since - 1000);
		utimesSync(old, longAgo, longAgo);

		const paths = logsBetween(sessions, since, until);
		expect(paths.sort()).toEqual([below, top].sort());

		const marks = await marksOf(paths, since, until);
		expect(marks.get("0000AAAA")).toHaveLength(2);
		expect(marks.get("0000BBBB")).toHaveLength(1);
	});

	it("is the day's messages, from its folder and from the top, each once", () => {
		const mesh = join(root, "messages");
		mkdirSync(join(mesh, DAY), { recursive: true });
		const message = (id: string, day: string) =>
			JSON.stringify({
				id,
				at: `${day}T04:00:00.000Z`,
				from: "KESTRL",
				to: ["@OSPREY", 7],
			});
		writeFileSync(join(mesh, DAY, "1-a.json"), message("1-a", DAY));
		writeFileSync(join(mesh, "1-a.json"), message("1-a", DAY));
		writeFileSync(join(mesh, "2-b.json"), message("2-b", DAY));
		writeFileSync(join(mesh, "3-c.json"), message("3-c", "2026-12-16"));
		writeFileSync(join(mesh, "4-d.json"), "{ half");

		expect(messagesOf(mesh, DAY)).toEqual([
			{ from: "KESTRL", to: ["@OSPREY"] },
			{ from: "KESTRL", to: ["@OSPREY"] },
		]);
		expect(messagesOf(join(root, "none"), DAY)).toEqual([]);
	});

	it("is a measure's section for the last whole day, by the logs and then by the presences", async () => {
		const sessions = join(root, "section-sessions");
		const mesh = join(root, "section-mesh");
		mkdirSync(sessions, { recursive: true });
		mkdirSync(join(mesh, "presence"), { recursive: true });
		writeFileSync(
			join(
				sessions,
				"2026-12-15T02-00-00-000Z_bbbbbbbb-0000-0000-0000-00000000bbbb.jsonl",
			),
			`${line(4)}\n${line(4)}\n`,
		);
		writeFileSync(
			join(mesh, "presence", "kestrel.json"),
			JSON.stringify({
				addresses: ["KESTRL"],
				machine: "kestrel",
				load: said([handed(3, 4), handed(26, 1)]),
			}),
		);

		const section = await loadSection(until + 1, { sessions, mesh });

		expect(section.split("\n")[0]).toBe(`## Cell Load, ${DAY}`);
		expect(section).toContain("1 cells, 1 cell-hours.");
		expect(section).toContain("Most heard by one cell in an hour: 2, 2");
		expect(section).toContain("1 cells said their day, 0 presences said none.");
		expect(section).toContain("heaviest hour: 4, 4 of them unasked (KESTRL");
	});

	it("says a sessions folder it can't list in the logs' place, and still reads the presences", async () => {
		const mesh = join(root, "section-mesh");

		const section = await loadSection(until + 1, {
			sessions: join(root, "no-sessions"),
			mesh,
		});

		expect(section).toContain("This machine's session logs could not be read");
		expect(section).toContain("1 cells said their day");
	});
});
