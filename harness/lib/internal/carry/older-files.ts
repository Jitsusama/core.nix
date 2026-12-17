/**
 * The files never added that stay in the checkout a session was
 * started in, for their age.
 *
 * A carry takes such a checkout by its folder (start-taken.ts), and
 * took with its changes every file in it git was never told of and
 * doesn't ignore. That class is whatever lies in the folder, and a
 * checkout a person started a session in is one they work in by hand
 * too: a note, a key or a dump of theirs, there before the session
 * was, went with it to a machine other sessions share. So a file
 * never added goes only where it was made or changed since the
 * session began, by the file's own times against the session's
 * start. An older one stays in the checkout, which stays whole on the
 * machine it is on, so nothing is lost; and the carry says how many
 * stayed and names them to the session, so it can ask for one.
 *
 * Both of a file's times are read, the one a write moves and the one
 * a rename, a mode or a write moves, and a file goes where either is
 * at the start or after it: the first can be set back by whoever
 * copies a file with its times, and the second can't. A session that
 * touches a file sends it, as it could read it where it lay: this
 * keeps a person's hand work from going unasked, and is no fence. A
 * file the person made by hand while the session ran goes too, since
 * nothing tells the two apart.
 *
 * When a session began is read from its id, which holds the moment
 * it was made as pi makes one (session/uuidv7.ts), and from the id
 * of each log its own names as its parent: a session rolled over
 * into a fresh log has a fresh id, and began when the first of them
 * did. A parent log that isn't on this machine ends the walk, so a
 * session then reads as younger than it is and more stays, counted
 * and named. Where no id says a time, none of its files never added
 * goes, and the session is told so.
 *
 * Not held: a file made in the tick before the start the kernel
 * stamps it by reads as older; and a session forked from another
 * began at its fork, so what its parent made before stays.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { codesShown } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { sessionLogHeader } from "../session/log-header.ts";

/** When a session began, in milliseconds; `unknown` where nothing says, which sends no file never added. */
export type Began = number | "unknown";

/** The most files never added a carry leaves out of a patch by name; a checkout holding more is refused. */
export const OLDER_MOST = 5000;

/** How many of the files that stayed are named to the session. */
const NAMES_SAID = 10;

/** The longest name read from a checkout that is said whole. */
const NAME_SAID = 120;

/** How many logs back a session's start is looked for. */
const PARENTS_READ = 64;

/** The files never added that stay in a checkout for their age. */
export interface Older {
	/** How many stay. */
	readonly count: number;
	/**
	 * Their names as git gives each from the checkout's top; none
	 * where they were read inside a fence, whose pack reads them again
	 * itself.
	 */
	readonly names: readonly string[];
	/** The start they were weighed against. */
	readonly since: Began;
}

/** A name read from a checkout, as a line says it: its codes shown, and cut where it is long. */
export function named(name: string): string {
	const shown = codesShown(name);
	return shown.length > NAME_SAID ? `${shown.slice(0, NAME_SAID)}…` : shown;
}

/** The moment the id `id` was made, where it is one pi makes; nothing otherwise. */
function madeAt(id: string): number | undefined {
	const held =
		/^([0-9a-f]{8})-([0-9a-f]{4})-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.exec(
			id,
		);
	return held === null
		? undefined
		: Number.parseInt(`${held[1]}${held[2]}`, 16);
}

/**
 * When the session `id`, whose log is at `log`, began: the earliest
 * moment its id and the ids of the logs it was rolled over from say,
 * as the note above tells; `unknown` where none says one.
 */
export function sessionBegan(id: string, log: string | undefined): Began {
	const moments = [madeAt(id)];
	const read = new Set<string>();
	let at = log;
	while (at !== undefined && !read.has(at) && read.size < PARENTS_READ) {
		read.add(at);
		const header = sessionLogHeader(at);
		if (header === undefined) break;
		moments.push(madeAt(header.id));
		at = header.parentSession;
	}
	const known = moments.filter((moment) => moment !== undefined);
	return known.length === 0 ? "unknown" : Math.min(...known);
}

/**
 * `names`, the files never added in the checkout at `top`, as those
 * that go with a carry of a session that began at `began` and those
 * that stay for their age. Told no start, as whoever asks of a folder
 * and no session is, every one goes. One gone since it was listed
 * goes, and adds nothing.
 */
export function byAge(
	top: string,
	names: readonly string[],
	began: Began | undefined,
): { readonly going: readonly string[]; readonly older: readonly string[] } {
	if (began === undefined) return { going: names, older: [] };
	const going: string[] = [];
	const older: string[] = [];
	for (const name of names) {
		let touched: number;
		try {
			const held = lstatSync(join(top, name));
			touched = Math.max(held.mtimeMs, held.ctimeMs);
		} catch {
			going.push(name);
			continue;
		}
		(began !== "unknown" && touched >= began ? going : older).push(name);
	}
	return { going, older };
}

/** What a session is told of the files never added that stayed in its checkout for their age; nothing where none did. */
export function olderSaid(older: Older | undefined): string {
	if (older === undefined || older.count === 0) return "";
	const files = count(older.count, "file");
	const stayed =
		older.since === "unknown"
			? `None of its ${files} never added went, since nothing says when this session began`
			: `Of its files never added, ${files} lay there before this session began and ${older.count === 1 ? "is" : "are"} unchanged since, so ${older.count === 1 ? "it" : "they"} stayed in the checkout and went with no carry`;
	const said = older.names.slice(0, NAMES_SAID).map(named);
	if (said.length === 0) {
		return ` ${stayed}; a listing made there names ${older.count === 1 ? "it" : "them"}.`;
	}
	const more = older.count - said.length;
	const rest = more > 0 ? `, and ${count(more, "more", "more")}` : "";
	return ` ${stayed}: ${said.join(", ")}${rest}. Ask for one where it is needed.`;
}
