/**
 * The one change of a ledger's shape: its sessions kept as numbers, a
 * dropped call's mark on its call's row and the serving account as a
 * number, written into a new file put in the ledger's place, and the
 * same road back. Every report reads as it did, a store writes either
 * shape, a harness that writes the first shape is refused with a
 * sentence, and a shape no harness here knows is refused unread.
 */

import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import {
	numberLedger,
	openLedgerReader,
	openTurnStore,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";
import { WRITES_FIRST } from "../../../../lib/core/observability/ledger/numbered.ts";
import {
	callAged,
	daysAgo,
	droppedAged,
	innerAged,
	readRows,
	turnAged,
} from "./aged.ts";
import { read, rowsOf } from "./reads.ts";

let dir: string;
let path: string;
let store: TurnStore;

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "ledger-number-"));
	path = join(dir, "ledger.db");
	store = await openTurnStore(path);
});

afterEach(async () => {
	await store.close();
	rmSync(dir, { recursive: true, force: true });
});

/** A turn's facts, none known but the account that served it. */
const served = (servedAccount: string) => ({
	facts: {
		precededBy: null,
		reloaded: null,
		gapMs: null,
		newTokens: null,
		stopReason: null,
		thinkingChars: null,
		textChars: null,
		runId: null,
		runTurn: null,
		servedAccount,
	},
});

/** A session's row as a log gives it. */
const session = (sessionId: string) => ({
	sessionId,
	cwd: `/work/${sessionId}`,
	repo: "kestrel",
	quest: "QEST-1",
	firstSeen: daysAgo(3),
	lastSeen: daysAgo(1),
});

/**
 * Rows of every kind, in two sessions, one mark's call not held; one
 * session started under a role and one under none.
 */
async function fill(into: TurnStore): Promise<void> {
	await into.recordSession(session("s1"));
	await into.recordSession(session("s2"));
	await into.recordRoles(
		new Map([
			["s1", "find"],
			["s2", null],
		]),
	);
	await into.recordTurns([
		turnAged("t1", 3, 1, served("acct-a")),
		turnAged("t2", 2, 2, { sessionId: "s2", ...served("acct-b") }),
		turnAged("t3", 1, 4),
	]);
	await into.recordCalls([
		callAged("c1", 3),
		callAged("c2", 2, { sessionId: "s2" }),
		callAged("c3", 1),
	]);
	await into.recordInnerCalls([innerAged("i1", 2)]);
	await into.recordDropped([droppedAged("c1", 1), droppedAged("gone", 1)]);
	await into.recordDeclarations([
		{
			sessionId: "s1",
			entryId: "e1",
			seq: 0,
			timestamp: daysAgo(1),
			tool: "bash",
			change: "added",
			chars: 10,
		},
	]);
}

/** Rows a ledger is given after it was numbered, a session and an account it has not met among them. */
async function more(into: TurnStore): Promise<void> {
	await into.recordTurns([
		turnAged("t4", 0, 8, { sessionId: "s3", ...served("acct-c") }),
		turnAged("t5", 0, 16, served("acct-a")),
		// Held already, and now with a fact it lacked.
		turnAged("t3", 1, 4, served("acct-b")),
	]);
	await into.recordCalls([callAged("c4", 0, { sessionId: "s3" })]);
	await into.recordInnerCalls([innerAged("i2", 0)]);
	await into.recordDropped([
		droppedAged("c3", 0),
		droppedAged("gone-too", 0),
		// Marked already: a call has one mark.
		droppedAged("c1", 0),
	]);
}

const rows = () => rowsOf(path);

/** What the ledger holds under a name: a table or a view. */
async function kindOf(name: string): Promise<string | undefined> {
	const [made] = await readRows<{ type: string }>(
		path,
		`SELECT type FROM sqlite_master WHERE name = '${name}'`,
	);
	return made?.type;
}

const shape = async (): Promise<number | undefined> =>
	(await readRows<{ user_version: number }>(path, "PRAGMA user_version"))[0]
		?.user_version;

describe("numbering a ledger's sessions", () => {
	it("leaves every sum and every row a report reads as it was", async () => {
		await fill(store);
		const before = await read(store);
		const rowsBefore = await rows();

		const numbered = await numberLedger(path);

		expect(numbered).toMatchObject({
			shape: 1,
			rows: { turns: 3, tool_calls: 3, inner_calls: 1, dropped_calls: 2 },
		});
		expect(numbered.paused).toBeUndefined();
		expect(await read(store)).toEqual(before);
		expect(await rows()).toEqual(rowsBefore);
	});

	it("keeps a session's id once, a number in each row, and a mark on its call", async () => {
		await fill(store);

		await numberLedger(path);

		expect(await shape()).toBe(1);
		expect(await kindOf("turns")).toBe("view");
		expect(await kindOf("dropped_calls")).toBe("view");
		expect(
			await readRows(
				path,
				"SELECT digest, typeof(session) AS session, typeof(account) AS account FROM turn_rows ORDER BY digest",
			),
		).toEqual([
			{ digest: "t1", session: "integer", account: "integer" },
			{ digest: "t2", session: "integer", account: "integer" },
			{ digest: "t3", session: "integer", account: "null" },
		]);
		expect(
			await readRows(
				path,
				"SELECT digest FROM tool_call_rows WHERE dropped_at_entry_id IS NOT NULL",
			),
		).toEqual([{ digest: "c1" }]);
		expect(await readRows(path, "SELECT digest FROM dropped_rows")).toEqual([
			{ digest: "gone" },
		]);
	});

	it("gives a row a session's row where it names a session the ledger had none for", async () => {
		await store.recordTurns([turnAged("t1", 1, 1, { sessionId: "unmet" })]);

		await numberLedger(path);

		expect(await store.sessions()).toEqual([
			{
				sessionId: "unmet",
				cwd: null,
				repo: null,
				quest: null,
				firstSeen: null,
				lastSeen: null,
			},
		]);
		expect(await store.costBy("session")).toMatchObject([{ key: "unmet" }]);
	});

	it("says when a session was seen once its log gives a row made for want of one", async () => {
		await store.recordTurns([turnAged("t1", 1, 1, { sessionId: "unmet" })]);
		await numberLedger(path);

		await store.recordSession(session("unmet"));

		expect(await store.sessions()).toEqual([session("unmet")]);
	});

	it("makes the turns' old name again where an opening left the ledger without it", async () => {
		await fill(store);
		await numberLedger(path);
		const raw = await openDb(path);
		await raw.exec("DROP VIEW turn_facts; DROP VIEW turns");
		await raw.close();

		const opened = await openTurnStore(path);
		await opened.close();

		expect(
			await readRows(path, "SELECT session_id FROM turns WHERE digest = 't1'"),
		).toEqual([{ session_id: "s1" }]);
		const raw2 = await openDb(path);
		await expect(
			raw2.exec("UPDATE turns SET quest = 'q' WHERE digest = 't1'"),
		).rejects.toThrow(/keeps its sessions as numbers/);
		await raw2.close();
	});

	it("is written after it as a ledger never numbered is, by a store that held it open and by one opened since", async () => {
		const twinPath = join(dir, "twin.db");
		const twin = await openTurnStore(twinPath);
		await fill(store);
		await fill(twin);

		await numberLedger(path);
		await more(store);
		await more(twin);
		const since = await openTurnStore(path);
		await since.recordTurns([turnAged("t6", 0, 32)]);
		await twin.recordTurns([turnAged("t6", 0, 32)]);

		const wanted = await read(twin);
		await twin.close();
		expect(await read(store)).toEqual(wanted);
		expect(await read(since)).toEqual(wanted);
		await since.close();
		expect(
			await readRows(
				path,
				"SELECT digest, served_account FROM turns WHERE digest IN ('t3', 't4')",
			),
		).toEqual([
			{ digest: "t3", served_account: "acct-b" },
			{ digest: "t4", served_account: "acct-c" },
		]);
	});

	it("gives a numbered ledger a fact a turn gained since, when it is opened", async () => {
		await fill(store);
		await numberLedger(path);
		const raw = await openDb(path);
		const views = await raw.all<{ name: string }>(
			"SELECT name FROM sqlite_master WHERE type = 'view' AND name NOT LIKE '%calls'",
		);
		for (const { name } of views) await raw.exec(`DROP VIEW ${name}`);
		await raw.exec("ALTER TABLE turn_rows DROP COLUMN document");
		await raw.close();

		const opened = await openTurnStore(path);
		await opened.close();

		expect(
			await readRows(
				path,
				"SELECT session_id, document FROM turns WHERE digest = 't1'",
			),
		).toEqual([{ session_id: "s1", document: null }]);
	});
});

describe("a numbered ledger met by a harness that does not write it", () => {
	const OLD_WRITES = [
		"INSERT OR IGNORE INTO turns (digest, entry_id, session_id, timestamp, kind, model, tokens_input, tokens_output, tokens_cache_read, tokens_cache_write, tokens_total, cache_write_1h) VALUES ('x', 'e', 's1', 't', 'assistant', 'm', 0, 0, 0, 0, 0, 0)",
		"UPDATE turns SET quest = COALESCE(quest, 'q') WHERE digest = 't1'",
		"INSERT OR IGNORE INTO tool_calls (digest, session_id, entry_id, call_id, timestamp, name, args_digest) VALUES ('x', 's1', 'e', 'c', 't', 'bash', 'a')",
		"INSERT OR IGNORE INTO inner_calls (digest, session_id, entry_id, outer_call_id, timestamp, name, via, status) VALUES ('x', 's1', 'e', 'c', 't', 'n', 'v', 'ok')",
		"INSERT OR IGNORE INTO dropped_calls (digest, session_id, dropped_at_entry_id, dropped_at_timestamp) VALUES ('x', 's1', 'e', 't')",
	];

	it.each(OLD_WRITES)(
		"refuses with a sentence a write of the first shape: %s",
		async (write) => {
			await fill(store);
			await numberLedger(path);
			const before = await rows();
			const old = await openDb(path);

			await expect(old.run(write)).rejects.toThrow(WRITES_FIRST);
			await old.close();

			expect(await rows()).toEqual(before);
		},
	);

	it("is not opened, and nothing is made in it, by a harness from before it was numbered", async () => {
		await fill(store);
		await numberLedger(path);
		const before = await readRows(path, "SELECT name FROM sqlite_master");
		const old = await openDb(path);
		const schema = readFileSync(
			new URL(
				"../../../../lib/core/observability/ledger/schema.sql",
				import.meta.url,
			),
			"utf8",
		);

		await expect(old.exec(schema)).rejects.toThrow(/views may not be indexed/);
		await old.close();

		expect(await readRows(path, "SELECT name FROM sqlite_master")).toEqual(
			before,
		);
	});

	it("refuses, unread and unwritten, a shape no harness here knows", async () => {
		await store.close();
		const raw = await openDb(path);
		await raw.exec("PRAGMA user_version = 7");
		await raw.close();
		const refusal =
			"This machine's spend ledger is kept in shape 7 and this session's harness reads up to shape 1, so it is left unread and unwritten: start this session again on the machine's current harness.";

		await expect(openTurnStore(path)).rejects.toThrow(refusal);
		await expect(openLedgerReader(path)).rejects.toThrow(refusal);

		const back = await openDb(path);
		await back.exec("PRAGMA user_version = 0");
		await back.close();
		store = await openTurnStore(path);
	});
});

describe("taking a numbered ledger back", () => {
	it("gives every row back as it was, by its rowid, in the first shape", async () => {
		await fill(store);
		const before = await read(store);
		const rowsBefore = await rows();
		const rowids = () =>
			readRows(path, "SELECT rowid, digest FROM turns ORDER BY rowid");
		const rowidsBefore = await rowids();
		await numberLedger(path);

		const back = await numberLedger(path, { back: true });

		expect(back).toMatchObject({ shape: 0, rows: { turns: 3 } });
		expect(await shape()).toBe(0);
		expect(await kindOf("turns")).toBe("table");
		expect(await kindOf("turn_rows")).toBeUndefined();
		expect(await rows()).toEqual(rowsBefore);
		expect(await rowids()).toEqual(rowidsBefore);
		expect(await read(store)).toEqual(before);
		await more(store);
		expect((await store.total()).turns).toBe(5);
	});

	it("refuses to number a numbered ledger, or to take back one that is not", async () => {
		await fill(store);

		expect(await numberLedger(path, { back: true })).toEqual({
			shape: 0,
			paused:
				"The ledger does not keep its sessions as numbers, so there is nothing to take back and it is left as it was.",
		});
		await numberLedger(path);
		expect(await numberLedger(path)).toEqual({
			shape: 1,
			paused:
				"The ledger already keeps its sessions as numbers, so it is left as it was.",
		});
	});
});

describe("a numbering that ends before the ledger changes", () => {
	it("leaves the ledger as it was, and no file beside it, where it is told to end", async () => {
		await fill(store);
		const before = await rows();

		const numbered = await numberLedger(path, {
			pieceRows: 1,
			pause: () => "The apps' memory stalled.",
		});

		expect(numbered).toEqual({ shape: 0, paused: "The apps' memory stalled." });
		expect(await shape()).toBe(0);
		expect(await rows()).toEqual(before);
		expect(
			existsSync(`${path}.numbered`),
			"the file written anew is removed",
		).toBe(false);
	});

	it("leaves the ledger as it was, a writer's row in it, where a row was written under it", async () => {
		await fill(store);
		const writer = await openTurnStore(path);
		let asked = 0;

		const numbered = await numberLedger(path, {
			pause: async () => {
				asked += 1;
				if (asked === 1) await writer.recordCalls([callAged("new", 0)]);
				return undefined;
			},
		});
		await writer.close();

		expect(numbered).toEqual({
			shape: 0,
			paused:
				"The ledger was written while its rows were read into their new shape, so it is left as it was.",
		});
		expect(await kindOf("turns")).toBe("table");
		expect((await store.queryCalls()).map((c) => c.digest)).toContain("new");
	});

	it("asks before the ledger changes what is still to be written, and ends there on a reason", async () => {
		await fill(store);
		const asked: number[] = [];

		const numbered = await numberLedger(path, {
			ahead: (bytes) => {
				asked.push(bytes);
				return "Past the cap.";
			},
		});

		expect(numbered).toEqual({ shape: 0, paused: "Past the cap." });
		expect(asked).toHaveLength(1);
		expect(asked[0]).toBeGreaterThan(0);
		expect(await shape()).toBe(0);
	});
});
