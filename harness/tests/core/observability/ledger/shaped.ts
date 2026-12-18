/**
 * A ledger in a folder of its own, in either shape one stands in, for
 * the tests of what a session's row keeps and of spend by a way.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	numberLedger,
	openTurnStore,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";

/** The shapes a ledger stands in. */
export type LedgerShape = "first" | "numbered";

/**
 * A fresh folder whose name opens with `prefix`: the path of the
 * ledger in it, and what removes the folder.
 */
export function ledgerFolder(prefix: string): {
	path: string;
	remove: () => void;
} {
	const dir = mkdtempSync(join(tmpdir(), prefix));
	return {
		path: join(dir, "ledger.db"),
		remove: () => rmSync(dir, { recursive: true, force: true }),
	};
}

/** The ledger at `path` in the shape named, opened as a session opens it. */
export async function ledgerIn(
	path: string,
	shape: LedgerShape,
): Promise<TurnStore> {
	const made = await openTurnStore(path);
	await made.close();
	if (shape === "numbered") await numberLedger(path);
	return await openTurnStore(path);
}

/** Spend by a way in `store`, as each key with its cost and its turns. */
export async function spentBy(
	store: TurnStore,
	...by: Parameters<TurnStore["costBy"]>
): Promise<[string, number, number][]> {
	const rows = await store.costBy(...by);
	return rows.map(({ key, cost, turns }) => [key, cost, turns]);
}
