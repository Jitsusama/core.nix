/**
 * Rows of a given age, for the tests of what a ledger sheds: a turn, a
 * tool call, an inner call and a dropped call's mark, each stamped at
 * noon UTC so many days before a fixed noon, so that its day reads the
 * same on any machine's clock.
 */

import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import type {
	DroppedCallRecord,
	InnerCallRecord,
	ToolCallRecord,
	TurnRecord,
} from "../../../../lib/core/observability/ledger/index.ts";

/** Noon on 16 December 2026, the now these tests shed at. */
export const NOON = Date.parse("2026-12-16T12:00:00.000Z");

const DAY_MS = 86_400_000;

/** The timestamp `days` days before {@link NOON}. */
export function daysAgo(days: number): string {
	return new Date(NOON - days * DAY_MS).toISOString();
}

/** The day a row `days` days old stands under. */
export function dayOf(days: number): string {
	return daysAgo(days).slice(0, 10);
}

/** A turn `days` days old that cost `cost`. */
export function turnAged(
	digest: string,
	days: number,
	cost = 1,
	over: Partial<TurnRecord> = {},
): TurnRecord {
	return {
		entryId: `e-${digest}`,
		sessionId: "s1",
		timestamp: daysAgo(days),
		kind: "assistant",
		model: "claude-fable-5-2",
		thinkingLevel: null,
		tokens: { input: 1, output: 2, cacheRead: 3, cacheWrite: 4, total: 10 },
		cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: cost },
		cacheWrite1h: 0,
		droppedBefore: null,
		firstKeptEntryId: null,
		digest,
		...over,
	};
}

/** A tool call `days` days old. */
export function callAged(
	digest: string,
	days: number,
	over: Partial<ToolCallRecord> = {},
): ToolCallRecord {
	return {
		digest,
		sessionId: "s1",
		entryId: `e-${digest}`,
		callId: `t-${digest}`,
		timestamp: daysAgo(days),
		name: "bash",
		argsDigest: `args-${digest}`,
		path: null,
		resultChars: 10,
		resultDigest: `res-${digest}`,
		isError: false,
		verifierKind: null,
		...over,
	};
}

/** An inner call `days` days old. */
export function innerAged(digest: string, days: number): InnerCallRecord {
	return {
		digest,
		sessionId: "s1",
		entryId: `e-${digest}`,
		outerCallId: `t-${digest}`,
		timestamp: daysAgo(days),
		name: "slack_search",
		via: "tool_gateway_run_tool",
		status: "ok",
		durationMs: 5,
	};
}

/** The mark of a call dropped `days` days ago. */
export function droppedAged(
	callDigest: string,
	days: number,
): DroppedCallRecord {
	return {
		callDigest,
		sessionId: "s1",
		droppedAtEntryId: `c-${callDigest}`,
		droppedAtTimestamp: daysAgo(days),
	};
}

/** What one statement reads from the ledger at `path`, by a connection of its own. */
export async function readRows<T>(path: string, sql: string): Promise<T[]> {
	const raw = await openDb(path, { readOnly: true });
	try {
		return await raw.all<T>(sql);
	} finally {
		await raw.close();
	}
}
