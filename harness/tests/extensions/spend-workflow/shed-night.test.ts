/**
 * The night's shedding, which nobody watches: begun only where the
 * ledger would give back enough to be worth its writes and the run is
 * reckoned to fit its cap, under a cap reckoned from what it would
 * keep, once a night, and after a try that left the ledger as it was
 * only once twice as long has passed.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { PUT_IN_NAME } from "../../../extensions/spend-workflow/anew.ts";
import { claimLease } from "../../../extensions/spend-workflow/keeper.ts";
import {
	NIGHT_NAME,
	NIGHT_SHED_NAME,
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

/** What the night's note beside the ledger says. */
const noted = (): Record<string, unknown> =>
	JSON.parse(readFileSync(join(dir, NIGHT_NAME), "utf8"));

/** The moment `hours` after noon, as a note says it. */
const hoursOn = (hours: number): string =>
	new Date(NOON + hours * HOUR_MS).toISOString();

/** What three old calls and one old turn give back by the first shape's weights. */
const ROWS_GIVE = 3 * 462 + 651;

/** A stop of the machine's that ends a run with the ledger as it was. */
const STOPPED = { pause: () => "The machine went to its battery." };

/** A night's run on a roomy disk whose drives write nothing else, `hours` after noon. */
const night = (over: Parameters<typeof settleNight>[1] = {}, hours = 0) =>
	settleNight(dir, {
		now: () => NOON + hours * HOUR_MS,
		room: () => 1024 ** 4,
		drivesWrote: () => 0,
		drivesNamed: () => ["kestrel0"],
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
		// Under a name of its own: a record of that name with `tables` in
		// it sets an install from before the rebuild shedding in place.
		expect(
			JSON.parse(readFileSync(join(dir, NIGHT_SHED_NAME), "utf8")),
		).toEqual(record);
		expect(
			existsSync(join(dir, SHED_NAME)),
			"no record under the name a run by hand keeps",
		).toBe(false);
		expect(noted()).toEqual({
			at: hoursOn(0),
			gives: settled.gives,
			capBytes: settled.capBytes,
			failed: 0,
		});
	});

	it("begins nothing where putting the new file in, at what this machine's last took, would pass its cap", async () => {
		await aged();
		writeFileSync(
			join(dir, PUT_IN_NAME),
			JSON.stringify({ at: hoursOn(-24), file: 1, drives: 1e13 }),
		);

		const settled = await night();

		if (settled.kind !== "over") throw new Error(settled.kind);
		expect(settled.needs).toBeGreaterThan(settled.capBytes);
		expect(settled.capBytes).toBeGreaterThan(6_000_000_000);
		expect(existsSync(join(dir, NIGHT_NAME)), "no try is noted").toBe(false);
		expect(existsSync(join(dir, SHED_NAME)), "no record is left").toBe(false);
		expect((await held()).length).toBe(4);
	});

	it("spends no try where a pass held the lease, and one a night where it shed", async () => {
		await aged();
		const release = claimLease(dir, Date.now());
		const first = await night();
		release?.();
		expect(first).toMatchObject({ kind: "ran", settled: { kind: "held" } });
		expect(existsSync(join(dir, NIGHT_NAME)), "no try is noted").toBe(false);

		const anHourOn = await night({}, 1);
		const sameNight = await night({}, 20);
		const nextNight = await night({}, 22);

		expect(anHourOn).toMatchObject({
			kind: "ran",
			settled: { record: { whole: true } },
		});
		expect(sameNight).toEqual({ kind: "tried", at: hoursOn(1), failed: 0 });
		expect(nextNight.kind, "the wait is over, with nothing old left").toBe(
			"small",
		);
	});

	it("puts the note back as it stood where the run was refused", async () => {
		await aged();
		await night(STOPPED);
		const stood = readFileSync(join(dir, NIGHT_NAME), "utf8");

		const refused = await night({ room: () => 0 }, 41);

		expect(refused).toMatchObject({
			kind: "ran",
			settled: { kind: "refused" },
		});
		expect(readFileSync(join(dir, NIGHT_NAME), "utf8")).toBe(stood);
	});

	it("waits twice as long after each try that began and left the ledger as it was", async () => {
		await aged();
		const first = await night(STOPPED);
		expect(first).toMatchObject({
			kind: "ran",
			settled: { record: { whole: false } },
		});

		const nextNight = await night({}, 39);
		const second = await night(STOPPED, 41);
		const fourNightsOn = await night({}, 41 + 79);
		const third = await night({}, 41 + 81);

		expect(nextNight).toEqual({ kind: "tried", at: hoursOn(0), failed: 1 });
		expect(second.kind).toBe("ran");
		expect(fourNightsOn).toEqual({
			kind: "tried",
			at: hoursOn(41),
			failed: 2,
		});
		expect(third).toMatchObject({
			kind: "ran",
			settled: { record: { whole: true } },
		});
		expect(noted()).toMatchObject({ at: hoursOn(41 + 81), failed: 0 });
	});

	it("counts a try as one that failed from before it begins, so a run killed says so", async () => {
		await aged();
		let during: Record<string, unknown> = {};

		await night({
			pause: () => {
				during = noted();
				return undefined;
			},
		});

		expect(during).toMatchObject({ at: hoursOn(0), failed: 1 });
		expect(noted()).toMatchObject({ at: hoursOn(0), failed: 0 });
	});

	it("is held off by no note from a time still to come", async () => {
		await aged();
		writeFileSync(
			join(dir, NIGHT_NAME),
			JSON.stringify({ at: hoursOn(30 * 24), failed: 3 }),
		);

		const settled = await night();

		expect(settled).toMatchObject({
			kind: "ran",
			settled: { record: { whole: true } },
		});
	});
});
