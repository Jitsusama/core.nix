/**
 * What the keeper's pass does, once it has indexed, to keep the
 * folder the ledger lies in within a bound: the ledger's file shrunk
 * once most of it is free pages (shrink.ts), and each session's
 * resource figures taken away ninety days after their last write
 * (resources.ts).
 *
 * Both go by the keeper's pass and no other: it is the one pass every
 * machine runs unasked, it holds the lease that lets one pass write
 * at a time, and it runs only in a session nobody is working in. The
 * run store beside the ledger is not touched: another program reads
 * it whole.
 */

import { join } from "node:path";
import {
	shrinkLedger,
	type TurnStore,
} from "../../lib/core/observability/ledger/index.ts";
import { LEDGER_NAME } from "./keeper.ts";
import { sweepSamples } from "./resources.ts";
import { settleShrink } from "./shrink.ts";

/** The folder under the ledger's that holds the resource figures. */
export const RESOURCES_FOLDER = "resources";

/**
 * Keep the folder `dir`, whose ledger `store` has open, within its
 * bound, stopping when `stop` fires. Never throws: what a shrink did
 * or why it didn't is in its line beside the ledger.
 */
export async function boundFolder(
	dir: string,
	store: Pick<TurnStore, "pages">,
	stop: AbortSignal,
	now: () => number = Date.now,
): Promise<void> {
	await settleShrink(
		dir,
		{
			pages: () => store.pages(),
			shrink: (ending) =>
				shrinkLedger(join(dir, LEDGER_NAME), {
					tempDir: dir,
					...(ending === undefined ? {} : { stop: ending }),
				}),
		},
		{ now: now(), stop },
	);
	if (stop.aborted) return;
	sweepSamples(join(dir, RESOURCES_FOLDER), now());
}
