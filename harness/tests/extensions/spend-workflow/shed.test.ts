/**
 * The ledger's shedding as one run settles it: under a cap on what the
 * drives may write, only with room on the disk and the keepers' lease,
 * the ledger shed whole or left as it was, and what it did said in one
 * record beside the ledger.
 */

import { existsSync, lstatSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { PUT_IN_NAME } from "../../../extensions/spend-workflow/anew.ts";
import {
	claimLease,
	LEASE_NAME,
} from "../../../extensions/spend-workflow/keeper.ts";
import {
	SHED_NAME,
	settleShed,
} from "../../../extensions/spend-workflow/shed.ts";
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

/** A cap no shedding here comes near. */
const CAP = 1024 ** 3;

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

/** A run under a cap it comes nowhere near, on drives that write nothing else. */
const run = (over: Parameters<typeof settleShed>[1] = {}) =>
	settleShed(dir, {
		now: () => NOON,
		room: ROOMY,
		capBytes: CAP,
		drivesWrote: () => 0,
		drivesNamed: () => ["kestrel0"],
		...over,
	});

/** Every call the ledger of `aged(calls)` held before a run. */
const all = (calls: number): string[] => [
	...Array.from({ length: calls }, (_, n) => `old-${n}`),
	"young",
];

describe("the ledger's shedding, settled", () => {
	it("does nothing where no ledger stands", async () => {
		expect(await run()).toEqual({ kind: "none" });
		expect(existsSync(join(dir, SHED_NAME)), "no record is left").toBe(false);
	});

	it("sheds what is old enough, and says what it did in one record beside the ledger", async () => {
		await aged();

		const settled = await run();

		expect(settled.kind).toBe("shed");
		expect(await held()).toEqual(["young"]);
		const said = record();
		expect(said).toMatchObject({
			at: new Date(NOON).toISOString(),
			before: {
				calls: new Date(NOON - 30 * DAY_MS).toISOString(),
				turns: new Date(NOON - 60 * DAY_MS).toISOString(),
			},
			whole: true,
			drives: { cap: CAP, wrote: 0, counted: ["kestrel0"] },
		});
		expect(said.tables).toEqual([
			{ table: "tool_calls", shed: 3 },
			{ table: "inner_calls", shed: 0 },
			{ table: "dropped_calls", shed: 0 },
			{ table: "turns", shed: 1 },
		]);
		expect(said.bytes).toMatchObject({
			ledger: [expect.any(Number), expect.any(Number)],
			wal: [expect.any(Number), expect.any(Number)],
		});
	});

	it("is refused where it is told no cap, and says so in its record", async () => {
		await aged();

		const settled = await settleShed(dir, { now: () => NOON, room: ROOMY });

		expect(settled).toEqual({
			kind: "refused",
			why: "A shedding is told before it runs how many bytes the drives may write, and this one was not.",
		});
		expect(record().refused).toBe((settled as { why: string }).why);
		expect(await held()).toEqual(all(3));
	});

	it("is refused where the machine doesn't say what its drives write", async () => {
		await aged();

		expect(await run({ drivesWrote: () => undefined })).toEqual({
			kind: "refused",
			why: "This machine doesn't say what its drives write, so a shedding's cap could not hold.",
		});
		expect(await held()).toEqual(all(3));
	});

	it("ends itself once the drives wrote past its cap, the ledger as it was", async () => {
		await aged(4);
		let wrote = 0;

		await run({
			pieceRows: 2,
			capBytes: 1000,
			drivesWrote: () => {
				wrote += 600;
				return wrote;
			},
		});

		expect(record()).toMatchObject({
			paused: "The drives wrote 1200 bytes, past the cap of 1000.",
			whole: false,
			tables: [],
			drives: { cap: 1000 },
		});
		expect(await held()).toEqual(all(4));
	});

	it("ends before the ledger changes where what is left to write would pass its cap", async () => {
		await aged();

		await run({ capBytes: 1000 });

		expect(record()).toMatchObject({
			paused: expect.stringMatching(
				/^Putting the new file in the ledger's place would take the drives to \d+ bytes written, past the cap of 1000\.$/,
			),
			whole: false,
		});
		expect(await held()).toEqual(all(3));
	});

	it("ends itself at whichever ask finds the drives past its cap, an index's too", async () => {
		await aged();
		let asked = 0;

		await run({
			capBytes: 1000,
			drivesWrote: () => {
				asked += 1;
				return asked > 6 ? 5000 : 0;
			},
		});

		expect(record()).toMatchObject({
			paused: "The drives wrote 5000 bytes, past the cap of 1000.",
			whole: false,
			drives: { cap: 1000, wrote: 5000 },
		});
		expect(await held()).toEqual(all(3));
	});

	it("ends itself where the machine stops saying what its drives write", async () => {
		await aged();
		let asked = 0;

		await run({
			drivesWrote: () => {
				asked += 1;
				return asked > 3 ? undefined : 0;
			},
		});

		expect(record()).toMatchObject({
			paused:
				"The machine stopped saying what its drives write, so the run's cap could no longer hold.",
			whole: false,
		});
		expect(await held()).toEqual(all(3));
	});

	it("says of a failure that came after the ledger was shed that it was", async () => {
		await aged();

		await expect(
			run({
				stops: () => {
					throw new Error("The record could not be made.");
				},
			}),
		).rejects.toThrow("The record could not be made.");

		expect(record().failed).toEqual({
			at: new Date(NOON).toISOString(),
			why: "The record could not be made.",
			ledger: "shed",
		});
		expect(await held()).toEqual(["young"]);
	});

	it("refuses without room for its work, saying the figure", async () => {
		await aged();

		const settled = await run({ room: () => 10 });

		expect(settled).toEqual({
			kind: "refused",
			why: expect.stringMatching(
				/^A shedding needs \d+ bytes free beside the ledger, and 10 are\.$/,
			),
		});
		expect(record().refused).toBe((settled as { why: string }).why);
		expect(await held()).toEqual(all(3));
	});

	it("says a run that failed in its record, the ledger as it was", async () => {
		await aged();

		await expect(
			run({
				pause: () => {
					throw new Error("The stops could not be read.");
				},
			}),
		).rejects.toThrow("The stops could not be read.");

		expect(record().failed).toEqual({
			at: new Date(NOON).toISOString(),
			why: "The stops could not be read.",
			ledger: "as it was",
		});
		expect(await held()).toEqual(all(3));
	});

	it("keeps an earlier run's record beside a later failure", async () => {
		await aged();
		await run();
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
				ledger: "as it was",
			},
		});
	});

	it("leaves the ledger to a pass that holds the lease", async () => {
		await aged();
		const release = claimLease(dir);

		const settled = await run();
		release?.();

		expect(settled).toEqual({ kind: "held" });
		expect(await held()).toEqual(all(3));
	});

	it("ends where its machine says to, the ledger as it was, and says why", async () => {
		await aged(4);

		const settled = await run({
			pieceRows: 2,
			pause: () => "The apps' memory stalled 120000 us in a minute.",
		});

		expect(settled.kind).toBe("shed");
		expect(record()).toMatchObject({
			paused: "The apps' memory stalled 120000 us in a minute.",
			whole: false,
			tables: [],
		});
		expect(await held()).toEqual(all(4));
	});

	it("ends once its time is spent, the ledger as it was", async () => {
		await aged(4);
		const ticks = [0];

		await run({
			pieceRows: 2,
			atMostMs: 500,
			clock: () => ticks.shift() ?? 1000,
		});

		expect(record()).toMatchObject({
			paused: "Its 500 ms were spent before the ledger was shed.",
			whole: false,
		});
		expect(await held()).toEqual(all(4));
	});

	it("rests while the apps wait on the disk, and goes on once they don't", async () => {
		await aged(4);
		const waits: (string | undefined)[] = [
			"The disk waits.",
			"The disk waits.",
		];
		const rested: number[] = [];

		await run({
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
			pieceRows: 2,
			waits: () => why,
			rest: async () => undefined,
		});

		expect(record()).toMatchObject({
			paused: `${why} A minute of rests left it there.`,
			whole: false,
			rests: { count: 60, ms: 60_000 },
		});
		expect(await held()).toEqual(all(4));
	});

	it("ends for its minutes while it rests, and says the rests it took", async () => {
		await aged(4);
		let at = 0;

		await run({
			pieceRows: 2,
			atMostMs: 3000,
			clock: () => at,
			waits: () => "The disk waits.",
			rest: async (ms: number) => {
				at += ms;
			},
		});

		expect(record()).toMatchObject({
			paused: "Its 3000 ms were spent before the ledger was shed.",
			whole: false,
			rests: { count: 4, ms: 4000 },
		});
	});

	it("says no rests of a run that took none", async () => {
		await aged(4);

		await run({ pieceRows: 2 });

		expect(record()).not.toHaveProperty("rests");
	});

	it("cuts the ledger's file to what it keeps, with no shrink after", async () => {
		await aged(4000);
		const before = lstatSync(join(dir, "ledger.db")).size;

		await run();

		expect(lstatSync(join(dir, "ledger.db")).size).toBeLessThan(before / 2);
		expect(
			existsSync(join(dir, "ledger.db.shed")),
			"the new file is gone from beside the ledger",
		).toBe(false);
	});

	it("counts as room what a killed run left beside the ledger, which the run removes first", async () => {
		await aged();
		writeFileSync(join(dir, "ledger.db.shed"), Buffer.alloc(8192));

		const settled = await run({ room: () => 0 });

		if (settled.kind !== "refused") throw new Error(settled.kind);
		expect(settled.why).toMatch(/free beside the ledger, and 8192 are\.$/);
	});

	it("says when the ledger keeps more than its bound once shed", async () => {
		await aged();

		await run({ boundBytes: 1000 });

		expect(record().overBound).toEqual(expect.any(Number));
	});

	it("says nothing of a bound the ledger is under", async () => {
		await aged();

		await run();

		expect(record().overBound).toBeUndefined();
	});
});

/** The bytes a run under a cap of 1000 said putting its file in would take the drives to. */
const weighed = (): number =>
	Number(String(record().paused).match(/drives to (\d+) bytes/)?.[1]);

/**
 * A machine's count of what its drives wrote: nothing as the run
 * begins, `building` while the new file stands beside the ledger and
 * `after` once it is in the ledger's place.
 */
function drivesBy(
	building: number,
	after: number | undefined,
): () => number | undefined {
	let began = false;
	return () => {
		if (!began) {
			began = true;
			return 0;
		}
		return existsSync(join(dir, "ledger.db.shed")) ? building : after;
	};
}

describe("what putting the new file in is weighed at", () => {
	it("says in its record what the drives wrote for the file it put in, and keeps it beside the ledger", async () => {
		await aged();

		// 300 bytes written by the last ask before the ledger changes,
		// and 1000 by the time the run reads its drives again.
		await run({ drivesWrote: drivesBy(300, 1000) });

		const putIn = record().putIn as { file: number; drives: number };
		expect(putIn.file).toBeGreaterThan(8192);
		expect(putIn.drives).toBe(700);
		expect(JSON.parse(readFileSync(join(dir, PUT_IN_NAME), "utf8"))).toEqual({
			at: new Date(NOON).toISOString(),
			...putIn,
		});
	});

	it("keeps no figure where the drives could not be read once the file was in", async () => {
		await aged();

		await run({ drivesWrote: drivesBy(300, undefined) });

		expect(record()).toMatchObject({ whole: true, drives: { wrote: 300 } });
		expect(record()).not.toHaveProperty("putIn");
		expect(
			existsSync(join(dir, PUT_IN_NAME)),
			"no figure is kept for the next run to weigh by",
		).toBe(false);
	});

	it("weighs it at what this machine's last one took, where one was kept", async () => {
		await aged();
		await run({ capBytes: 1000 });
		const cautious = weighed();

		writeFileSync(
			join(dir, PUT_IN_NAME),
			JSON.stringify({
				at: "2026-01-01T00:00:00.000Z",
				file: 100,
				drives: 1000,
			}),
		);
		await run({ capBytes: 1000 });

		// Five times the file where nothing was kept, ten where the last took ten.
		expect(weighed()).toBe(2 * cautious);
	});

	it("weighs it at no less than the log and the file, whatever the last one took", async () => {
		await aged();
		await run({ capBytes: 1000 });
		const cautious = weighed();

		writeFileSync(
			join(dir, PUT_IN_NAME),
			JSON.stringify({ at: "2026-01-01T00:00:00.000Z", file: 100, drives: 10 }),
		);
		await run({ capBytes: 1000 });

		expect(weighed()).toBe((2 * cautious) / 5);
	});
});

describe("what a run is asked to read with the ledger its own", () => {
	it("reads it with the lease held, before the ledger changes and after", async () => {
		await aged();
		const read: unknown[] = [];

		await run({
			held: async (when) => {
				read.push([when, existsSync(join(dir, LEASE_NAME)), await held()]);
			},
		});

		expect(read).toEqual([
			["before", true, all(3)],
			["after", true, ["young"]],
		]);
		expect(existsSync(join(dir, LEASE_NAME)), "the lease once it ended").toBe(
			false,
		);
	});

	it("reads nothing where a pass holds the lease", async () => {
		await aged();
		const release = claimLease(dir, Date.now());
		let read = 0;

		const settled = await run({
			held: async () => {
				read += 1;
			},
		});
		release?.();

		expect(settled).toEqual({ kind: "held" });
		expect(read).toBe(0);
	});
});
