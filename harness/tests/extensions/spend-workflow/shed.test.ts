/**
 * The ledger's shedding as one run settles it: not before a first run
 * by hand, only with room on the disk and the keepers' lease, the rows
 * it takes written first to a compressed file that goes thirty days
 * on, and what it did said in one record beside the ledger.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { beforeEach, describe, expect, it } from "vitest";
import { claimLease } from "../../../extensions/spend-workflow/keeper.ts";
import {
	CAPTURES_FOLDER,
	SHED_NAME,
	settleShed,
	sweepCaptures,
} from "../../../extensions/spend-workflow/shed.ts";
import {
	SHRINK_HELD_NAME,
	settleShrink,
} from "../../../extensions/spend-workflow/shrink.ts";
import { openTurnStore } from "../../../lib/core/observability/ledger/index.ts";
import {
	callAged,
	NOON,
	turnAged,
} from "../../core/observability/ledger/aged.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("ledger-shed-run-");
let dir: string;

beforeEach(() => {
	dir = scratch();
});

const DAY_MS = 86_400_000;

/** A disk with room for any shedding here. */
const ROOMY = (): number => 1024 ** 4;

/** A ledger in `dir` holding `calls` calls forty days old and one turn of seventy. */
async function aged(calls = 3): Promise<void> {
	const store = await openTurnStore(join(dir, "ledger.db"));
	await store.recordCalls(
		Array.from({ length: calls }, (_, n) => callAged(`old-${n}`, 40)),
	);
	await store.recordCalls([callAged("young", 1)]);
	await store.recordTurns([turnAged("turn-old", 70, 2)]);
	await store.close();
}

/** The digests of the calls the ledger holds. */
async function held(): Promise<string[]> {
	const store = await openTurnStore(join(dir, "ledger.db"));
	try {
		return (await store.queryCalls()).map((c) => c.digest);
	} finally {
		await store.close();
	}
}

/** The record a run left beside the ledger. */
const record = (): Record<string, unknown> =>
	JSON.parse(readFileSync(join(dir, SHED_NAME), "utf8"));

/** Every row the captures hold, whichever file. */
function captured(): { table: string; digest: string }[] {
	const folder = join(dir, CAPTURES_FOLDER);
	return readdirSync(folder).flatMap((name) =>
		gunzipSync(readFileSync(join(folder, name)))
			.toString("utf8")
			.trim()
			.split("\n")
			.map((line) => JSON.parse(line)),
	);
}

const run = (over: Parameters<typeof settleShed>[1] = {}) =>
	settleShed(dir, { now: () => NOON, room: ROOMY, ...over });

describe("the ledger's shedding, settled", () => {
	it("does nothing where no ledger stands", async () => {
		expect(await run({ byHand: true })).toEqual({ kind: "none" });
		expect(existsSync(join(dir, SHED_NAME)), "no record is left").toBe(false);
	});

	it("takes nothing by itself before a first run by hand left its record", async () => {
		await aged();

		expect(await run()).toEqual({ kind: "none" });

		expect(await held()).toEqual(["old-0", "old-1", "old-2", "young"]);
	});

	it("sheds by hand, the rows it took written to a compressed file first", async () => {
		await aged();

		const settled = await run({ byHand: true });

		expect(settled.kind).toBe("shed");
		expect(await held()).toEqual(["young"]);
		expect(
			captured()
				.map((row) => `${row.table} ${row.digest}`)
				.sort(),
		).toEqual([
			"tool_calls old-0",
			"tool_calls old-1",
			"tool_calls old-2",
			"turns turn-old",
		]);
	});

	it("says what it did in one record beside the ledger", async () => {
		await aged();

		await run({ byHand: true });

		const said = record();
		expect(said).toMatchObject({
			at: new Date(NOON).toISOString(),
			before: {
				calls: new Date(NOON - 30 * DAY_MS).toISOString(),
				turns: new Date(NOON - 60 * DAY_MS).toISOString(),
			},
			whole: true,
		});
		expect(said.tables).toEqual([
			expect.objectContaining({ table: "tool_calls", shed: 3, pieces: 1 }),
			expect.objectContaining({ table: "inner_calls", shed: 0 }),
			expect.objectContaining({ table: "dropped_calls", shed: 0 }),
			expect.objectContaining({ table: "turns", shed: 1, pieces: 1 }),
		]);
		const capture = said.capture as { file: string; bytes: number };
		expect(lstatSync(join(dir, CAPTURES_FOLDER, capture.file)).size).toBe(
			capture.bytes,
		);
		expect(said.bytes).toMatchObject({
			ledger: [expect.any(Number), expect.any(Number)],
			wal: [expect.any(Number), expect.any(Number)],
		});
	});

	it("goes by itself once a first run's record stands", async () => {
		await aged();
		writeFileSync(join(dir, SHED_NAME), '{"tables":[]}\n');

		const settled = await run();

		expect(settled.kind).toBe("shed");
		expect(await held()).toEqual(["young"]);
	});

	it("writes no capture where nothing was old enough to take", async () => {
		const store = await openTurnStore(join(dir, "ledger.db"));
		await store.recordCalls([callAged("young", 1)]);
		await store.close();

		await run({ byHand: true });

		expect(
			existsSync(join(dir, CAPTURES_FOLDER)),
			"no capture folder is made",
		).toBe(false);
		expect(record().capture).toBeUndefined();
	});

	it("refuses without room for its work, saying the figure", async () => {
		await aged();

		const settled = await run({ byHand: true, room: () => 10 });

		expect(settled).toEqual({
			kind: "refused",
			why: expect.stringMatching(
				/^A shedding needs \d+ bytes free beside the ledger, and 10 are\.$/,
			),
		});
		expect(record().refused).toBe((settled as { why: string }).why);
		expect(await held()).toEqual(["old-0", "old-1", "old-2", "young"]);
	});

	it("keeps its gate shut after a run by hand that was refused", async () => {
		await aged();
		await run({ byHand: true, room: () => 10 });

		expect(await run()).toEqual({ kind: "none" });
		expect(await held()).toEqual(["old-0", "old-1", "old-2", "young"]);
	});

	it("says a run that failed in its record, and opens no gate by it", async () => {
		await aged();
		// A file where the captures' folder goes: no piece can be handed over.
		writeFileSync(join(dir, CAPTURES_FOLDER), "in the way");

		await expect(run({ byHand: true })).rejects.toThrow();

		expect(record().failed).toEqual({
			at: new Date(NOON).toISOString(),
			why: expect.any(String),
		});
		expect(await run()).toEqual({ kind: "none" });
		expect(await held()).toEqual(["old-0", "old-1", "old-2", "young"]);
	});

	it("keeps an earlier run's record beside a later failure", async () => {
		await aged();
		await run({ byHand: true });
		const first = record();
		const store = await openTurnStore(join(dir, "ledger.db"));
		await store.recordCalls([callAged("old-by-then", 15)]);
		await store.close();
		const later = NOON + 20 * DAY_MS;

		await expect(
			run({
				now: () => later,
				pause: () => {
					throw new Error("The stops could not be read.");
				},
			}),
		).rejects.toThrow("The stops could not be read.");

		expect(record()).toEqual({
			...first,
			failed: {
				at: new Date(later).toISOString(),
				why: "The stops could not be read.",
			},
		});
	});

	it("leaves the ledger to a pass that holds the lease", async () => {
		await aged();
		const release = claimLease(dir);

		const settled = await run({ byHand: true });
		release?.();

		expect(settled).toEqual({ kind: "held" });
		expect(await held()).toEqual(["old-0", "old-1", "old-2", "young"]);
	});

	it("pauses where its machine says to, and says why", async () => {
		await aged(4);

		const settled = await run({
			byHand: true,
			pieceRows: 2,
			pause: () => "The apps' memory stalled 120000 us in a minute.",
		});

		expect(settled.kind).toBe("shed");
		expect(record()).toMatchObject({
			paused: "The apps' memory stalled 120000 us in a minute.",
			whole: false,
		});
		expect((await held()).length).toBe(3);
	});

	it("stops at a piece's end once its time is spent", async () => {
		await aged(4);
		const ticks = [0];

		await run({
			byHand: true,
			pieceRows: 2,
			atMostMs: 500,
			clock: () => ticks.shift() ?? 1000,
		});

		expect(record()).toMatchObject({
			paused: "Its 500 ms were spent; the next run takes the rest.",
			whole: false,
		});
	});

	it("rests while the apps wait on the disk, and goes on once they don't", async () => {
		await aged(4);
		const waits: (string | undefined)[] = [
			"The disk waits.",
			"The disk waits.",
		];
		const rested: number[] = [];

		await run({
			byHand: true,
			pieceRows: 2,
			waits: () => waits.shift(),
			rest: async (ms: number) => {
				rested.push(ms);
			},
		});

		expect(rested).toEqual([1000, 1000]);
		expect(record()).toMatchObject({
			whole: true,
			rests: { count: 2, ms: 2000 },
		});
		expect(await held()).toEqual(["young"]);
	});

	it("ends the run where a rest at its longest still reads past the bar", async () => {
		await aged(4);
		const why =
			"The apps' disk wait reads 5%, past twice the 1% before the run.";

		await run({
			byHand: true,
			pieceRows: 2,
			waits: () => why,
			rest: async () => undefined,
		});

		expect(record()).toMatchObject({
			paused: `${why} A minute of rests left it there.`,
			whole: false,
			rests: { count: 60, ms: 60_000 },
		});
		expect((await held()).length).toBe(3);
	});

	it("ends for its minutes while it rests, and says the rests it took", async () => {
		await aged(4);
		let at = 0;

		await run({
			byHand: true,
			pieceRows: 2,
			atMostMs: 3000,
			clock: () => at,
			waits: () => "The disk waits.",
			rest: async (ms: number) => {
				at += ms;
			},
		});

		expect(record()).toMatchObject({
			paused: "Its 3000 ms were spent; the next run takes the rest.",
			whole: false,
			rests: { count: 4, ms: 4000 },
		});
	});

	it("says no rests of a run that took none", async () => {
		await aged(4);

		await run({ byHand: true, pieceRows: 2 });

		expect(record()).not.toHaveProperty("rests");
	});

	it("shrinks the ledger once at a whole shedding's end when asked", async () => {
		await aged(4000);
		const before = lstatSync(join(dir, "ledger.db")).size;

		await run({ byHand: true, shrink: true });

		const said = record() as { shrink?: { ms: number } };
		expect(said.shrink?.ms).toEqual(expect.any(Number));
		expect(lstatSync(join(dir, "ledger.db")).size).toBeLessThan(before / 2);
	});

	it("holds back the keeper's own shrink where one cost the apps more than its bar", async () => {
		await aged(10);
		const stalled = [0, 25_000];

		await run({
			byHand: true,
			shrink: true,
			appsStallUs: () => stalled.shift() ?? 25_000,
		});

		expect(record()).toMatchObject({ shrink: { appsStallUs: 25_000 } });
		expect(
			existsSync(join(dir, SHRINK_HELD_NAME)),
			"the file that holds the keeper's shrink back stands",
		).toBe(true);
		const ledger = {
			pages: async () => ({ pages: 100, free: 90, pageBytes: 4096 }),
			shrink: async () => {
				throw new Error("A held shrink ran.");
			},
		};
		expect(await settleShrink(dir, ledger, { room: ROOMY })).toEqual({
			kind: "none",
		});
	});

	it("says when the ledger keeps more than its bound with all shed", async () => {
		await aged();

		await run({ byHand: true, boundBytes: 1000 });

		expect(record().overBound).toEqual(expect.any(Number));
	});

	it("says nothing of a bound the ledger is under", async () => {
		await aged();

		await run({ byHand: true });

		expect(record().overBound).toBeUndefined();
	});
});

describe("a shedding's captures", () => {
	it("go thirty days after they were written, and nothing else in the folder does", () => {
		const folder = join(dir, CAPTURES_FOLDER);
		mkdirSync(folder);
		const old = join(folder, "20261101T060700Z.jsonl.gz");
		const young = join(folder, "20261201T060700Z.jsonl.gz");
		const other = join(folder, "notes.txt");
		for (const file of [old, young, other]) writeFileSync(file, "x");
		const past = (NOON - 31 * DAY_MS) / 1000;
		utimesSync(old, past, past);
		utimesSync(other, past, past);
		const recent = (NOON - 29 * DAY_MS) / 1000;
		utimesSync(young, recent, recent);

		expect(sweepCaptures(folder, NOON)).toEqual({ files: 1, bytes: 1 });

		expect(readdirSync(folder).sort()).toEqual([
			"20261201T060700Z.jsonl.gz",
			"notes.txt",
		]);
	});

	it("are swept by a run that sheds nothing", async () => {
		const folder = join(dir, CAPTURES_FOLDER);
		mkdirSync(folder);
		const old = join(folder, "20261101T060700Z.jsonl.gz");
		writeFileSync(old, "x");
		const past = (NOON - 31 * DAY_MS) / 1000;
		utimesSync(old, past, past);

		await run();

		expect(existsSync(old), "the old capture is gone").toBe(false);
	});
});
