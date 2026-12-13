/**
 * The steps that bring a store forward where several open it at once:
 * a column another opener added first is no failure, and several
 * statements run as one step are seen whole or not at all.
 */

import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Db, openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import {
	addedColumn,
	asOneStep,
	columnsOf,
} from "../../../../lib/core/internal/sqlite/opened-together.ts";

let root: string;
let db: Db;
beforeEach(async () => {
	root = await mkdtemp(join(tmpdir(), "sqlite-together-"));
	db = await openDb(join(root, "store.sqlite"));
	await db.exec("CREATE TABLE said (word TEXT)");
});
afterEach(async () => {
	await db.close();
	await rm(root, { recursive: true, force: true });
});

/** A second connection to the same store. */
function another(): Promise<Db> {
	return openDb(join(root, "store.sqlite"));
}

describe("columnsOf", () => {
	it("names the columns a table has now", async () => {
		await db.exec("ALTER TABLE said ADD COLUMN heard INTEGER");

		expect([...(await columnsOf(db, "said"))]).toEqual(["word", "heard"]);
	});
});

describe("addedColumn", () => {
	it("adds a column the table lacks and says it did", async () => {
		expect(
			await addedColumn(db, "said", "heard", "INTEGER"),
			"whether this opener added the column",
		).toBe(true);

		expect([...(await columnsOf(db, "said"))]).toEqual(["word", "heard"]);
	});

	it("says it added none where another opener added it first", async () => {
		const other = await another();
		await other.exec("ALTER TABLE said ADD COLUMN heard INTEGER");
		await other.close();

		expect(
			await addedColumn(db, "said", "heard", "INTEGER"),
			"whether this opener added the column",
		).toBe(false);
	});

	it("gives the store's refusal where the column is still missing", async () => {
		await expect(
			addedColumn(db, "said", "heard", "INTEGER PRIMARY KEY"),
		).rejects.toThrow(/PRIMARY KEY/);

		expect([...(await columnsOf(db, "said"))]).toEqual(["word"]);
	});

	it("gives the store's refusal for a table that isn't there", async () => {
		await expect(addedColumn(db, "unsaid", "heard", "INTEGER")).rejects.toThrow(
			/no such table/,
		);
	});
});

describe("asOneStep", () => {
	it("runs each statement and ends the step, though a comment ends them", async () => {
		await asOneStep(
			db,
			"INSERT INTO said VALUES ('one');\n-- then\nINSERT INTO said VALUES ('two')\n-- done",
		);

		// Read by another connection: a step left open shows its rows
		// to the connection that ran it and to nobody else.
		const other = await another();
		expect(await other.all("SELECT word FROM said")).toEqual([
			{ word: "one" },
			{ word: "two" },
		]);
		await other.close();
	});

	it("undoes the whole step where one statement fails, and gives its refusal", async () => {
		await expect(
			asOneStep(
				db,
				"INSERT INTO said VALUES ('one'); INSERT INTO unsaid VALUES ('two');",
			),
		).rejects.toThrow(/no such table/);

		expect(await db.all("SELECT word FROM said")).toEqual([]);
	});

	it("leaves the store open to the next step after one failed", async () => {
		await asOneStep(db, "INSERT INTO unsaid VALUES ('two');").catch(
			() => undefined,
		);

		await asOneStep(db, "INSERT INTO said VALUES ('three');");

		expect(await db.all("SELECT word FROM said")).toEqual([{ word: "three" }]);
	});

	it("leaves a transaction its caller began for the caller to end", async () => {
		await db.exec("BEGIN; INSERT INTO said VALUES ('the caller''s')");

		await expect(
			asOneStep(db, "INSERT INTO said VALUES ('the step''s')"),
		).rejects.toThrow(/within a transaction/);
		await db.exec("COMMIT");

		expect(await db.all("SELECT word FROM said")).toEqual([
			{ word: "the caller's" },
		]);
	});

	it("gives the lock's refusal where another holds the file", async () => {
		const other = await another();
		await other.exec("BEGIN IMMEDIATE");

		// This connection waits on no lock, so it is refused at once.
		await expect(
			asOneStep(db, "INSERT INTO said VALUES ('one')"),
		).rejects.toMatchObject({ code: "SQLITE_BUSY" });
		await other.exec("COMMIT");
		await other.close();

		await asOneStep(db, "INSERT INTO said VALUES ('two')");
		expect(await db.all("SELECT word FROM said")).toEqual([{ word: "two" }]);
	});

	it("is run by each of several at once, and none is refused", async () => {
		const openers = await Promise.all(
			Array.from({ length: 8 }, () => another()),
		);
		await Promise.all(
			openers.map((one) => one.exec("PRAGMA busy_timeout = 5000")),
		);
		const step =
			"DROP VIEW IF EXISTS heard; CREATE VIEW heard AS SELECT word FROM said; INSERT INTO said VALUES ('once')";

		const ran = await Promise.allSettled(
			openers.map((one) => asOneStep(one, step)),
		);

		expect(
			ran.flatMap((one) =>
				one.status === "rejected" ? [String(one.reason)] : [],
			),
		).toEqual([]);
		expect(await db.all("SELECT word FROM heard")).toHaveLength(8);
		await Promise.all(openers.map((one) => one.close()));
	});
});
