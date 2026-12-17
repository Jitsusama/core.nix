/**
 * The other local branches of a carried checkout, as its carry takes
 * them.
 */

import type { Exec } from "../../core/exec/index.ts";
import type { OtherBranches } from "./handover.ts";
import { SHARE_TAKES } from "./log-copy.ts";

/** How much of a tree's other branches a carry takes beside it. */
export interface Bounds {
	/** The most branches it reads. */
	readonly branches: number;
	/** The most commits it bundles. */
	readonly commits: number;
	/** The largest bundle the share carries, in bytes. */
	readonly largest: number;
}

/** What a carry takes of them unless told otherwise. */
export const BOUNDS: Bounds = {
	branches: 500,
	commits: 2000,
	largest: SHARE_TAKES,
};

/** The other local branches of the tree at `path`, which is on `on`. */
export async function branchesAlong(
	_exec: Exec,
	_path: string,
	_into: string,
	_name: string,
	_on: string,
	_bounds: Bounds = BOUNDS,
): Promise<OtherBranches | undefined> {
	return undefined;
}
