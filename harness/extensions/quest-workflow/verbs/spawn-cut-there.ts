/**
 * The files of a hypha that a machine holds cut to nothing, as a share
 * that waits names them, and what the session a spawn starts there is
 * told of them.
 *
 * A share that waits counts as held a file the machine it shares with
 * emptied itself, cut to nothing from the very copy this end holds: that
 * machine's own writer emptied it, and what it writes there next is
 * taken. The share's line names such files under `cut_there`, twenty at
 * the most, with how many there are under `cut_there_in_all`. A spawn
 * read neither, so the session it started found those files empty and
 * was told nothing (G2E0EI [d3566c88], 15 December).
 */
import { NOTHING_SHOWN, shownLines } from "../../../lib/mesh/shown-line.ts";

/** The most files named, which is the most a share's line names. */
const MOST_NAMED = 20;

/** The most characters shown of one file's name. */
const MOST_NAME_SHOWN = 200;

/** The files a share's line names as cut on the machine it shared with. */
export interface CutThere {
	/** Their names as they show (shownLines), twenty at the most. */
	readonly names: readonly string[];
	/** How many there are in all, where the line gave a count there can be. */
	readonly inAll?: number;
}

/**
 * The files `said`, one line of a share's answer, names as cut there.
 * None where it has no `cut_there`, an empty one, or one that isn't a
 * list of strings: the line is another program's, of a node that may be
 * older or newer than this reader, so what doesn't read is passed over
 * and nothing is refused. Each name is held to what shows of it, since
 * a file is named by whoever writes the record, and a name of which
 * nothing shows is said as that rather than dropped, so the names kept
 * are as many as the line gave. The count is kept only where it is a
 * whole number no smaller than the names the line gave.
 */
export function cutThereIn(said: object): CutThere | undefined {
	const given: unknown = "cut_there" in said ? said.cut_there : undefined;
	if (!Array.isArray(given) || given.length === 0) return undefined;
	if (!given.every((name): name is string => typeof name === "string")) {
		return undefined;
	}
	const names = given
		.slice(0, MOST_NAMED)
		.map((name) => shownLines(name, MOST_NAME_SHOWN) || NOTHING_SHOWN);
	const count: unknown =
		"cut_there_in_all" in said ? said.cut_there_in_all : undefined;
	return typeof count === "number" &&
		Number.isSafeInteger(count) &&
		count >= given.length
		? { names, inAll: count }
		: { names };
}

/**
 * The one line a session is told of the files `cut` names, which it
 * would otherwise find empty and take for lost: that its machine's own
 * writer emptied them, how many there are in all, and their names,
 * which `marked` sets between two marks, so a name ends where the spawn
 * ends it.
 */
export function cutTold(
	cut: CutThere,
	marked: (names: string) => string,
): string {
	const inAll =
		cut.inAll === undefined
			? "how many in all the share's line didn't say"
			: `${cut.inAll} in all`;
	return `Files of your hypha are empty on this machine, each cut to nothing by this machine's own writer from the very copy the machine that started you holds, so sharing your hypha here counted each as held: ${inAll}, ${cut.names.length} of them named between two marks drawn after their names were read: ${marked(cut.names.join(", "))}`;
}
