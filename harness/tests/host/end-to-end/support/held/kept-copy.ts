/**
 * Whether a host kept a copy of the code a reload replaced, judged from
 * what a run of reload-frees read of it: the scripts each replaced
 * version still holds, counted in a snapshot of the host's heap. The
 * case itself runs only in test:host, so its verdict is held here, where
 * a unit test replays recorded runs against it.
 *
 * Until 16 December the verdict was the heap's size: a copy was kept
 * where the heap stood 8 MB over its reading after the first reload.
 * That day a room's gate failed a head on it at both askings while each
 * replaced version held five scripts, the modules node loaded itself.
 * The 8 MB was one table: the transpiler pi loads the harness through
 * keeps a cache by its syntax trees, whose table V8 doubles, from 8 MB
 * to 16, when a version's files are read faster than the trees before
 * them are collected, which is the machine's load and nothing a reload
 * kept. So the heap is said, for the record, and judges nothing.
 */

const MB = 1024 * 1024;

/** How many of a version's kept scripts a verdict names before it counts the rest. */
const NAMED_MOST = 5;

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
	/**
	 * How many scripts of the version running the snapshot named: the
	 * proof it was read at all, since a reading that finds no script
	 * anywhere finds none kept either.
	 */
	readonly running: number;
}

/**
 * How many scripts the replaced versions in `holds` keep between them,
 * past what node loaded itself: none once each copy is let go.
 */
export function keptScripts(holds: readonly Holds[]): number {
	return holds.reduce((sum, { kept }) => sum + kept.length, 0);
}

/**
 * Why `run` says the host kept a copy of a version it replaced, or
 * nothing where it let each go. A script node loaded itself is no copy:
 * node keeps every module it loads, by its address, for the life of the
 * process, whatever the harness lets go. A run that read no replaced
 * version let none go, and neither did one whose snapshot named no
 * script of the version running, which read nothing: both are said as
 * a copy kept would be, so a reading that went blind fails.
 */
export function keptCopy(run: Reloaded): string | undefined {
	if (run.holds.length === 0) return "no replaced version was read";
	if (run.running === 0) {
		return "the snapshot named no script of the version running, so nothing was read";
	}
	const kept = run.holds
		.filter((held) => held.kept.length > 0)
		.map(({ version, kept: scripts }) => {
			const more = scripts.length - NAMED_MOST;
			const rest = more > 0 ? ` and ${more} more` : "";
			return `${version} still holds ${scripts.length} script(s) node didn't load itself: ${scripts.slice(0, NAMED_MOST).join(", ")}${rest}`;
		});
	return kept.length === 0 ? undefined : kept.join("; ");
}

/**
 * What `run` read, as the line a case says on a pass too: each replaced
 * version's scripts still held, then the heap after each reload, which
 * judges nothing.
 */
export function readOf(run: Reloaded): string {
	const held = run.holds.map(
		({ version, kept, loaded }) =>
			`${version} holds ${kept.length} script(s) of its own and ${loaded.length} node loaded`,
	);
	const heap = run.heap.map((bytes) => `${(bytes / MB).toFixed(1)} MB`);
	return `${held.join(", ")}, beside ${run.running} script(s) of the version running; the heap, which judges nothing, read ${heap.join(", ")}`;
}
