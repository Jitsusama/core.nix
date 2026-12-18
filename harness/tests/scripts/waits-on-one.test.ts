/**
 * The count of waits on one named cell or machine, read from a
 * machine's own mesh folder and session logs.
 */
import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	count,
	eachLine,
	messagesIn,
	saidIn,
	sharedOf,
	told,
} from "../../scripts/waits-on-one.ts";

const DAY = Date.parse("2026-12-15T00:00:00.000Z");
const HOUR_MS = 3_600_000;

function iso(hour: number): string {
	return new Date(DAY + hour * HOUR_MS).toISOString();
}

/** A log line as a session keeps a change of its standing. */
function standing(hour: number, waitingOn?: string): string {
	return JSON.stringify({
		type: "custom",
		customType: "standing",
		data:
			waitingOn === undefined
				? {}
				: { waitingOn: { text: waitingOn, at: DAY + hour * HOUR_MS } },
		timestamp: iso(hour),
	});
}

function message(
	folder: string,
	at: number,
	over: Record<string, unknown>,
): void {
	const id = `${DAY + at}-CELL0A-1-${String(at).padStart(8, "0")}`;
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, `${id}.json`),
		JSON.stringify({
			v: 1,
			id,
			at: new Date(DAY + at * 60_000).toISOString(),
			from: "CELL0A",
			to: ["@CELL0B"],
			text: "will you run it?",
			intent: "question",
			pid: 1,
			...over,
		}),
	);
}

const roots: string[] = [];

afterEach(() => {
	for (const root of roots.splice(0)) {
		rmSync(root, { recursive: true, force: true });
	}
});

/** A machine's records: a mesh folder and a folder for its sessions' logs. */
function machine(): { mesh: string; sessions: string; log: string } {
	const root = mkdtempSync(join(tmpdir(), "waits-on-one-"));
	roots.push(root);
	const mesh = join(root, "mesh");
	const sessions = join(root, "sessions");
	mkdirSync(join(sessions, "--work--"), { recursive: true });
	mkdirSync(join(mesh, "presence"), { recursive: true });
	return { mesh, sessions, log: logOf(sessions, "tern") };
}

function logOf(sessions: string, session: string): string {
	return join(
		sessions,
		"--work--",
		`2026-12-15T00-00-00-000Z_${session}.jsonl`,
	);
}

/** Writes a log last written at `hour` of the day, whatever the clock says. */
function written(log: string, hour: number, lines: readonly string[]): void {
	writeFileSync(log, lines.join("\n"));
	const at = (DAY + hour * HOUR_MS) / 1000;
	utimesSync(log, at, at);
}

function present(mesh: string, presence: Record<string, unknown>): void {
	writeFileSync(
		join(mesh, "presence", `${String(presence.session)}.json`),
		JSON.stringify(presence),
	);
}

function counted(mesh: string, sessions: string, hour = 6) {
	return count({
		mesh,
		sessions,
		index: join(mesh, "no-index.jsonl"),
		now: DAY + hour * HOUR_MS,
		days: 2,
	});
}

describe("a session's log", () => {
	it("says each change of its «waiting on» line and the last moment it holds", () => {
		const { log } = machine();
		writeFileSync(
			log,
			[
				standing(1, "the owner's yes"),
				JSON.stringify({ type: "message", timestamp: iso(2) }),
				standing(3),
				JSON.stringify({ type: "message", timestamp: iso(5) }),
				'{"type":"custom","customType":"standing","data":{"waitingOn"',
			].join("\n"),
		);
		expect(saidIn(log)).toEqual({
			session: "tern",
			said: [
				{ session: "tern", at: DAY + HOUR_MS, line: "the owner's yes" },
				{ session: "tern", at: DAY + 3 * HOUR_MS, line: "" },
			],
			ended: DAY + 5 * HOUR_MS,
		});
	});

	it("says nothing of a log that isn't there, nor of a folder named as one", () => {
		const { log } = machine();
		mkdirSync(log);
		const nothing = { said: [], ended: 0 };
		expect(saidIn(join(tmpdir(), "no-such-log.jsonl"))).toMatchObject(nothing);
		expect(saidIn(log)).toMatchObject(nothing);
	});

	it("takes an entry's own stamp for when it was written, not one inside what it holds", () => {
		const { log } = machine();
		writeFileSync(
			log,
			[
				`{"type":"message","id":"a","timestamp":"${iso(2)}","message":{"content":[{"arguments":{"timestamp":"${iso(900)}"}}]}}`,
				`{"type":"custom","customType":"budget","data":{"timestamp":"${iso(800)}"},"id":"b","timestamp":"${iso(3)}"}`,
			].join("\n"),
		);
		expect(saidIn(log).ended).toBe(DAY + 3 * HOUR_MS);
	});

	it("reads the same lines whatever the chunk cuts through: a line or a character", () => {
		const { log } = machine();
		const lines = [
			"«waiting on» é",
			"",
			"the owner's yes ✓",
			"last, with no newline",
		];
		writeFileSync(log, lines.join("\n"));
		for (const bytes of [1, 2, 3, 5, 1 << 10]) {
			const read: string[] = [];
			eachLine(log, (line) => read.push(line), bytes);
			expect(read).toEqual(lines);
		}
	});
});

describe("a mesh folder", () => {
	it("gives the messages at its top and in each day's folder, in the order sent", () => {
		const { mesh } = machine();
		message(join(mesh, "messages"), 2, {});
		message(join(mesh, "messages", "2026-12-14"), 1, {});
		message(join(mesh, "messages", ".writing"), 3, {});
		expect(messagesIn(mesh).map((one) => one.id.slice(-1))).toEqual(["1", "2"]);
	});

	it("gives once a message that lies at the top beside its day's copy", () => {
		const { mesh } = machine();
		message(join(mesh, "messages"), 1, {});
		message(join(mesh, "messages", "2026-12-14"), 1, {});
		expect(messagesIn(mesh)).toHaveLength(1);
	});

	it("holds nothing where there is no folder", () => {
		expect(messagesIn(join(tmpdir(), "no-such-mesh"))).toEqual([]);
	});

	it("keeps of a message's text only what names another message", () => {
		const { mesh } = machine();
		message(join(mesh, "messages"), 1, {
			text: "On 00000007 and 1797465601622-CELL0C-1-a1864a9c: the fence refused it, so no.",
		});
		expect(messagesIn(mesh).map((one) => one.text)).toEqual([
			"00000007 1797465601622 a1864a9c",
		]);
	});
});

describe("a machine's count", () => {
	it("counts what its sessions said they waited on and the questions it heard", () => {
		const { mesh, sessions, log } = machine();
		written(log, 4, [
			standing(1, "CELL0B's yes; the gate run"),
			standing(3, "the laptop's update"),
			JSON.stringify({ type: "message", timestamp: iso(4) }),
		]);
		message(join(mesh, "messages"), 1, {});
		message(join(mesh, "messages"), 2, {
			from: "CELL0C",
			to: ["@CELL0A"],
			intent: "fyi",
			re: `${DAY + 1}-CELL0A-1-00000001`,
		});
		present(mesh, { session: "skiff", addresses: ["CELL0B", "CELL0C"] });
		const read = counted(mesh, sessions);
		expect(read).toMatchObject({ logs: 1, logsAway: 0, messages: 2 });
		expect(read.days.at(-1)).toMatchObject({
			day: "2026-12-15",
			sessions: 1,
			needless: 1,
			needlessHours: 2,
			onOnePlace: 1,
			onOnePlaceHours: 1,
			questions: 1,
			mostAskedShare: 1,
			asks: 1,
			unanswered: 0,
			medianMinutes: 1,
		});
		expect(read.waits.map((wait) => [wait.on, wait.act])).toEqual([
			["cell", "say"],
			["program", undefined],
			["machine", "home-lay"],
		]);
	});

	it("reads only the logs of the sessions it is told are this realm's", () => {
		const { mesh, sessions, log } = machine();
		const ended = JSON.stringify({ type: "message", timestamp: iso(4) });
		written(log, 4, [standing(1, "the laptop's update"), ended]);
		written(logOf(sessions, "osprey"), 4, [
			standing(2, "a restart of the desktop"),
			ended,
		]);
		const where = {
			mesh,
			sessions,
			index: join(mesh, "no-index.jsonl"),
			now: DAY + 6 * HOUR_MS,
			days: 2,
		};
		const every = count(where);
		const alone = count({ ...where, ours: (session) => session === "tern" });
		expect(every).toMatchObject({ logs: 2, logsNotOurs: 0 });
		expect(every.waits.map((wait) => wait.session).sort()).toEqual([
			"osprey",
			"tern",
		]);
		expect(alone).toMatchObject({ logs: 1, logsNotOurs: 1 });
		expect(alone.waits.map((wait) => wait.session)).toEqual(["tern"]);
		expect(alone.days.at(-1)).toMatchObject({ sessions: 1, onOnePlace: 1 });
	});

	const open = [standing(1, "the owner's yes"), standing(2)].slice(0, 1);

	it("has the line of a session still on the mesh stand until the count", () => {
		const { mesh, sessions, log } = machine();
		written(log, 1, open);
		present(mesh, { session: "tern", addresses: ["CELL0B"] });
		expect(counted(mesh, sessions).waits[0]?.to).toBe(DAY + 6 * HOUR_MS);
	});

	it("ends the line of a session that is gone, or has ended, where its log ends", () => {
		const { mesh, sessions, log } = machine();
		written(log, 1, open);
		expect(counted(mesh, sessions).waits[0]?.to).toBe(DAY + HOUR_MS);
		present(mesh, { session: "tern", addresses: ["CELL0B"], ended: iso(1) });
		expect(counted(mesh, sessions).waits[0]?.to).toBe(DAY + HOUR_MS);
	});

	it("ends no line after the count, whatever a stamp in its log says", () => {
		const { mesh, sessions, log } = machine();
		written(log, 1, [
			...open,
			JSON.stringify({ type: "message", timestamp: iso(900) }),
		]);
		expect(counted(mesh, sessions).waits[0]?.to).toBe(DAY + 6 * HOUR_MS);
	});

	it("counts once a wait that a rolled log carries under a new session", () => {
		const { mesh, sessions, log } = machine();
		const before = [standing(1, "the owner's yes"), standing(3)];
		written(log, 3, before);
		written(logOf(sessions, "osprey"), 5, [
			...before,
			JSON.stringify({ type: "message", timestamp: iso(5) }),
		]);
		const read = counted(mesh, sessions);
		expect(read.logs).toBe(2);
		expect(read.days.at(-1)).toMatchObject({
			sessions: 1,
			needless: 1,
			needlessHours: 2,
		});
	});

	it("passes over a log last written before the days it counts", () => {
		const { mesh, sessions, log } = machine();
		written(log, -72, open);
		expect(counted(mesh, sessions).logs).toBe(0);
	});

	it("takes as an answer a line that names the question by the end of its id", () => {
		const { mesh, sessions } = machine();
		message(join(mesh, "messages"), 1, {});
		message(join(mesh, "messages"), 2, {
			from: "CELL0B",
			to: ["@CELL0A"],
			intent: "fyi",
			text: "To your 00000001: yes, it ran.",
		});
		expect(counted(mesh, sessions).days.at(-1)).toMatchObject({
			asks: 1,
			unanswered: 0,
		});
	});
});

describe("the count where a run from another machine reads it", () => {
	/** A machine whose one session waited and whose one question drew an answer. */
	function read() {
		const { mesh, sessions, log } = machine();
		written(log, 4, [
			standing(1, "CELL0B's yes; the gate run"),
			standing(3, "the laptop's update"),
			JSON.stringify({ type: "message", timestamp: iso(4) }),
		]);
		message(join(mesh, "messages"), 1, {});
		message(join(mesh, "messages"), 2, {
			from: "CELL0B",
			to: ["@CELL0A"],
			intent: "fyi",
			re: `${DAY + 1}-CELL0A-1-00000001`,
		});
		message(join(mesh, "messages"), 3, { to: ["@CELL0D77"] });
		return counted(mesh, sessions);
	}

	it("says each day, each day's most-asked cells and each act as a row", () => {
		const shared = sharedOf(read(), "2026-12-15");
		expect(shared).toMatchObject({ name: "waits-on-one", day: "2026-12-15" });
		expect(
			shared.rows.filter(
				(row) => row.day === "2026-12-15" && row.kind !== "day-act",
			),
		).toEqual([
			{
				kind: "day",
				day: "2026-12-15",
				sessions: 1,
				needless: 1,
				"needless-hours": 2,
				"one-place": 1,
				"one-place-hours": 1,
				questions: 2,
				asks: 2,
				unanswered: 1,
				"share-to-most-asked": 1,
				"median-minutes": 1,
				"slow-minutes": 1,
			},
			{ kind: "asked", day: "2026-12-15", cell: "CELL0B", count: 1 },
			{ kind: "asked", day: "2026-12-15", cell: "another cell", count: 1 },
		]);
		const acts = shared.rows.filter((row) => row.kind === "act");
		expect(acts.map((row) => row.act).sort()).toEqual(
			"end gate home home-lay key lay merge other owner restart review say work".split(
				" ",
			),
		);
		expect(acts.filter((row) => row.waits !== 0)).toEqual([
			{
				kind: "act",
				act: "say",
				safely: "itself",
				waits: 1,
				hours: 2,
				"longest-hours": 2,
			},
			{
				kind: "act",
				act: "home-lay",
				safely: "program",
				waits: 1,
				hours: 1,
				"longest-hours": 1,
			},
		]);
	});

	it("says each act of the offered day itself, and of no other day", () => {
		const { rows } = sharedOf(read(), "2026-12-15");
		const ofDay = rows.filter((row) => row.kind === "day-act");
		expect(new Set(ofDay.map((row) => row.day))).toEqual(
			new Set(["2026-12-15"]),
		);
		expect(ofDay).toHaveLength(13);
		expect(ofDay.filter((row) => row.waits !== 0)).toEqual([
			{
				kind: "day-act",
				day: "2026-12-15",
				act: "say",
				safely: "itself",
				waits: 1,
				hours: 2,
				"longest-hours": 2,
			},
			{
				kind: "day-act",
				day: "2026-12-15",
				act: "home-lay",
				safely: "program",
				waits: 1,
				hours: 1,
				"longest-hours": 1,
			},
		]);
		expect(
			sharedOf(read(), "2026-12-01").rows.filter(
				(row) => row.kind === "day-act",
			),
		).toEqual([]);
	});

	it("leaves out of a day's row what the day gives no number for", () => {
		const [first] = sharedOf(read(), "2026-12-15").rows;
		expect(first).toEqual({
			kind: "day",
			day: "2026-12-14",
			sessions: 0,
			needless: 0,
			"needless-hours": 0,
			"one-place": 0,
			"one-place-hours": 0,
			questions: 0,
			asks: 0,
			unanswered: 0,
		});
	});

	it("holds only what such a count may: no word a session said", () => {
		const { rows } = sharedOf(read(), "2026-12-15");
		expect(notHeld(rows, wordsOf("waits-on-one") ?? [], new Set())).toBe(
			undefined,
		);
		expect(JSON.stringify(rows)).not.toMatch(/yes|gate run|update/);
	});
});

describe("what a run is told", () => {
	it("reads seven days unless told, and takes each option with its value", () => {
		expect(told([])).toEqual({ days: 7 });
		expect(
			told([
				"--days",
				"3",
				"--json",
				"out.json",
				"--mesh",
				"m",
				"--sessions",
				"s",
			]),
		).toEqual({ days: 3, json: "out.json", mesh: "m", sessions: "s" });
	});

	it.each([
		[
			["--day", "3"],
			["--day", "3"],
		],
		[["--days", "week"], ["--days week"]],
		[["--days", "0"], ["--days 0"]],
		[["--days", "1.5"], ["--days 1.5"]],
		[["--json"], ["--json"]],
		[["--mesh", "--json", "out.json"], ["--mesh"]],
	])("refuses %j, naming %j", (args, stray) => {
		expect(told(args)).toEqual({ stray });
	});
});
