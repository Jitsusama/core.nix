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
 * A file's times say nothing of a move that left the file itself
 * alone: a folder of tracked files renamed by hand, or a file taken
 * out of git's index, is never added now and as old as it was, while
 * the path git knew it by reads as deleted. Left home, the session
 * would arrive with its move half made, the deletions and no file.
 * So an older file goes after all where the commit checked out holds
 * it: under its own path, or by its content under a path the
 * checkout has lost ({@link lostAgain}). Such a file is in the
 * commits the carry takes whatever is done here, so sending it shows
 * the machine it lands on nothing new.
 *
 * When a session began is read from its id, which holds the moment
 * it was made as pi makes one (session/uuidv7.ts), and from the id
 * of each log its own names as its parent: a session rolled over
 * into a fresh log has a fresh id, and began when the first of them
 * did. A session forked from another names it the same way, and so
 * reads as begun when the one it was forked from did: what that one
 * made goes with the fork, which holds its work. A parent log that
 * isn't on this machine ends the walk, as does the bound on how many
 * are read, so a session then reads as younger than it is and more
 * stays, counted and named. Where no id says a time, none of its
 * files never added goes but those the commit checked out holds, and
 * the session is told so.
 *
 * A name that is no text can't be asked of the disk as git gave it,
 * nor left out of a patch by name, so it is neither weighed nor
 * kept back: the checkout holding one is refused, and says why.
 *
 * Not held: a file made in the tick before the start the kernel
 * stamps it by reads as older. A folder moved in from outside the
 * checkout keeps its files' times and stays, named. And a file's
 * change time is moved by more than its session or its person, as a
 * mode set across a folder or a restore that keeps no times is, after
 * which each such file reads as changed and goes.
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { codesShown, plainQuotes } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { sessionLogHeader } from "../session/log-header.ts";

/**
 * What this harness's carry leaves where it lies, as a session's
 * presence says it: `older-files` for a file never added that is
 * older than its session, which {@link byAge} keeps back, and
 * `credential-files` for one that would go and is read as holding a
 * credential, or read by nothing, which credential-files.ts keeps
 * back and a session on a room doesn't say. It speaks
 * of the checkout a session was started in, where its carry takes
 * that by its folder (start-taken.ts): a tree the session or its
 * hypha holds by a record goes whole, every file never added with
 * it, which `pi-carry brings` says of a folder a record names. A
 * session is carried by the harness it loaded, so whoever moves one
 * goes by this word of its own and not by the harness laid beside
 * the mover; it stands here so the word isn't said by a file that
 * weighs nothing, and the case that carries a session's start
 * folder holds it to that carry.
 */
export const CARRY_LEAVES: readonly string[] = [
	"older-files",
	"credential-files",
];

/** When a session began, in milliseconds; `unknown` where nothing says, which sends no file never added. */
export type Began = number | "unknown";

/** The most files never added a carry leaves out of a patch by name; a checkout holding more is refused. */
export const OLDER_MOST = 20_000;

/** How many of the files that stayed are named to the session. */
const NAMES_SAID = 10;

/** The longest name read from a checkout that is said whole. */
const NAME_SAID = 120;

/** How many logs back a session's start is looked for. */
const PARENTS_READ = 1024;

/** How many files git is asked the content of in one run. */
const HASHED_AT_ONCE = 100;

/** What stands in a name where its bytes are no text. */
const NO_TEXT = "\uFFFD";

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
 * goes, and adds nothing; one whose times can't be read stays; and
 * one that isn't found under a name that is no text is `unnamed`,
 * which its caller refuses.
 */
export function byAge(
	top: string,
	names: readonly string[],
	began: Began | undefined,
): {
	readonly going: readonly string[];
	readonly older: readonly string[];
	readonly unnamed: readonly string[];
} {
	if (began === undefined) return { going: names, older: [], unnamed: [] };
	const going: string[] = [];
	const older: string[] = [];
	const unnamed: string[] = [];
	for (const name of names) {
		let touched: number;
		try {
			const held = lstatSync(join(top, name));
			touched = Math.max(held.mtimeMs, held.ctimeMs);
		} catch (error) {
			const gone = (error as NodeJS.ErrnoException).code === "ENOENT";
			if (gone && name.includes(NO_TEXT)) unnamed.push(name);
			else (gone ? going : older).push(name);
			continue;
		}
		(began !== "unknown" && touched >= began ? going : older).push(name);
	}
	return { going, older, unnamed };
}

/** Git asked of a checkout: what it said, or nothing where it said none. */
type Asks = (...words: string[]) => Promise<string | undefined>;

/**
 * Those of `older`, files never added in the checkout at `top` that
 * stay for their age, that go after all, as the note above tells:
 * one the commit checked out holds under its own path, and one whose
 * content it holds under a path the checkout has lost. Git is asked
 * for content only where a path is lost, of files no larger than
 * `largest`, the most a carry takes in one, and as the bytes on disk
 * are, through no filter the checkout's settings name; a file it
 * can't read stays, and so does a link, which git would read through
 * to whatever it names.
 */
export async function lostAgain(
	asks: Asks,
	top: string,
	older: readonly string[],
	largest: number,
): Promise<ReadonlySet<string>> {
	const back = new Set<string>();
	if (older.length === 0) return back;
	const raw = (
		(await asks(
			"diff",
			"HEAD",
			"--raw",
			"--no-abbrev",
			"--no-renames",
			"--diff-filter=D",
			"-z",
		)) ?? ""
	).split("\0");
	const lost = new Map<string, string>();
	for (let at = 0; at + 1 < raw.length; at += 2) {
		lost.set(raw[at + 1] ?? "", raw[at]?.split(" ")[2] ?? "");
	}
	if (lost.size === 0) return back;
	const contents = new Set(lost.values());
	const asked = older.filter((name) => {
		if (lost.has(name)) {
			back.add(name);
			return false;
		}
		try {
			const held = lstatSync(join(top, name));
			return held.isFile() && held.size <= largest;
		} catch {
			return false;
		}
	});
	for (let at = 0; at < asked.length; at += HASHED_AT_ONCE) {
		const some = asked.slice(at, at + HASHED_AT_ONCE);
		let said: string[];
		try {
			// Named whole: git reads these from where it runs, not the checkout.
			const files = some.map((name) => join(top, name));
			said = ((await asks("hash-object", "--no-filters", "--", ...files)) ?? "")
				.split("\n")
				.filter((line) => line !== "");
		} catch {
			// One of them can't be read: none of these is shown to be lost.
			continue;
		}
		if (said.length !== some.length) continue;
		some.forEach((name, nth) => {
			if (contents.has(said[nth] ?? "")) back.add(name);
		});
	}
	return back;
}

/** What a session is told of the files never added that stayed in its checkout for their age; nothing where none did. */
export function olderSaid(older: Older | undefined): string {
	if (older === undefined || older.count === 0) return "";
	const files = count(older.count, "file");
	const one = older.count === 1;
	const stayed =
		older.since === "unknown"
			? `Nothing says when this session began, so ${one ? "its 1 file never added" : `none of its ${files} never added`} ${one ? "didn't go" : "went"}: ${one ? "it" : "they"} stayed in the checkout`
			: `Of its files never added, ${files} lay there before this session began and ${one ? "is" : "are"} unchanged since, so ${one ? "it" : "they"} stayed in the checkout and went with no carry`;
	// A name is whatever its maker wrote, so each is said inside quotes
	// it can't close and marked as words nothing checked.
	const said = older.names
		.slice(0, NAMES_SAID)
		.map((name) => `"${plainQuotes(named(name))}"`);
	if (said.length === 0) {
		return ` ${stayed}. No name of ${one ? "it" : "them"} is said from inside this session's fence; a listing of that checkout names ${one ? "it" : "them"}.`;
	}
	const more = older.count - said.length;
	const rest = more > 0 ? `, and ${count(more, "more", "more")}` : "";
	return ` ${stayed}. ${one ? "Its name" : "Their names"}, as the checkout gives ${one ? "it" : "them"} and nothing checked: ${said.join(", ")}${rest}. Ask for one where it is needed.`;
}
