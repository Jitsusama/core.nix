/**
 * The folder the ledger lies in, kept within a bound by the keeper's
 * pass: a real ledger most of whose file is free pages is shrunk
 * where it lies, and old resource figures go.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { boundFolder } from "../../../extensions/spend-workflow/bound.ts";
import { SHRUNK_NAME } from "../../../extensions/spend-workflow/shrink.ts";
import { openTurnStore } from "../../../lib/core/observability/ledger/index.ts";
import { droppedTable } from "../../core/observability/ledger/mostly-free.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ledger-bound-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Noon on 16 December 2026. */
const NOON = Date.parse("2026-12-16T12:00:00.000Z");
const DAY = 24 * 60 * 60_000;

const never = new AbortController().signal;

/** Give the ledger in the folder a table of about `rows` pages, dropped. */
const dropped = (rows: number): Promise<void> =>
	droppedTable(join(dir, "ledger.db"), rows);

/** A file of resource figures, last written `ago` before noon. */
function figures(name: string, ago: number): void {
	const folder = join(dir, "resources");
	mkdirSync(folder, { recursive: true });
	writeFileSync(join(folder, name), "{}\n");
	const at = new Date(NOON - ago);
	utimesSync(join(folder, name), at, at);
}

describe("the ledger's folder, after a keeper's pass", () => {
	it("holds a ledger shrunk where it lay, and says so beside it", async () => {
		const store = await openTurnStore(join(dir, "ledger.db"));
		await dropped(400);
		const before = statSync(join(dir, "ledger.db")).size;

		await boundFolder(dir, store, never, () => NOON);

		const after = statSync(join(dir, "ledger.db")).size;
		expect(after).toBeLessThan(before / 2);
		expect(
			JSON.parse(readFileSync(join(dir, SHRUNK_NAME), "utf8")),
		).toMatchObject({
			at: "2026-12-16T12:00:00.000Z",
			bytes: { ledger: [before, after] },
			truncated: true,
		});
		expect((await store.pages()).free).toBe(0);
		await store.close();
	});

	it("leaves a ledger with nothing to give back, and writes no line", async () => {
		const store = await openTurnStore(join(dir, "ledger.db"));

		await boundFolder(dir, store, never, () => NOON);

		expect(readdirSync(dir)).not.toContain(SHRUNK_NAME);
		await store.close();
	});

	it("takes the resource figures no session wrote to in ninety days", async () => {
		const store = await openTurnStore(join(dir, "ledger.db"));
		figures("old.jsonl", 91 * DAY);
		figures("new.jsonl", DAY);

		await boundFolder(dir, store, never, () => NOON);

		expect(readdirSync(join(dir, "resources"))).toEqual(["new.jsonl"]);
		await store.close();
	});

	it("does neither once it is told to stop", async () => {
		const store = await openTurnStore(join(dir, "ledger.db"));
		await dropped(400);
		figures("old.jsonl", 91 * DAY);
		const before = statSync(join(dir, "ledger.db")).size;
		const stop = new AbortController();
		stop.abort();

		await boundFolder(dir, store, stop.signal, () => NOON);

		expect(statSync(join(dir, "ledger.db")).size).toBe(before);
		expect(readdirSync(join(dir, "resources"))).toEqual(["old.jsonl"]);
		await store.close();
	});
});
