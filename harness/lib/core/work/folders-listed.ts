/**
 * Every folder where the broker cuts its trees, a line each. Not
 * written yet: the cases that hold it come first.
 */

/** What a sweep's file of the trees it kept says, as far as a listing reads it. */
export interface SweepSaid {
	readonly at: string;
	readonly end: string;
	readonly kept: readonly { readonly path: string; readonly why: string }[];
}

/** What a listing is given. A string in a reading's place is why it wasn't read. */
export interface FoldersAsk {
	readonly dir: string;
	readonly recorded: readonly string[] | string;
	readonly held: readonly string[] | string;
	readonly claimedBy: ReadonlyMap<string, readonly string[]> | string;
	readonly said: SweepSaid | string;
	readonly cloned: boolean;
	readonly withinMs: number;
	readonly clock?: () => number;
}

/** A listing: a line a folder, by path, and the line it ends on. */
export interface FoldersListed {
	readonly lines: readonly string[];
	readonly ending: string;
}

/** List every folder under `ask.dir`; nothing yet. */
export function foldersListed(ask: FoldersAsk): FoldersListed {
	return { lines: [], ending: ask.dir === "" ? "" : "" };
}
