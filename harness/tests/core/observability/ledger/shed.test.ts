/**
 * What a ledger sheds: tool calls, inner calls and dropped calls' marks
 * past thirty days, leaving how many of each tool a day held, and turns
 * past sixty days, rolled to a row a day, session, model and kind with
 * their cost summed. It is cut in pieces, a writer between them loses
 * nothing, a log read again gives no shed row back, and neither a
 * session, a rolled row nor a day's counts is ever shed.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	openTurnStore,
	shedLedger,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";
import {
	callAged,
	dayOf,
	daysAgo,
	droppedAged,
	innerAged,
	NOON,
	readRows,
	turnAged,
} from "./aged.ts";

let dir: string;
let path: string;
let store: TurnStore;

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "ledger-shed-"));
	path = join(dir, "ledger.db");
	store = await openTurnStore(path);
});

afterEach(async () => {
	await store.close();
	rmSync(dir, { recursive: true, force: true });
});

/** How many of each tool a day held, as a shed left it. */
const counts = () =>
	readRows<{
		day: string;
		source: string;
		name: string;
		calls: number;
		errors: number;
	}>(path, "SELECT * FROM calls_shed ORDER BY day, source, name");

/** The turns' rows as they stand, a rolled one saying how many it sums. */
const turnRows = () =>
	readRows<{ digest: string; rolled: number | null; cost_total: number }>(
		path,
		"SELECT digest, rolled, cost_total FROM turns ORDER BY timestamp, digest",
	);

describe("a ledger's shedding of calls", () => {
	it("takes tool calls past thirty days and leaves how many of each tool the day held", async () => {
		await store.recordCalls([
			callAged("old-1", 40),
			callAged("old-2", 40, { isError: true }),
			callAged("old-3", 40, { name: "read" }),
			callAged("young", 29),
		]);

		const shed = await shedLedger(path, { now: NOON });

		expect((await store.queryCalls()).map((c) => c.digest)).toEqual(["young"]);
		expect(await counts()).toEqual([
			{ day: dayOf(40), source: "tool", name: "bash", calls: 2, errors: 1 },
			{ day: dayOf(40), source: "tool", name: "read", calls: 1, errors: 0 },
		]);
		expect(shed.tables.find((t) => t.table === "tool_calls")).toMatchObject({
			shed: 3,
			pieces: 1,
			whole: true,
		});
		expect(shed.before.calls).toBe(daysAgo(30));
	});

	it("takes inner calls and dropped calls' marks past thirty days", async () => {
		await store.recordInnerCalls([innerAged("in-old", 31), innerAged("in", 2)]);
		await store.recordDropped([
			droppedAged("gone-old", 31),
			droppedAged("gone", 2),
		]);

		await shedLedger(path, { now: NOON });

		expect((await store.queryInnerCalls()).map((c) => c.digest)).toEqual([
			"in",
		]);
		expect((await store.queryDropped()).map((d) => d.callDigest)).toEqual([
			"gone",
		]);
		expect(await counts()).toEqual([
			{
				day: dayOf(31),
				source: "inner",
				name: "chart_search",
				calls: 1,
				errors: 0,
			},
		]);
	});

	it("adds a later run's calls to the day's counts and takes none back", async () => {
		await store.recordCalls([callAged("first", 40)]);
		await shedLedger(path, { now: NOON });
		// Two days on, calls that were young are old, one of them of a
		// day and tool whose count already stands.
		await store.recordCalls([
			callAged("second", 29),
			callAged("third", 29),
			callAged("late", 29, { name: "read" }),
		]);

		await shedLedger(path, { now: NOON + 2 * 86_400_000, pieceRows: 1 });

		expect(await counts()).toEqual([
			{ day: dayOf(40), source: "tool", name: "bash", calls: 1, errors: 0 },
			{ day: dayOf(29), source: "tool", name: "bash", calls: 2, errors: 0 },
			{ day: dayOf(29), source: "tool", name: "read", calls: 1, errors: 0 },
		]);
	});
});

describe("a ledger's rolling of turns", () => {
	it("rolls turns past sixty days to a row a day, session, model and kind, the total as it was", async () => {
		await store.recordTurns([
			turnAged("a", 70, 1),
			turnAged("b", 70, 2),
			turnAged("c", 70, 3),
			turnAged("other-model", 70, 5, { model: "claude-opus-5" }),
			turnAged("kept", 45, 7),
		]);
		const before = await store.total();

		const shed = await shedLedger(path, { now: NOON });

		expect(await store.total()).toEqual(before);
		const rows = await turnRows();
		expect(rows.map((r) => [r.rolled, r.cost_total])).toEqual([
			[3, 6],
			[1, 5],
			[null, 7],
		]);
		expect(shed.tables.find((t) => t.table === "turns")).toMatchObject({
			shed: 4,
			whole: true,
		});
		expect(shed.before.turns).toBe(daysAgo(60));
	});

	it("keeps spend by model, by session and by day as it was", async () => {
		await store.recordSession({
			sessionId: "s1",
			cwd: "/work",
			repo: "kestrel/tools",
			quest: "QEST-1",
			firstSeen: daysAgo(80),
			lastSeen: daysAgo(1),
		});
		await store.recordTurns([
			turnAged("a", 80, 1),
			turnAged("b", 79, 2, { model: "claude-opus-5" }),
			turnAged("c", 79, 4, { sessionId: "s2" }),
			turnAged("d", 3, 8),
		]);
		const before = {
			model: await store.costBy("model"),
			session: await store.costBy("session"),
			day: await store.costBy("day"),
			quest: await store.costBy("quest"),
		};

		await shedLedger(path, { now: NOON });

		expect({
			model: await store.costBy("model"),
			session: await store.costBy("session"),
			day: await store.costBy("day"),
			quest: await store.costBy("quest"),
		}).toEqual(before);
	});

	it("sums a later piece's turns into the row an earlier piece rolled", async () => {
		await store.recordTurns([
			turnAged("a", 70, 1),
			turnAged("b", 70, 2),
			turnAged("c", 70, 4),
		]);

		await shedLedger(path, { now: NOON, pieceRows: 1 });

		const rows = await turnRows();
		expect(rows.map((r) => [r.rolled, r.cost_total])).toEqual([[3, 7]]);
		expect((await store.total()).turns).toBe(3);
	});

	it("leaves a rolled row out of the cycles and the compactions' moments", async () => {
		await store.recordTurns([
			turnAged("squeezed", 70, 1, { kind: "compaction" }),
			turnAged("after", 70, 1),
		]);

		await shedLedger(path, { now: NOON });

		expect(await readRows(path, "SELECT * FROM cycles")).toEqual([]);
		expect(await readRows(path, "SELECT * FROM compaction_moments")).toEqual(
			[],
		);
	});

	it("still counts a rolled day as here against what its session said elsewhere", async () => {
		await store.recordTurns([
			turnAged("far-a", 70, 2, { sessionId: "far-1" }),
			turnAged("far-b", 70, 2, { sessionId: "far-1" }),
		]);
		await store.hearElsewhere(
			[
				{
					sessionId: "far-1",
					day: dayOf(70),
					machine: "tern",
					quest: null,
					model: "claude-fable-5-2",
					turns: 2,
					cost: 4,
					lastAt: daysAgo(69.9),
					since: daysAgo(70.1),
				},
			],
			daysAgo(69),
		);
		const before = await store.elsewhereTotal();

		await shedLedger(path, { now: NOON });

		expect(await store.elsewhereTotal()).toEqual(before);
		expect(before.cost).toBe(0);
	});
});

describe("what a shedding never takes", () => {
	it("keeps every session, rolled row and day's count through a later run", async () => {
		await store.recordSession({
			sessionId: "s1",
			cwd: "/work",
			repo: null,
			quest: null,
			firstSeen: daysAgo(200),
			lastSeen: daysAgo(199),
		});
		await store.recordTurns([turnAged("a", 200, 3)]);
		await store.recordCalls([callAged("call", 200)]);
		await shedLedger(path, { now: NOON });
		const rolled = await turnRows();
		const counted = await counts();

		await shedLedger(path, { now: NOON + 400 * 86_400_000 });

		expect(await turnRows()).toEqual(rolled);
		expect(await counts()).toEqual(counted);
		expect((await store.sessions()).map((s) => s.sessionId)).toEqual(["s1"]);
	});

	it("gives no shed row back when a log is read again", async () => {
		await store.recordTurns([turnAged("a", 70, 3)]);
		await store.recordCalls([callAged("call", 40)]);
		await store.recordInnerCalls([innerAged("in", 40)]);
		await store.recordDropped([droppedAged("gone", 40)]);
		await shedLedger(path, { now: NOON });
		const total = await store.total();

		const turns = await store.recordTurns([turnAged("a", 70, 3)]);
		const calls = await store.recordCalls([callAged("call", 40)]);
		await store.recordInnerCalls([innerAged("in", 40)]);
		await store.recordDropped([droppedAged("gone", 40)]);

		expect([turns.inserted, calls.inserted]).toEqual([0, 0]);
		expect(await store.total()).toEqual(total);
		expect(await store.queryCalls()).toEqual([]);
		expect(await store.queryInnerCalls()).toEqual([]);
		expect(await store.queryDropped()).toEqual([]);
	});
});

describe("a shedding's pieces", () => {
	it("cuts by rows no more than asked, and a session writing between them loses nothing", async () => {
		await store.recordCalls(
			[1, 2, 3, 4, 5, 6].map((n) => callAged(`old-${n}`, 40)),
		);
		const writer = await openTurnStore(path);
		const seen: number[] = [];
		let wrote = 0;

		const shed = await shedLedger(path, {
			now: NOON,
			pieceRows: 2,
			capture: async (_table, rows) => {
				seen.push(rows.length);
				wrote += 1;
				await writer.recordCalls([callAged(`new-${wrote}`, 0)]);
				await writer.recordTurns([turnAged(`turn-${wrote}`, 0)]);
			},
		});
		await writer.close();

		expect(seen).toEqual([2, 2, 2]);
		expect(shed.tables.find((t) => t.table === "tool_calls")).toMatchObject({
			shed: 6,
			pieces: 3,
		});
		expect((await store.queryCalls()).map((c) => c.digest)).toEqual([
			"new-1",
			"new-2",
			"new-3",
		]);
		expect((await store.total()).turns).toBe(3);
	});

	it("hands each piece's rows over before it takes them", async () => {
		await store.recordCalls([callAged("old", 40)]);
		const held: unknown[] = [];

		await shedLedger(path, {
			now: NOON,
			capture: async (table, rows) => {
				held.push(table, rows[0]?.digest, (await store.queryCalls()).length);
			},
		});

		expect(held).toEqual(["tool_calls", "old", 1]);
	});

	it("keeps the rows of a piece it could not hand over", async () => {
		await store.recordCalls([callAged("old", 40)]);

		await expect(
			shedLedger(path, {
				now: NOON,
				capture: () => {
					throw new Error("The disk is full.");
				},
			}),
		).rejects.toThrow("The disk is full.");

		expect((await store.queryCalls()).map((c) => c.digest)).toEqual(["old"]);
		expect(await counts()).toEqual([]);
	});

	it("pauses at a piece's end when told, and the next run takes the rest", async () => {
		await store.recordCalls([1, 2, 3, 4].map((n) => callAged(`old-${n}`, 40)));
		await store.recordTurns([turnAged("a", 70)]);

		const paused = await shedLedger(path, {
			now: NOON,
			pieceRows: 2,
			pause: () => "The apps' memory stalled.",
		});

		expect(paused.paused).toBe("The apps' memory stalled.");
		expect(paused.tables).toEqual([
			expect.objectContaining({
				table: "tool_calls",
				shed: 2,
				pieces: 1,
				whole: false,
			}),
		]);
		expect((await store.queryCalls()).length).toBe(2);

		const rest = await shedLedger(path, { now: NOON, pieceRows: 2 });

		expect(rest.paused).toBeUndefined();
		expect(await store.queryCalls()).toEqual([]);
		expect((await turnRows()).map((r) => r.rolled)).toEqual([1]);
	});

	it("says how long its longest piece held the ledger", async () => {
		await store.recordCalls([callAged("old", 40)]);
		const ticks = [100, 130, 200, 200, 200, 200, 200, 200];

		const shed = await shedLedger(path, {
			now: NOON,
			clock: () => ticks.shift() ?? 300,
		});

		expect(shed.tables.find((t) => t.table === "tool_calls")).toMatchObject({
			longestMs: 30,
			lockMs: 30,
		});
	});

	it("walks past rows out of time's order and stops at rows young enough to keep", async () => {
		await store.recordCalls([
			callAged("old-1", 40),
			callAged("young-1", 3),
			callAged("old-2", 41),
			callAged("young-2", 2),
			callAged("young-3", 1),
			callAged("young-4", 1),
			callAged("behind", 50),
		]);

		const shed = await shedLedger(path, { now: NOON, pieceRows: 2 });

		// The piece that held only young rows ended the walk, so the old
		// row behind it waits until the rows before it are old too.
		expect((await store.queryCalls()).map((c) => c.digest)).toEqual([
			"behind",
			"young-1",
			"young-2",
			"young-3",
			"young-4",
		]);
		expect(shed.tables.find((t) => t.table === "tool_calls")).toMatchObject({
			shed: 2,
			whole: true,
		});
	});
});

describe("what a shedding leaves right at its edges", () => {
	it("leaves a row whose time reads as no day, sheds past it, and lets such a row be written after", async () => {
		await store.recordCalls([
			callAged("undated", 70, { timestamp: "" }),
			callAged("old", 70),
		]);
		await store.recordTurns([
			turnAged("undated", 70, 1, { timestamp: "" }),
			turnAged("old", 70, 2),
		]);

		const shed = await shedLedger(path, { now: NOON });

		expect(shed.tables.map((t) => [t.table, t.shed, t.whole])).toEqual([
			["tool_calls", 1, true],
			["inner_calls", 0, true],
			["dropped_calls", 0, true],
			["turns", 1, true],
		]);
		expect((await store.queryCalls()).map((c) => c.digest)).toEqual([
			"undated",
		]);
		expect((await turnRows()).map((r) => [r.rolled, r.cost_total])).toEqual([
			[null, 1],
			[1, 2],
		]);
		expect(
			await store.recordTurns([
				turnAged("undated-later", 0, 4, { timestamp: "" }),
			]),
		).toMatchObject({ inserted: 1 });
	});

	it("moves no mark where it took nothing, so an old turn it never held is still written", async () => {
		await shedLedger(path, { now: NOON });

		expect(await store.shedMarks()).toEqual({});
		expect(
			await store.recordTurns([turnAged("never-seen", 61, 9)]),
		).toMatchObject({ inserted: 1 });
	});

	it("moves no mark where a piece could not be handed over", async () => {
		await store.recordTurns([turnAged("old", 70)]);

		await expect(
			shedLedger(path, {
				now: NOON,
				capture: () => {
					throw new Error("The disk is full.");
				},
			}),
		).rejects.toThrow("The disk is full.");

		expect(await store.shedMarks()).toEqual({});
	});

	it("keeps how many turns had no cost", async () => {
		await store.recordTurns([
			turnAged("free", 70, 0, { cost: null }),
			turnAged("paid", 70, 1),
		]);
		const before = await store.total();

		await shedLedger(path, { now: NOON });

		expect(await store.total()).toEqual(before);
		expect(before.unmetered).toBe(1);
	});

	it("reads a rolled day as the day its turns had on a clock twelve hours east", async () => {
		const zone = process.env.TZ;
		process.env.TZ = "NZST-12";
		try {
			await store.recordTurns([turnAged("a", 70, 1), turnAged("b", 3, 2)]);
			const before = await store.costBy("day");

			await shedLedger(path, { now: NOON });

			expect(await store.costBy("day")).toEqual(before);
			expect(before.map((slice) => slice.key)).toEqual([
				"2026-12-14",
				"2026-10-08",
			]);
		} finally {
			if (zone === undefined) delete process.env.TZ;
			else process.env.TZ = zone;
		}
	});

	it("reads no rolled row as the turn after a compaction it kept", async () => {
		const at = (hour: string) => `2026-10-17T${hour}:00:00.000Z`;
		await store.recordTurns([
			turnAged("early", 0, 1, { timestamp: at("04") }),
			turnAged("earlier", 0, 1, { timestamp: at("05") }),
			turnAged("squeezed", 0, 1, {
				timestamp: at("07"),
				kind: "compaction",
				droppedBefore: 1000,
			}),
			turnAged("after", 0, 1, { timestamp: at("13") }),
		]);
		const moments = () =>
			readRows(path, "SELECT digest, next_at FROM compaction_moments");
		const before = {
			moments: await moments(),
			payback: await store.paybackReplay(),
		};

		// Six hours before noon: the two early turns are old, the rest kept.
		await shedLedger(path, { now: NOON - 6 * 3_600_000 });

		expect({
			moments: await moments(),
			payback: await store.paybackReplay(),
		}).toEqual(before);
		expect(before.moments).toEqual([{ digest: "squeezed", next_at: at("13") }]);
	});
});
