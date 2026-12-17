/**
 * A staged tree held to what the share carries, apart from the leaving
 * that stages it (carry-away.ts) so that file stays one a reader
 * holds whole.
 */

import { rmSync, statSync } from "node:fs";
import { join } from "node:path";
import type { TreeCarried } from "./carry-away.ts";
import { treeFiles } from "./handover.ts";
import { sized } from "./log-copy.ts";

/**
 * A carried tree whose bundle or patch the share would refuse, refused
 * here instead, with both taken out of the staging folder `into`, so
 * nothing closes for a carry the share then fails. The bundle of its
 * other branches never refuses it: that one is held to what the share
 * carries as it is made (branches-along.ts), and goes out with them.
 */
export function withinShare(
	one: TreeCarried,
	into: string,
	largest: number,
): TreeCarried {
	if (one.kind !== "carried") return one;
	for (const name of [one.tree.bundle, one.tree.patch]) {
		if (name === undefined) continue;
		const size = statSync(join(into, name)).size;
		if (size > largest) {
			for (const left of treeFiles(one.tree)) {
				rmSync(join(into, left), { force: true });
			}
			return {
				kind: "refused",
				path: one.path,
				why: `Its ${name} is ${sized(size)}, over the ${sized(largest)} the share carries.`,
			};
		}
	}
	return one;
}
