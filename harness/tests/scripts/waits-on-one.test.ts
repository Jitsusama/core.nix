/**
 * The count of waits on one named cell or machine, read from a
 * machine's own mesh folder and session logs.
 */
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { count, messagesIn, saidIn } from "../../scripts/waits-on-one.ts";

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

/** A machine's records: a mesh folder and one session's log. */
function machine(): { mesh: string; sessions: string; log: string } {
	const root = mkdtempSync(join(tmpdir(), "waits-on-one-"));
	const mesh = join(root, "mesh");
	const sessions = join(root, "sessions");
	mkdirSync(join(sessions, "--work--"), { recursive: true });
	mkdirSync(join(mesh, "presence"), { recursive: true });
	const log = join(sessions, "--work--", "2026-12-15T00-00-00-000Z_tern.jsonl");
	return { mesh, sessions, log };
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
			said: [
				{ session: "tern", at: DAY + HOUR_MS, line: "the owner's yes" },
				{ session: "tern", at: DAY + 3 * HOUR_MS, line: "" },
			],
			ended: DAY + 5 * HOUR_MS,
		});
	});

	it("says nothing of a log that isn't there", () => {
		expect(saidIn(join(tmpdir(), "no-such-log.jsonl"))).toEqual({
			said: [],
			ended: 0,
		});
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

	it("holds nothing where there is no folder", () => {
		expect(messagesIn(join(tmpdir(), "no-such-mesh"))).toEqual([]);
	});
});

describe("a machine's count", () => {
	it("counts what its sessions said they waited on and the questions it heard", () => {
		const { mesh, sessions, log } = machine();
		writeFileSync(
			log,
			[
				standing(1, "CELL0B's yes; the gate run"),
				standing(3, "the laptop's update"),
				JSON.stringify({ type: "message", timestamp: iso(4) }),
			].join("\n"),
		);
		message(join(mesh, "messages"), 1, {});
		message(join(mesh, "messages"), 2, {
			from: "CELL0C",
			to: ["@CELL0A"],
			intent: "fyi",
			re: `${DAY + 1}-CELL0A-1-00000001`,
		});
		writeFileSync(
			join(mesh, "presence", "tern.json"),
			JSON.stringify({ session: "tern", addresses: ["CELL0B", "CELL0C"] }),
		);
		const counted = count({
			mesh,
			sessions,
			index: join(mesh, "no-index.jsonl"),
			now: DAY + 6 * HOUR_MS,
			days: 2,
		});
		expect(counted).toMatchObject({ logs: 1, messages: 2 });
		expect(counted.days.at(-1)).toMatchObject({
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
		expect(counted.waits.map((wait) => [wait.on, wait.act])).toEqual([
			["cell", "say"],
			["program", undefined],
			["machine", "lay"],
		]);
	});
});
