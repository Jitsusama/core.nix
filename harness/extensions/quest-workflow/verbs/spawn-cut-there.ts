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
 *
 * With them, the whole of what a spawn reads off a share's own line
 * ({@link shareLine}): that it is still landing, and when a taking
 * back it lifted was made.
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
function cutThereIn(said: object): CutThere | undefined {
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
 * A time as the node writes one (RFC 3339), whole, so nothing else a
 * line holds there is ever said as when a taking back was made.
 */
const A_TIME = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d{1,9})?(Z|[+-]\d\d:\d\d)$/;

/**
 * Whether what a share's line says under `lifted_taking_back` names a
 * lift: anything but the ways a line says there was none, which are
 * null, false, zero, and an empty string, list or record.
 */
function namesALift(made: unknown): boolean {
	if (made === null || made === undefined || made === false) return false;
	if (typeof made === "string") return made.trim() !== "";
	if (typeof made === "number") return made !== 0;
	// A list is a record of its places, so an empty one has none.
	if (typeof made === "object") return Object.keys(made).length > 0;
	return true;
}

/** What mycelium's own line on stdout says of a share. */
export interface ShareLine {
	/**
	 * The quest was given and is still landing: its record, which is
	 * what the session loads, is there or on its way, so the spawn
	 * counts it as shared.
	 */
	readonly behind: boolean;
	/**
	 * When the taking back this share lifted was made
	 * (`lifted_taking_back`, from 7 December's node on), said whatever
	 * came of the share after, since the gift stands either way. The
	 * empty string where the line names a lift and no time that reads:
	 * taken for no lift, it was said nowhere.
	 */
	readonly lifted?: string;
	/**
	 * The files the machine holds cut to nothing by its own writer
	 * (`cut_there`), as the last line to name any names them.
	 */
	readonly cut?: CutThere;
}

/** What mycelium's answer on `stdout` says of the share, read line by line. */
export function shareLine(stdout: string): ShareLine {
	let behind = false;
	let lifted: string | undefined;
	let cut: CutThere | undefined;
	for (const line of stdout.split("\n")) {
		try {
			const said: unknown = JSON.parse(line);
			if (typeof said !== "object" || said === null) continue;
			if ("reason" in said && said.reason === "behind") behind = true;
			cut = cutThereIn(said) ?? cut;
			if (!("lifted_taking_back" in said)) continue;
			const made = said.lifted_taking_back;
			if (!namesALift(made)) continue;
			const time =
				typeof made === "string" && A_TIME.test(made) ? made : undefined;
			// A time one line gave stands over another line's that doesn't read.
			lifted = time ?? lifted ?? "";
		} catch {
			// A line that isn't JSON is words, which the reason quotes instead.
		}
	}
	return {
		behind,
		...(lifted === undefined ? {} : { lifted }),
		...(cut === undefined ? {} : { cut }),
	};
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
