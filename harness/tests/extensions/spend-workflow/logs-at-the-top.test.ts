/**
 * The session logs the spend ledger reads, those lying directly in
 * pi's store among them. A host given the store as its session folder
 * keeps each log there under no folder: on 16 December 2026 one
 * machine held 51 of its 77 logs so, every session started that day
 * among them, and the ledger read the 26 in folders alone.
 */

import { mkdirSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { indexSessionLogs } from "../../../extensions/spend-workflow/indexer.ts";
import { logsSince } from "../../../extensions/spend-workflow/standing.ts";
import { openTurnStore } from "../../../lib/core/observability/index.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A log at `path` holding one billed turn under the id `turn`. */
function logAt(path: string, turn: string): string {
	const usage = { input: 1, output: 1, cost: { total: 0.1 } };
	const message = { role: "assistant", model: "a-model", usage, content: [] };
	const at = "2026-12-16T06:00:00.000Z";
	writeFileSync(
		path,
		`${JSON.stringify({ id: turn, type: "message", timestamp: at, message })}\n`,
	);
	return path;
}

/** What a pass over the store at `sessions` read into a ledger beside it. */
async function passOver(root: string, sessions: string) {
	const store = await openTurnStore(join(root, "ledger.db"));
	try {
		return await indexSessionLogs(store, join(root, "marks.json"), sessions);
	} finally {
		await store.close();
	}
}

describe("the logs the spend ledger reads from pi's store", () => {
	it("reads a log lying directly in the store beside those in its folders", async () => {
		const root = folder(made, "ledger");
		const sessions = join(root, "sessions");
		mkdirSync(join(sessions, "--home-app--"), { recursive: true });
		logAt(join(sessions, "--home-app--", "one.jsonl"), "in-a-folder");
		logAt(join(sessions, "2026-12-16_two.jsonl"), "at-the-top");
		writeFileSync(join(sessions, "notes.txt"), "no log");
		writeFileSync(join(sessions, "--home-app--", "notes.txt"), "no log");

		const outcome = await passOver(root, sessions);

		expect([outcome.files, outcome.scanned, outcome.inserted]).toEqual([
			2, 2, 2,
		]);
		// Each is booked under its own file's name, which names its session.
		expect((outcome.readWhole ?? []).map(({ log }) => log).sort()).toEqual([
			"2026-12-16_two.jsonl",
			"one.jsonl",
		]);
	});

	it("passes by a log at the top behind a link, and reads a folder through one", async () => {
		const root = folder(made, "ledger");
		const sessions = join(root, "sessions");
		mkdirSync(join(root, "elsewhere"), { recursive: true });
		mkdirSync(sessions);
		const log = logAt(join(root, "elsewhere", "one.jsonl"), "in-a-folder");
		symlinkSync(log, join(sessions, "linked.jsonl"));
		symlinkSync(join(root, "elsewhere"), join(sessions, "--linked--"));

		const outcome = await passOver(root, sessions);

		expect((outcome.readWhole ?? []).map(({ log }) => log)).toEqual([
			"one.jsonl",
		]);
	});

	it("fails a pass over a store that stands and can't be listed, and lists none of it since", async () => {
		const root = folder(made, "ledger");
		const sessions = join(root, "sessions");
		writeFileSync(sessions, "no folder");

		await expect(passOver(root, sessions)).rejects.toThrow(/ENOTDIR/);
		expect(logsSince(sessions, 0)).toEqual([]);
	});

	it("reads a folder as a folder though it is named as a log", async () => {
		const root = folder(made, "ledger");
		const sessions = join(root, "sessions");
		mkdirSync(join(sessions, "named.jsonl"), { recursive: true });
		logAt(join(sessions, "named.jsonl", "one.jsonl"), "in-a-folder");

		const outcome = await passOver(root, sessions);

		expect([outcome.files, outcome.inserted]).toEqual([1, 1]);
	});

	it("lists a log written to since, lying directly in the store or in a folder", () => {
		const sessions = folder(made, "sessions");
		mkdirSync(join(sessions, "--home-app--"));
		const inside = logAt(join(sessions, "--home-app--", "one.jsonl"), "a");
		const top = logAt(join(sessions, "2026-12-16_two.jsonl"), "b");
		const old = logAt(join(sessions, "2026-11-01_old.jsonl"), "c");
		const since = Date.parse("2026-12-16T00:00:00.000Z");
		const at = (path: string, ms: number) =>
			utimesSync(path, new Date(ms), new Date(ms));
		at(inside, since);
		at(top, since + 1000);
		at(old, since - 1000);

		expect(logsSince(sessions, since).sort()).toEqual([inside, top].sort());
	});
});
