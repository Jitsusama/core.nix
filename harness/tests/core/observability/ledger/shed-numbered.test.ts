/**
 * A ledger whose sessions are numbers is shed as one in the first shape
 * is: the same rows go, the same counts and rolled rows are left, and a
 * shed row does not come back. One thing differs, and is said: a
 * dropped call's mark stands on its call's row and goes with the call.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	givesBack,
	numberLedger,
	openTurnStore,
	shedLedger,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";
import {
	callAged,
	droppedAged,
	innerAged,
	NOON,
	readRows,
	turnAged,
} from "./aged.ts";
import { read, rowsOf } from "./reads.ts";

const DAY_MS = 86_400_000;

let dir: string;
let path: string;
let twinPath: string;
let store: TurnStore;
let twin: TurnStore;

beforeEach(async () => {
	dir = mkdtempSync(join(tmpdir(), "ledger-shed-numbered-"));
	path = join(dir, "ledger.db");
	twinPath = join(dir, "twin.db");
	store = await openTurnStore(path);
	twin = await openTurnStore(twinPath);
});

afterEach(async () => {
	await store.close();
	await twin.close();
	rmSync(dir, { recursive: true, force: true });
});

/** Rows old enough to shed and rows young enough to keep, in two sessions. */
async function fill(into: TurnStore): Promise<void> {
	for (const sessionId of ["s1", "s2"]) {
		await into.recordSession({
			sessionId,
			cwd: null,
			repo: "kestrel",
			quest: null,
			firstSeen: null,
			lastSeen: null,
		});
	}
	await into.recordTurns([
		// Two turns of one day, either side of the first shedding's time.
		turnAged("t-older", 61.1, 1),
		turnAged("t-old", 61, 2),
		turnAged("t-other", 61, 4, { sessionId: "s2" }),
		turnAged("t-young", 1, 8),
	]);
	await into.recordCalls([
		callAged("c-old", 40),
		callAged("c-old-failed", 40, { isError: true, sessionId: "s2" }),
		callAged("c-young", 2),
	]);
	await into.recordInnerCalls([
		innerAged("i-old", 40),
		innerAged("i-young", 2),
	]);
	await into.recordDropped([
		droppedAged("c-old", 39),
		droppedAged("gone-old", 39),
		droppedAged("c-young", 1),
		droppedAged("gone-young", 1),
	]);
}

describe("shedding a ledger whose sessions are numbers", () => {
	it("takes and leaves what a shedding of the first shape does, a day's rolled row taking a later shedding's turns in", async () => {
		await fill(store);
		await fill(twin);
		const first = { now: NOON, turnsKeptMs: 61.05 * DAY_MS };
		await shedLedger(path, first);
		await shedLedger(twinPath, first);

		await numberLedger(path);
		const shed = await shedLedger(path, { now: NOON });
		const twinShed = await shedLedger(twinPath, { now: NOON });

		expect(shed.paused).toBeUndefined();
		expect(shed.tables).toEqual(twinShed.tables);
		expect(await rowsOf(path)).toEqual(await rowsOf(twinPath));
		expect(await read(store)).toEqual(await read(twin));
		expect(
			await readRows(
				path,
				"SELECT rolled, cost_total FROM turns WHERE rolled IS NOT NULL ORDER BY cost_total",
			),
		).toEqual([
			{ rolled: 2, cost_total: 3 },
			{ rolled: 1, cost_total: 4 },
		]);
	});

	it("does not take back a row it shed, from a store that writes its numbers", async () => {
		await fill(store);
		await numberLedger(path);
		await shedLedger(path, { now: NOON });
		const before = await rowsOf(path);

		await fill(store);

		expect(await rowsOf(path)).toEqual(before);
	});

	it("is reckoned to give back the same rows as the first shape, at what a numbered row takes", async () => {
		await fill(store);
		await fill(twin);
		await numberLedger(path);

		const gives = await givesBack(path, NOON);
		const twinGives = await givesBack(twinPath, NOON);

		expect(gives.rows).toEqual({
			tool_calls: 2,
			inner_calls: 1,
			dropped_calls: 2,
			turns: 3,
		});
		expect(twinGives.rows).toEqual(gives.rows);
		expect(gives.bytes - gives.free).toBe(
			2 * 298 + 1 * 197 + 2 * 107 + 3 * 400,
		);
		expect(twinGives.bytes - twinGives.free).toBe(
			2 * 462 + 1 * 347 + 2 * 176 + 3 * 651,
		);
	});

	it("takes a dropped call's mark with its call, however young the mark", async () => {
		await store.recordCalls([callAged("c-old", 40)]);
		await store.recordDropped([droppedAged("c-old", 1)]);
		await numberLedger(path);

		await shedLedger(path, { now: NOON });

		expect(await store.queryDropped()).toEqual([]);
		expect(await store.queryCalls()).toEqual([]);
	});
});
