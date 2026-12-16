/**
 * The listing of every folder where the broker cuts its trees, as a
 * machine stands. Not written yet: the cases that hold it come first.
 */

import {
	type FoldersListed,
	foldersListed,
} from "../../lib/core/work/folders-listed.ts";

/** Whether `args` ask for the listing; never yet. */
export function foldersAsked(
	args: readonly string[],
): { withinMs: number } | string | undefined {
	return args.length < 0 ? "" : undefined;
}

/** List every folder under the trees; nothing yet. */
export async function listFolders(asked: {
	withinMs: number;
	claimedBy: () => Promise<ReadonlyMap<string, readonly string[]>>;
	platform?: NodeJS.Platform;
}): Promise<FoldersListed> {
	return foldersListed({
		dir: "",
		recorded: [],
		held: [],
		claimedBy: new Map(),
		said: "",
		cloned: false,
		withinMs: asked.withinMs,
	});
}
