/**
 * pi-record following a session whose model is writing: node running
 * the script as it stands, beside a log and a file of the message so
 * far written as a session writes them.
 */

import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	dropSoFar,
	soFarFile,
	writeSoFar,
} from "../../lib/internal/logs/so-far.ts";
import { until } from "../support/until.ts";
import { addToLog, typed, writeLog } from "../support/written-logs.ts";

const SCRIPT = join(import.meta.dirname, "..", "..", "scripts", "pi-record.ts");

/** How long a run may take on a busy machine before it is given up on. */
const RUN_WITHIN = { timeout: 60_000 };

/** How long a line is waited for, on a machine as busy. */
const SAID_WITHIN_MS = 30_000;

let home: string;
let log: string;
let running: ChildProcessWithoutNullStreams[];

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "pi-record-writing-"));
	log = writeLog(
		join(home, ".pi", "agent", "sessions"),
		"--src--/2026-12-09T10-00-00-000Z_s1.jsonl",
		[typed("e1", "Run the gate")],
	);
	running = [];
});

afterEach(() => {
	for (const child of running) child.kill("SIGKILL");
	rmSync(home, { recursive: true, force: true });
});

/** pi-record asked `ask`, with each line it says kept as it comes. */
function asked(ask: object) {
	const child = spawn(
		"node",
		["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", SCRIPT],
		{ env: { PATH: process.env.PATH, HOME: home } },
	);
	running.push(child);
	child.stdin.on("error", () => {});
	const said: Record<string, unknown>[] = [];
	createInterface(child.stdout).on("line", (line) => {
		said.push(JSON.parse(line));
	});
	const ended = new Promise<number | null>((resolve) => {
		child.on("close", (code) => resolve(code));
	});
	child.stdin.write(`${JSON.stringify(ask)}\n`);
	return {
		said,
		ended,
		/** Waits until everything written was said, and gives how many lines that took. */
		async caughtUp(): Promise<number> {
			await until(
				"everything written said",
				() => said.at(-1)?.type === "caught-up",
				SAID_WITHIN_MS,
			);
			return said.length;
		},
		/** Waits for it to have said `count` lines, and gives them. */
		async lines(count: number): Promise<Record<string, unknown>[]> {
			await until(
				`${count} lines said`,
				() => said.length >= count,
				SAID_WITHIN_MS,
			);
			return said;
		},
		/** Its asker leaves, and it ends. */
		async leave(): Promise<number | null> {
			child.stdin.end();
			return await ended;
		},
	};
}

/** The model's message as its entry lands in the log, now. */
const landed = (id: string, text: string) => ({
	type: "message",
	id,
	timestamp: new Date().toISOString(),
	message: { role: "assistant", content: [{ type: "text", text }] },
});

/**
 * The session writes its message as far as `text`, the file's time set
 * to the clock's: a disk may date a write a few milliseconds early.
 */
function wrote(text: string): void {
	const at = new Date();
	writeSoFar(log, { at: at.toISOString(), text });
	utimesSync(soFarFile(log), at, at);
}

describe("pi-record following a model that is writing", () => {
	it(
		"says the text as it grows, then gone just before its entry, among no other lines",
		RUN_WITHIN,
		async () => {
			const run = asked({ session: "s1", after: "e1", follow: true });
			const before = await run.caughtUp();
			expect(run.said.at(-1)).toEqual({ type: "caught-up", last: "e1" });
			// Its mark is laid as it says so, in the same pass over the log.
			expect(readdirSync(dirname(log))).toContain(
				"2026-12-09T10-00-00-000Z_s1.followed",
			);

			wrote("It");
			await run.lines(before + 1);
			wrote("It ran.");
			await run.lines(before + 2);
			const entry = landed("e2", "It ran.");
			const landedAt = Date.parse(entry.timestamp);
			addToLog(log, [entry]);
			await run.lines(before + 4);
			dropSoFar(log);
			// The next message is written in a later millisecond than the last landed.
			await until("a later millisecond", () => Date.now() > landedAt + 1);
			wrote("Next");
			await run.lines(before + 5);

			expect(
				run.said.slice(before).map(({ at: _at, ...line }) => line),
			).toEqual([
				{ type: "writing", text: "It" },
				{ type: "writing", text: "It ran." },
				{ type: "writing", gone: true },
				{ type: "entry", entry },
				{ type: "writing", text: "Next" },
			]);
			expect(await run.leave()).toBe(0);
			expect(readdirSync(dirname(log))).not.toContain(
				"2026-12-09T10-00-00-000Z_s1.followed",
			);
		},
	);

	it(
		"says it gone when the session takes the file away, as a stopped run does",
		RUN_WITHIN,
		async () => {
			const run = asked({ session: "s1", lean: true, last: 5, follow: true });
			const before = await run.caughtUp();
			wrote("It");
			await run.lines(before + 1);

			dropSoFar(log);
			await run.lines(before + 2);

			expect(
				run.said.slice(before).map(({ at: _at, ...line }) => line),
			).toEqual([
				{ type: "writing", text: "It" },
				{ type: "writing", gone: true },
			]);
		},
	);

	it(
		"lays no mark and says no such line where it is not asked to follow",
		RUN_WITHIN,
		async () => {
			wrote("It");

			const run = asked({ session: "s1" });
			const code = await run.leave();

			expect(code).toBe(0);
			expect(run.said.map((line) => line.type)).toEqual([
				"header",
				"entry",
				"caught-up",
			]);
			expect(readdirSync(dirname(log)).sort()).toEqual([
				"2026-12-09T10-00-00-000Z_s1.jsonl",
				"2026-12-09T10-00-00-000Z_s1.so-far.json",
			]);
		},
	);
});
