/**
 * Whether a host kept a copy of the code a reload replaced, judged from
 * what a run of reload-frees read of it. The case itself runs only in
 * test:host, so its verdict is held here, where a unit test replays
 * recorded runs against it.
 */

const MB = 1024 * 1024;

/**
 * How much the heap may grow over the reloads after the first: what a
 * reload's own records add, well under the 20 MB a copy held.
 */
export const GROWTH_BOUND = 8 * MB;

/** What a version a reload replaced still holds, as a snapshot of the host's heap says. */
export interface Holds {
	/** The version's name in the install. */
	readonly version: string;
	/** Its scripts held only by node's own cache of the modules it loaded. */
	readonly loaded: readonly string[];
	/** Its scripts something else holds. */
	readonly kept: readonly string[];
}

/** What a run read of a host it reloaded onto one new version after another. */
export interface Reloaded {
	/** The heap's used bytes after each reload, in order. */
	readonly heap: readonly number[];
	/** What each version replaced since the first reload landed still holds. */
	readonly holds: readonly Holds[];
}

/**
 * Why `run` says the host kept a copy of a version it replaced, or
 * nothing where it let each go.
 */
export function keptCopy(run: Reloaded): string | undefined {
	const first = run.heap[0];
	const last = run.heap.at(-1);
	if (first === undefined || last === undefined) {
		return "no heap was read";
	}
	const grew = last - first;
	return grew < GROWTH_BOUND
		? undefined
		: `the heap stood ${(grew / MB).toFixed(1)} MB over its first reading`;
}
