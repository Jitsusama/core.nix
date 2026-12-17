/**
 * What one quest spent since a moment, read from a real ledger and
 * answered over the bus: its own turns in the window and no other
 * quest's, and nothing where the ledger can't be opened or has not
 * read a log of the quest's, as where a carry just brought one.
 */

import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	answerQuestSpent,
	questSpentSince,
} from "../../../extensions/spend-workflow/quest-spent.ts";
import {
	type LedgerReader,
	openLedgerReader,
	openTurnStore,
	type TurnRecord,
} from "../../../lib/core/observability/index.ts";
import {
	askQuestSpent,
	QUEST_SPENT_ASK,
} from "../../../lib/internal/session/quest-spent.ts";

const QUEST = "QEST-20261215-ABC123";
const OTHER = "QEST-20261101-XYZ789";
const NOON = Date.parse("2026-12-15T12:00:00Z");
const WEEK = 7 * 24 * 60 * 60_000;

const NO_COST = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };

let made = 0;

/** One billed turn of a session on `quest`, `ago` milliseconds before noon. */
function turn(quest: string | null, ago: number, dollars: number): TurnRecord {
	made += 1;
	return {
		entryId: `entry-${made}`,
		sessionId: `session-of-${quest}`,
		timestamp: new Date(NOON - ago).toISOString(),
		kind: "assistant",
		model: "claude-fable-5-2",
		thinkingLevel: "high",
		quest,
		tokens: { input: 1, output: 1, cacheRead: 0, cacheWrite: 0, total: 2 },
		cost: { ...NO_COST, output: dollars, total: dollars },
		cacheWrite1h: 0,
		droppedBefore: null,
		firstKeptEntryId: null,
		digest: `digest-${made}`,
	};
}

/** A ledger that holds `turns`, opened for reading only. */
async function ledgerOf(turns: readonly TurnRecord[]): Promise<LedgerReader> {
	const path = join(mkdtempSync(join(tmpdir(), "quest-spent-")), "ledger.db");
	const store = await openTurnStore(path);
	await store.recordTurns(turns);
	await store.close();
	return openLedgerReader(path);
}

describe("what one quest spent since a moment", () => {
	it("is its own turns in the window, and no other quest's or older one", async () => {
		const reader = await ledgerOf([
			turn(QUEST, 60_000, 1.25),
			turn(QUEST, WEEK - 60_000, 2.5),
			turn(QUEST, WEEK + 60_000, 100),
			turn(OTHER, 60_000, 40),
			turn(null, 60_000, 7),
		]);

		const spent = await questSpentSince(
			(sql) => reader.query(sql),
			QUEST,
			NOON - WEEK,
		);
		await reader.close();

		expect(spent).toEqual({ here: 3.75, said: 0 });
	});

	it("is not known, never nought, for a quest whose log the ledger has not read", async () => {
		const reader = await ledgerOf([
			turn(OTHER, 60_000, 40),
			turn(QUEST, WEEK + 60_000, 100),
		]);

		const spent = await questSpentSince(
			(sql) => reader.query(sql),
			QUEST,
			NOON - WEEK,
		);
		await reader.close();

		expect(spent).toBeUndefined();
	});

	it("is what the log holds once a pass has read the one a carry brought", async () => {
		const path = join(mkdtempSync(join(tmpdir(), "quest-spent-")), "ledger.db");
		const store = await openTurnStore(path);
		await store.recordTurns([turn(OTHER, 60_000, 40)]);
		const reader = await openLedgerReader(path);
		const asked = () =>
			questSpentSince((sql) => reader.query(sql), QUEST, NOON - WEEK);

		const before = await asked();
		// The log that came with the session, read by the next pass: each
		// turn under the time it was made on the machine left.
		await store.recordTurns([
			turn(QUEST, 3 * 24 * 60 * 60_000, 2000),
			turn(QUEST, 60_000, 639.29),
		]);
		const after = await asked();
		await store.close();
		await reader.close();

		expect(before).toBeUndefined();
		expect(after?.here).toBeCloseTo(2639.29, 2);
		expect(after?.said).toBe(0);
	});

	it("is nought of a quest whose turns since then cost nothing", async () => {
		const reader = await ledgerOf([turn(QUEST, 60_000, 0)]);

		const spent = await questSpentSince(
			(sql) => reader.query(sql),
			QUEST,
			NOON - WEEK,
		);
		await reader.close();

		expect(spent).toEqual({ here: 0, said: 0 });
	});

	it("refuses a moment that is no time", async () => {
		const reader = await ledgerOf([]);

		await expect(
			questSpentSince((sql) => reader.query(sql), QUEST, Number.NaN),
		).rejects.toThrow(/finite number/u);
		await reader.close();
	});
});

/** A bus one listener hears, as pi's is to an extension. */
function bus() {
	const handlers = new Map<string, (data: unknown) => void>();
	return {
		on: (channel: string, handler: (data: unknown) => void) =>
			handlers.set(channel, handler),
		emit: (channel: string, data: unknown) => handlers.get(channel)?.(data),
	};
}

describe("what a quest spent, answered over the bus", () => {
	it("answers the asker from the ledger", async () => {
		const reader = await ledgerOf([turn(QUEST, 60_000, 1.25)]);
		const heard = bus();
		answerQuestSpent(heard, async () => reader);

		const spent = await askQuestSpent(heard, QUEST, NOON - WEEK, 5000);
		await reader.close();

		expect(spent).toEqual({ here: 1.25, said: 0 });
	});

	it("answers nothing where the ledger has read no log of the quest's", async () => {
		const reader = await ledgerOf([turn(OTHER, 60_000, 40)]);
		const heard = bus();
		answerQuestSpent(heard, async () => reader);

		const spent = await askQuestSpent(heard, QUEST, NOON - WEEK, 5000);
		await reader.close();

		expect(spent).toBeUndefined();
	});

	it("answers nothing where the ledger can't be opened", async () => {
		const heard = bus();
		answerQuestSpent(heard, () => Promise.reject(new Error("no ledger")));

		expect(
			await askQuestSpent(heard, QUEST, NOON - WEEK, 5000),
		).toBeUndefined();
	});

	it("leaves what is no ask as it was", () => {
		const heard = bus();
		answerQuestSpent(heard, () => Promise.reject(new Error("never asked")));
		const said = { quest: 7 };

		heard.emit(QUEST_SPENT_ASK, said);

		expect(said).toEqual({ quest: 7 });
	});
});
