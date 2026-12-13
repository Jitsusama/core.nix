/**
 * A ledger opened by several at once. Every session on a machine opens
 * the one ledger, and on its first day, or the first day of a release
 * that adds a column, several bring the same file forward together.
 * Each must end with a ledger: of eight that opened a fresh one at
 * once, most were refused with "duplicate column name" (12 December
 * 2026, 874 of 1,200).
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import { openTurnStore } from "../../../../lib/core/observability/ledger/index.ts";

/** How many open the ledger together, and how many times over. */
const OPENERS = 8;
const TIMES = 10;

/**
 * Long enough for every opener to wait its whole five seconds on a
 * lock and still be told so by the case, not by a limit that hides who
 * was refused.
 */
const UNHURRIED = { timeout: 60_000 };

const folders: string[] = [];
afterEach(() => {
	for (const folder of folders.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/** A path no ledger stands at yet. */
function fresh(): string {
	const folder = mkdtempSync(join(tmpdir(), "ledger-opened-"));
	folders.push(folder);
	return join(folder, "ledger.db");
}

/** Open the ledger at `path` for each of several at once; who was refused. */
async function openedTogether(path: string): Promise<string[]> {
	const opened = await Promise.allSettled(
		Array.from({ length: OPENERS }, () => openTurnStore(path)),
	);
	const refused: string[] = [];
	for (const one of opened) {
		if (one.status === "rejected") refused.push(String(one.reason));
		else await one.value.close();
	}
	return refused;
}

describe("a ledger that can't be brought forward", () => {
	it("is closed again, holding nothing of the file", async () => {
		const path = fresh();
		const other = await openDb(path);
		await other.exec("CREATE TABLE misses (word TEXT)");
		await other.close();

		await expect(openTurnStore(path)).rejects.toThrow(/DROP TABLE/);

		// The last connection to close takes the log's shared memory with
		// it: one left open keeps it, and any lock it held.
		expect(existsSync(`${path}-shm`), "its shared memory stands").toBe(false);
	});
});

describe("a ledger opened by several at once", () => {
	it("opens for each where none stood, with its views", UNHURRIED, async () => {
		const refused: string[] = [];
		const paths = Array.from({ length: TIMES }, fresh);

		for (const path of paths) refused.push(...(await openedTogether(path)));

		expect(refused).toEqual([]);
		for (const path of paths) {
			const db = await openDb(path, { readOnly: true });
			expect(await db.all("SELECT * FROM turn_facts")).toEqual([]);
			await db.close();
		}
	});

	it(
		"answers one reading its views while others open it",
		UNHURRIED,
		async () => {
			const path = fresh();
			await (await openTurnStore(path)).close();
			const reader = await openDb(path, { readOnly: true });
			const refused: string[] = [];
			let opening = true;
			const reading = (async () => {
				while (opening) {
					await reader
						.all("SELECT * FROM misses")
						.catch((error) => refused.push(String(error)));
				}
			})();

			for (let nth = 0; nth < TIMES; nth += 1) {
				refused.push(...(await openedTogether(path)));
			}
			opening = false;
			await reading;

			expect(refused).toEqual([]);
			await reader.close();
		},
	);

	it(
		"opens for each where one stands, making its views again",
		UNHURRIED,
		async () => {
			const path = fresh();
			await (await openTurnStore(path)).close();
			const refused: string[] = [];

			for (let nth = 0; nth < TIMES; nth += 1) {
				refused.push(...(await openedTogether(path)));
			}

			expect(refused).toEqual([]);
			const db = await openDb(path, { readOnly: true });
			expect(await db.all("SELECT * FROM turn_facts")).toEqual([]);
			await db.close();
		},
	);
});
