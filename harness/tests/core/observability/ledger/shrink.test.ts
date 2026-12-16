/**
 * A ledger whose rows went leaves its file the size it was: what a
 * store says of its free pages, and that a shrink gives them back to
 * the disk, keeps every row, works in the folder it is told and holds
 * the write-ahead log to a bound.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	statSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import {
	openTurnStore,
	SHRINK_STOPPED,
	shrinkLedger,
} from "../../../../lib/core/observability/ledger/index.ts";

let dir: string;
let path: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ledger-shrink-"));
	path = join(dir, "ledger.db");
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A file's bytes, or nought where it isn't there. */
const bytes = (file: string): number =>
	statSync(file, { throwIfNoEntry: false })?.size ?? 0;

/** One session the ledger holds, for a row to be read back by. */
const SESSION = {
	sessionId: "session-kept",
	cwd: "/work",
	repo: "kestrel/tools",
	quest: null,
	firstSeen: "2026-12-01T00:00:00.000Z",
	lastSeen: "2026-12-02T00:00:00.000Z",
};

/**
 * A ledger with one session kept, and `rows` of a table made and then
 * dropped, each about a page, so most of its file is free pages.
 */
async function mostlyFree(rows: number): Promise<void> {
	const store = await openTurnStore(path);
	await store.recordSession(SESSION);
	await store.close();
	const raw = await openDb(path);
	await raw.exec("CREATE TABLE gone (at INTEGER PRIMARY KEY, filler BLOB)");
	await raw.exec("BEGIN");
	for (let at = 0; at < rows; at += 1) {
		await raw.run("INSERT INTO gone VALUES (?, randomblob(3000))", [at]);
	}
	await raw.exec("COMMIT");
	await raw.exec("DROP TABLE gone");
	await raw.close();
}

describe("a ledger's free pages", () => {
	it("are none in a ledger nothing was taken from", async () => {
		const store = await openTurnStore(path);

		const { pages, free, pageBytes } = await store.pages();

		expect(free).toBe(0);
		expect(pages).toBeGreaterThan(0);
		expect(pageBytes).toBeGreaterThanOrEqual(512);
		await store.close();
	});

	it("are counted once a table is dropped, with the file its size", async () => {
		await mostlyFree(400);
		const store = await openTurnStore(path);

		const { pages, free } = await store.pages();

		expect(free).toBeGreaterThan(300);
		expect(free * 2, "over half of the file").toBeGreaterThan(pages);
		await store.close();
	});
});

describe("a shrink of the ledger", () => {
	it("gives the free pages back to the disk and keeps every row", async () => {
		await mostlyFree(400);
		const before = bytes(path);

		const { truncated } = await shrinkLedger(path, { tempDir: dir });

		expect(truncated, "the write-ahead log was emptied").toBe(true);
		expect(bytes(path)).toBeLessThan(before / 2);
		expect(bytes(`${path}-wal`), "the write-ahead log").toBe(0);
		const store = await openTurnStore(path);
		expect((await store.pages()).free).toBe(0);
		expect(await store.sessions()).toEqual([SESSION]);
		await store.close();
	});

	it("runs beside a store that holds the ledger open, which reads on", async () => {
		await mostlyFree(400);
		const store = await openTurnStore(path);
		const before = bytes(path);

		await shrinkLedger(path, { tempDir: dir });

		expect(bytes(path)).toBeLessThan(before / 2);
		expect(await store.sessions()).toEqual([SESSION]);
		await store.close();
	});

	it("works in the folder it is told: one it can't write refuses it, the file as it was", async () => {
		await mostlyFree(400);
		const before = bytes(path);
		const shut = join(dir, "shut");
		mkdirSync(shut);
		chmodSync(shut, 0o500);

		await expect(shrinkLedger(path, { tempDir: shut })).rejects.toThrow();

		expect(bytes(path)).toBe(before);
	});

	it("shrinks nothing once it is told to stop", async () => {
		await mostlyFree(400);
		const before = bytes(path);
		const stop = new AbortController();
		stop.abort();

		await expect(
			shrinkLedger(path, { tempDir: dir, stop: stop.signal }),
		).rejects.toThrow(SHRINK_STOPPED);

		expect(bytes(path)).toBe(before);
	});

	it("fails where another connection holds the write lock past its wait, the file as it was", async () => {
		await mostlyFree(400);
		const before = bytes(path);
		const writer = await openDb(path);
		await writer.exec("BEGIN IMMEDIATE");

		await expect(
			shrinkLedger(path, { tempDir: dir, waitsMs: 50 }),
		).rejects.toThrow(/SQLITE_BUSY/);

		await writer.exec("ROLLBACK");
		await writer.close();
		expect(bytes(path)).toBe(before);
	});
});

describe("a ledger's write-ahead log", () => {
	it("is cut back to its bound when a writer starts it again", async () => {
		const bound = 64 * 1024;
		const store = await openTurnStore(path, { logBytes: bound });
		const raw = await openDb(path);
		// One transaction far past the bound, as a pass over a long log
		// writes, then checkpointed whole so the next write starts the
		// log again from its top.
		await raw.exec("CREATE TABLE heavy (at INTEGER PRIMARY KEY, filler BLOB)");
		await raw.exec("BEGIN");
		for (let at = 0; at < 200; at += 1) {
			await raw.run("INSERT INTO heavy VALUES (?, randomblob(3000))", [at]);
		}
		await raw.exec("COMMIT");
		await raw.exec("PRAGMA wal_checkpoint(RESTART)");
		await raw.close();
		expect(bytes(`${path}-wal`), "before the next write").toBeGreaterThan(
			bound * 4,
		);

		await store.recordSession(SESSION);

		expect(bytes(`${path}-wal`)).toBeLessThanOrEqual(bound);
		await store.close();
	});
});
