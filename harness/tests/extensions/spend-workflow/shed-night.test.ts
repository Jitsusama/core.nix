/**
 * The night's shedding, which nobody watches: begun only where the
 * ledger would give back enough to be worth its writes, under a cap
 * reckoned from what it would keep, once a night, and never while a
 * keeper's pass is due.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	NIGHT_NAME,
	SHED_NAME,
	settleNight,
} from "../../../extensions/spend-workflow/shed.ts";
import { openTurnStore } from "../../../lib/core/observability/ledger/index.ts";
import {
	callAged,
	NOON,
	turnAged,
} from "../../core/observability/ledger/aged.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("ledger-shed-night-");
let dir: string;

beforeEach(() => {
	dir = scratch();
});

const HOUR_MS = 3_600_000;

/** A ledger in `dir` of three calls forty days old, a young one and a turn of seventy. */
async function aged(): Promise<void> {
	const store = await openTurnStore(join(dir, "ledger.db"));
	await store.recordCalls([
		callAged("old-0", 40),
		callAged("old-1", 40),
		callAged("old-2", 40),
		callAged("young", 1),
	]);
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

/** What three old calls and one old turn give back by the first shape's weights. */
const ROWS_GIVE = 3 * 462 + 651;

/** A night's run just after a pass, on a roomy disk whose drives write nothing else. */
const night = (over: Parameters<typeof settleNight>[1] = {}) =>
	settleNight(dir, {
		now: () => NOON,
		room: () => 1024 ** 4,
		drivesWrote: () => 0,
		drivesNamed: () => ["kestrel0"],
		passIsDue: () => false,
		worthBytes: 1,
		...over,
	});

describe("the night's shedding", () => {
	it("does nothing where no ledger stands", async () => {
		expect(await night()).toEqual({ kind: "none" });
		expect(existsSync(join(dir, "ledger.db")), "no ledger is made").toBe(false);
	});

	it("leaves a ledger that would give back less than it is worth, and spends no try", async () => {
		await aged();

		const settled = await night({ worthBytes: 4 * 1024 ** 3 });

		expect(settled).toEqual({
			kind: "small",
			gives: {
				bytes: ROWS_GIVE,
				free: 0,
				rows: { tool_calls: 3, inner_calls: 0, dropped_calls: 0, turns: 1 },
			},
		});
		expect(existsSync(join(dir, NIGHT_NAME)), "no try is noted").toBe(false);
		expect(existsSync(join(dir, SHED_NAME)), "no record is left").toBe(false);
		expect((await held()).length).toBe(4);
	});

	it("sheds one that would give back enough, under a cap reckoned from what it would keep", async () => {
		await aged();

		const settled = await night();

		if (settled.kind !== "ran" || settled.settled.kind !== "shed") {
			throw new Error(`The night's run did not shed: ${settled.kind}.`);
		}
		const { record } = settled.settled;
		expect(record).toMatchObject({ whole: true });
		// Five and a half times what it would keep, and 6 GB beside.
		expect(settled.capBytes).toBe(
			Math.ceil(5.5 * (record.kept[0] - ROWS_GIVE)) + 6_000_000_000,
		);
		expect(record.drives.cap).toBe(settled.capBytes);
		expect(await held()).toEqual(["young"]);
		expect(JSON.parse(readFileSync(join(dir, NIGHT_NAME), "utf8"))).toEqual({
			at: new Date(NOON).toISOString(),
			gives: settled.gives,
			capBytes: settled.capBytes,
		});
	});

	it("tries once a night, whatever the try came to", async () => {
		await aged();
		const first = await night({
			pause: () => "The machine went to its battery.",
		});
		expect(first).toMatchObject({
			kind: "ran",
			settled: { record: { whole: false } },
		});

		const again = await night({ now: () => NOON + 19 * HOUR_MS });
		const nextNight = await night({ now: () => NOON + 21 * HOUR_MS });

		expect(again).toEqual({ kind: "tried", at: new Date(NOON).toISOString() });
		expect(nextNight.kind).toBe("ran");
	});

	it("waits where a keeper's pass is due, and spends no try", async () => {
		await aged();

		const settled = await night({ passIsDue: () => true });

		expect(settled).toEqual({ kind: "due" });
		expect(existsSync(join(dir, NIGHT_NAME)), "no try is noted").toBe(false);
		expect((await held()).length).toBe(4);
	});

	it("holds a pass due by the stamp beside the ledger unless told otherwise", async () => {
		await aged();

		// No pass has stamped this folder, so one is due.
		const settled = await settleNight(dir, {
			now: () => NOON,
			room: () => 1024 ** 4,
			drivesWrote: () => 0,
			worthBytes: 1,
		});

		expect(settled).toEqual({ kind: "due" });
	});
});
