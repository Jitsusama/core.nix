/**
 * What a ledger says, read two ways, for the tests that hold a ledger
 * whose sessions are numbers to say what one in the first shape does:
 * through its store, as a report reads it, and row by row through the
 * first shape's names, as a statement written against them does.
 */

import type { TurnStore } from "../../../../lib/core/observability/ledger/index.ts";
import { readRows } from "./aged.ts";

const byDigest = <T extends { digest?: string; callDigest?: string }>(
	rows: T[],
): T[] =>
	[...rows].sort((a, b) =>
		(a.digest ?? a.callDigest ?? "").localeCompare(
			b.digest ?? b.callDigest ?? "",
		),
	);

/** What a ledger says through its store: every sum and every row a report reads. */
export async function read(of: TurnStore) {
	const by: Record<string, unknown> = {};
	const ways = ["model", "session", "kind", "day", "repo", "quest", "role"];
	for (const way of ways) {
		by[way] = await of.costBy(way as "model");
	}
	return {
		total: await of.total(),
		by,
		calls: byDigest(await of.queryCalls()),
		dropped: byDigest(await of.queryDropped()),
		inner: byDigest(await of.queryInnerCalls()),
		declarations: await of.queryDeclarations(),
		regret: await of.regret(),
		repeated: await of.repeatedCalls(),
		marks: await of.shedMarks(),
	};
}

/** The first shape's names, and the two tables a shedding leaves its word in. */
const NAMES = [
	"turns",
	"tool_calls",
	"inner_calls",
	"dropped_calls",
	"sessions",
	"declarations",
	"calls_shed",
	"shed_marks",
];

/** Every row of the ledger at `path`, as a statement written against the first shape reads it. */
export async function rowsOf(path: string): Promise<Record<string, unknown[]>> {
	const read: Record<string, unknown[]> = {};
	for (const table of NAMES) {
		const all = await readRows<Record<string, unknown>>(
			path,
			`SELECT * FROM ${table} ORDER BY 1, 2`,
		);
		// A numbered session has its number beside it, which the first shape has not.
		read[table] = all.map(({ id: _, ...row }) => row);
	}
	return read;
}
