/**
 * A quest's own change kept in a folder as the record of what each
 * quest proposed keeps it (lib/mesh/looks/own-changes.ts), with how
 * it was last read to stand: what a test of anything that reads that
 * record starts from.
 */

import { keepProposed } from "../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../lib/mesh/looks/own-landed.ts";

/** Keep `url` in `dir` as `quest`'s change, standing as `stands`. */
export function keepStanding(
	dir: string,
	quest: string,
	url: string,
	stands: Stands,
): void {
	keepProposed(dir, quest, [url]);
	const change = ownChanges(dir, quest).find((one) => one.url === url);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, stands);
}
