/**
 * What a ledger sheds: tool calls, inner calls and dropped calls' marks
 * past thirty days, leaving how many of each tool a day held, and turns
 * past sixty days, rolled to a row a day, session, model and kind with
 * their cost summed. It is shed whole or not at all, into a new
 * file put in the ledger's place; a log read again gives no shed row back, and neither a
 * session, a rolled row nor a day's counts is ever shed.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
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

describe("a shedding into a new file", () => {
	it("reads the same to a session that held the ledger open all along, its kept rows on their rowids", async () => {
		await store.recordCalls([
			callAged("old-1", 40),
			callAged("young-1", 3),
			callAged("old-2", 41),
			callAged("young-2", 2),
		]);
		const rowids = () =>
			readRows<{ digest: string; rowid: number }>(
				path,
				"SELECT digest, rowid FROM tool_calls ORDER BY rowid",
			);
		const before = await rowids();

		await shedLedger(path, { now: NOON });

		expect((await store.queryCalls()).map((c) => c.digest)).toEqual([
			"young-1",
			"young-2",
		]);
		expect(await rowids()).toEqual(
			before.filter((row) => row.digest.startsWith("young")),
		);
		expect(
			existsSync(`${path}.shed`),
			"no new file is left beside the ledger",
		).toBe(false);
	});

	it("takes an old row wherever it stands, behind younger ones too", async () => {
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

		expect((await store.queryCalls()).map((c) => c.digest)).toEqual([
			"young-1",
			"young-2",
			"young-3",
			"young-4",
		]);
		expect(shed.tables.find((t) => t.table === "tool_calls")).toEqual({
			table: "tool_calls",
			shed: 3,
		});
	});

	it("takes nothing where it is told to pause, and the next run takes all", async () => {
		await store.recordCalls([1, 2, 3, 4].map((n) => callAged(`old-${n}`, 40)));
		await store.recordTurns([turnAged("a", 70)]);
		let asked = 0;

		const paused = await shedLedger(path, {
			now: NOON,
			pieceRows: 2,
			pause: () => {
				asked += 1;
				return asked === 2 ? "The apps' memory stalled." : undefined;
			},
		});

		expect(paused).toMatchObject({
			paused: "The apps' memory stalled.",
			tables: [],
		});
		expect((await store.queryCalls()).length).toBe(4);
		expect(await counts()).toEqual([]);
		expect(await store.shedMarks()).toEqual({});
		expect(
			existsSync(`${path}.shed`),
			"the new file it had begun is gone",
		).toBe(false);

		const rest = await shedLedger(path, { now: NOON, pieceRows: 2 });

		expect(rest.paused).toBeUndefined();
		expect(await store.queryCalls()).toEqual([]);
		expect((await turnRows()).map((r) => r.rolled)).toEqual([1]);
	});

	it("leaves the ledger as it was, a writer's row in it, where a row was written under the shedding", async () => {
		await store.recordCalls([1, 2, 3, 4].map((n) => callAged(`old-${n}`, 40)));
		const writer = await openTurnStore(path);
		let asked = 0;

		const shed = await shedLedger(path, {
			now: NOON,
			pause: async () => {
				asked += 1;
				if (asked === 1) await writer.recordCalls([callAged("new", 0)]);
				return undefined;
			},
		});
		await writer.close();

		expect(shed).toMatchObject({
			paused:
				"The ledger was written while its shedding read it, so it is left as it was.",
			tables: [],
		});
		expect((await store.queryCalls()).map((c) => c.digest).sort()).toEqual([
			"new",
			"old-1",
			"old-2",
			"old-3",
			"old-4",
		]);
	});

	it("asks before the ledger changes what is still to be written, and ends there on a reason", async () => {
		await store.recordCalls([callAged("old", 40)]);
		const asked: number[] = [];

		const shed = await shedLedger(path, {
			now: NOON,
			ahead: (bytes) => {
				asked.push(bytes);
				return "Past the cap.";
			},
		});

		expect(shed).toMatchObject({ paused: "Past the cap.", tables: [] });
		expect(asked.length).toBe(1);
		expect(asked[0], "a file of some pages").toBeGreaterThan(8192);
		expect((await store.queryCalls()).map((c) => c.digest)).toEqual(["old"]);
	});

	it("asks through its check of the new file, and once more before the ledger changes", async () => {
		await store.recordCalls([callAged("old", 40), callAged("young", 1)]);
		const indexes = async (at: string): Promise<number> =>
			(
				await readRows<{ made: number }>(
					at,
					"SELECT COUNT(*) AS made FROM sqlite_schema WHERE type = 'index' AND sql IS NOT NULL",
				)
			)[0]?.made ?? 0;
		const every = await indexes(path);
		const made: number[] = [];
		await shedLedger(path, {
			now: NOON,
			pause: async () => {
				made.push(await indexes(`${path}.shed`));
				return undefined;
			},
			ahead: () => "Asked what is ahead.",
		});
		const last = made.length;
		let asked = 0;

		// Four asks find every index made: the one after the last index,
		// two within the check and one after it.
		expect(made.filter((count) => count === every).length).toBe(4);
		// The last three, which the check brought, can each end the run.
		for (const at of [last - 2, last - 1, last]) {
			asked = 0;
			const shed = await shedLedger(path, {
				now: NOON,
				pause: () => (++asked === at ? `Stopped at ${at}.` : undefined),
				ahead: () => "Asked what is ahead.",
			});
			expect(shed.paused).toBe(`Stopped at ${at}.`);
		}
		expect((await store.queryCalls()).map((c) => c.digest).sort()).toEqual([
			"old",
			"young",
		]);
	});

	it("asks the run nothing once it puts the new file in, and says how long the ledger was held", async () => {
		await store.recordCalls([callAged("old", 40), callAged("young", 1)]);
		let putting = false;
		let asked = 0;

		const shed = await shedLedger(path, {
			now: NOON,
			ahead: () => {
				putting = true;
				return undefined;
			},
			pause: () => {
				if (putting) asked += 1;
				return undefined;
			},
		});

		expect(asked).toBe(0);
		expect(shed.paused).toBeUndefined();
		expect(shed.heldMs).toEqual(expect.any(Number));
		expect((await store.queryCalls()).map((c) => c.digest)).toEqual(["young"]);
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

		expect(shed.tables.map((t) => [t.table, t.shed])).toEqual([
			["tool_calls", 1],
			["inner_calls", 0],
			["dropped_calls", 0],
			["turns", 1],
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
