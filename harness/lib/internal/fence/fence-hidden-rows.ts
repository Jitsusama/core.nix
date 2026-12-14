/**
 * A machine's rows held against the disk, each time they are read
 * (`fence-hidden.ts`). The fence lays a hide by a row's form and its
 * spelling, so a row the disk doesn't bear out would hide nothing and
 * no probe would say so. Three ways a row and the disk part, each
 * refused:
 *
 * - its closing stroke: a folder named as a file, or a file named as
 *   a folder;
 * - a link at its place, whatever it leads to: a command can lay one
 *   where a row's place isn't there yet, and what is later written
 *   there lands where the link leads, which no row names. A link the
 *   person means is named by where it leads, which a row can only
 *   where that lies in the home folder: what a link keeps outside it
 *   no row hides, so it is moved into the home or the row is given
 *   up. A link at a folder above a row's place is not refused, since
 *   a person's own may stand there; one a command lays there, where
 *   that folder isn't there yet, goes round this, and the harness
 *   makes no folder through it (`plainAbove`);
 * - its spelling: a Mac's volume opens a name in another case, or
 *   folded otherwise, as the folder it names, while its profile's
 *   rule is laid at the row's place with its links followed and its
 *   names as the row writes them (`realPath` in `fence-seatbelt.ts`).
 *   So the place is read both ways, its links followed with each name
 *   as written (`realpathSync`) and as its volume spells it
 *   (`realpathSync.native`, as `onDisk` in
 *   `../sandbox/unfenced-folder.ts` reads a folder's), and refused
 *   where the two differ by case or folding alone: both follow every
 *   link, a home reached through one and a folder above the row
 *   alike, so a row past a link is held as any other. No Mac has run
 *   this.
 *
 * A row whose place isn't there yet parts in none of these ways.
 * What that costs: a fenced command that makes the other kind, or a
 * link, at such a row's path stops fenced work until it is taken away
 * outside the fence, which the refusal's own words are enough to do,
 * naming the place and the command (`rowOrDisk`, `linkOrRow`), and
 * what the row's program writes through such a link before the rows
 * are next read lands where the link leads, which the command that
 * laid it reads. A folder row's place a command could write at is
 * made before the fence for that reason (`rowsMadeFirst` in
 * `fence-home.ts`).
 *
 * Nor does anything here tell such a row from one that names the
 * wrong place: both are read and laid, nothing is there to probe, and
 * a folder row's place made first stands as an empty folder. So each
 * row whose place holds nothing is told by its number wherever the
 * rows read are said, the pre-flight's pass and the config's report
 * (`rowsFound`, `foundSaid`), for the person who wrote it to hold
 * against the disk.
 */

import { lstatSync, opendirSync, realpathSync, statSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { quoted } from "../sandbox/sandbox-shell.ts";
import type { HiddenPlace } from "../workplace/hidden.ts";

/** What lies at `path` on the disk, a link unfollowed, or nothing where that can't be told. */
export type KindReader = (
	path: string,
) => "file" | "folder" | "link" | undefined;

/** `path` as the disk spells where it really is, or as given where that can't be told. */
export type SpeltReader = (path: string) => string;

/** `path` with its links followed and each name as written, or as given where that can't be told. */
export type FollowedReader = (path: string) => string;

/** A row the disk doesn't bear out, as its refusal says it. */
export interface PartedRow {
	/** Which row, counted from one. */
	readonly row: number;
	/** What the row does, after its number. */
	readonly does: string;
	/** What that comes to for the fence, after the file's name. */
	readonly so: string;
	/** What mends it. */
	readonly mend: string;
	/** What a session outside the fence mends: the row, or it or what lies at its place. */
	readonly mends: "row" | "row or its place";
}

/** What lies at `path`, the links above it followed and one at it not. */
export function kindOnDisk(
	path: string,
): "file" | "folder" | "link" | undefined {
	try {
		const found = lstatSync(path);
		if (found.isSymbolicLink()) return "link";
		if (found.isDirectory()) return "folder";
		return found.isFile() ? "file" : undefined;
	} catch {
		return undefined;
	}
}

/**
 * Whether each folder from the home folder `home` down to the one
 * holding `path` stands as a folder of its own, none of them a link:
 * the harness, unfenced, makes a row's folder only there, since a
 * command can lay a link at a folder above a row's place that isn't
 * there yet, and a folder made through it would land wherever the
 * command aimed it.
 */
export function plainAbove(
	path: string,
	home: string,
	kind: KindReader = kindOnDisk,
): boolean {
	let at = home;
	for (const part of relative(home, dirname(path)).split(sep)) {
		if (part === "") continue;
		at = join(at, part);
		if (kind(at) !== "folder") return false;
	}
	return true;
}

/** `path` as its volume spells where it really is. */
export function speltOnDisk(path: string): string {
	try {
		return realpathSync.native(path);
	} catch {
		// Not to be read: nothing on the disk spells it otherwise.
		return path;
	}
}

/** One spelling for every way a volume may take two names as one: case, and composed marks. */
const folded = (path: string): string => path.normalize("NFC").toLowerCase();

/** `path` with its links followed, each name kept as `path` or a link writes it. */
export function followedOnDisk(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Not to be read: nothing on the disk leads it elsewhere.
		return path;
	}
}

/** What a look at a row's place found, where the look could be made. */
type Looked = "something" | "nothing" | "untold";

/** Whether a look that threw `error` found nothing there to look at. */
function notThere(error: unknown): boolean {
	const code = (error as NodeJS.ErrnoException).code;
	return code === "ENOENT" || code === "ENOTDIR";
}

/** What the folder at `path` holds, by its first entry alone. */
function folderHolds(path: string): Looked {
	try {
		const folder = opendirSync(path);
		try {
			return folder.readSync() === null ? "nothing" : "something";
		} finally {
			folder.closeSync();
		}
	} catch (error) {
		// Missing or no folder holds nothing; one that may not be listed
		// holds what this process can't tell.
		return notThere(error) ? "nothing" : "untold";
	}
}

/**
 * What the file at `path` holds: something where it is a file with
 * anything in it, as only that can be proved hidden.
 */
function fileHolds(path: string): Looked {
	try {
		const found = statSync(path);
		return found.isFile() && found.size > 0 ? "something" : "nothing";
	} catch (error) {
		// Missing holds nothing; below a folder that may not be searched
		// it holds what this process can't tell.
		return notThere(error) ? "nothing" : "untold";
	}
}

/**
 * Whether the folder at `path` holds anything, read outside the
 * fence: not where it is missing, no folder or may not be listed,
 * since nothing there can be proved hidden.
 */
export function holdsSomething(path: string): boolean {
	return folderHolds(path) === "something";
}

/** Which of a machine's rows, counted from one, found no place holding something. */
export interface RowsFound {
	/** Those whose place holds nothing, or isn't there. */
	readonly nothing: readonly number[];
	/** Those whose place couldn't be looked in. */
	readonly untold: readonly number[];
}

/**
 * Which of `places`, counted from one, hold nothing in the home
 * folder `home`: a file that isn't there or holds nothing, a folder
 * that isn't or that holds nothing. Such a row may be one whose place
 * comes later, and is refused nothing; it is told because a row naming
 * the wrong place is found the same way. A place that stands but may
 * not be looked in is told apart, as untold: saying it holds nothing
 * would send the person to check a row that is right.
 */
export function rowsFound(
	places: readonly HiddenPlace[],
	home: string,
): RowsFound {
	const looked = places.map((place) => {
		const path = join(home, place.home);
		return place.home.endsWith("/") ? folderHolds(path) : fileHolds(path);
	});
	const rows = (found: Looked) =>
		looked.flatMap((one, at) => (one === found ? [at + 1] : []));
	return { nothing: rows("nothing"), untold: rows("untold") };
}

/** `numbers` as the rows they count, and the words that agree with how many. */
function rowsNamed(numbers: readonly number[]) {
	return numbers.length === 1
		? { rows: `row ${numbers[0]} names a place`, they: "it", each: "it" }
		: {
				rows: `rows ${numbers.join(", ")} name places`,
				they: "they",
				each: "each",
			};
}

/**
 * What follows a count of the `rows` a machine named, where they were
 * read: that each names a place holding something, or which, by their
 * numbers in `found`, name one that holds nothing and what to check
 * them against, and which one that couldn't be looked in and what
 * settles it; nothing after a count of none.
 */
export function foundSaid(rows: number, found: RowsFound): string {
	if (rows === 0) return "";
	const { nothing, untold } = found;
	if (nothing.length + untold.length === 0) {
		return ", each naming a place that holds something";
	}
	const said: string[] = [];
	if (nothing.length > 0) {
		const { rows: which, each } = rowsNamed(nothing);
		const hold = nothing.length === 1 ? "holds" : "hold";
		said.push(
			`; ${which} that ${hold} nothing yet, as a mistyped row would: check ${each} against the disk where it should hold something`,
		);
	}
	if (untold.length > 0) {
		const { rows: which, they } = rowsNamed(untold);
		const hold = untold.length === 1 ? "holds" : "hold";
		said.push(
			`; ${which} that couldn't be looked in, so whether ${they} ${hold} anything is untold: ask again from where ${they} can be listed`,
		);
	}
	return said.join("");
}

/** What the fence comes to where a row's form or spelling isn't the disk's. */
const HIDES_NOTHING = "so the fence would hide nothing there";

/**
 * What mends a row the disk contradicts, where a `found` lies at
 * `path`: the row is the likelier slip, but a command can make the
 * other kind at a row's place before the place is there, and then the
 * row is right. That stops every fenced run on the machine, so the
 * place is named, as one word to a shell, in the one command that
 * takes away what lies there: whoever is stopped is freed by any
 * session outside the fence, with no source read. A folder's command
 * takes only one that holds nothing, since one that holds something is
 * likelier the place the row meant, and its stroke the slip, or one a
 * command filled to keep the machine stopped: the words say to list
 * it, and what either comes to. A file's is said to be read first for
 * the same reason, since a file a mis-stroked row meant to hide is the
 * person's own. Where `plain` isn't so, a folder above the place is a
 * link, which a command may have laid to aim the command at a file of
 * its choosing where it can't write, so none is named: the place is,
 * to be looked at by hand.
 */
function rowOrDisk(
	found: "file" | "folder",
	path: string,
	plain: boolean,
): string {
	const mend = "Mend the row's closing stroke, or where the row is as meant,";
	if (!plain) {
		return `${mend} take away the ${found} at ${quoted(path)} ${BY_HAND}.`;
	}
	if (found === "file") {
		return `${mend} take away the file at its place, reading it first, since one that holds anything may be what the row meant to hide (rm -- ${quoted(path)}).`;
	}
	return `${mend} take away the folder at its place (rmdir -- ${quoted(path)}, which takes only a folder that holds nothing; where it refuses, list the folder, which is either what the row meant, wanting its closing stroke, or a command's, to take away whole).`;
}

/** How a place past a folder that is a link is taken away, and why by no command. */
const BY_HAND =
	"by hand, looking first where it lies, since a folder above it is a link a command may have laid";

/**
 * What mends a row whose place, `path`, is a link: a command's is
 * taken away, by the command named for the same reason as
 * `rowOrDisk`'s and by hand where `plain` isn't so, and the person's
 * own is named by where it leads, where a row can name that.
 */
function linkOrRow(path: string, plain: boolean): string {
	const taken = plain
		? `Take the link away (rm -- ${quoted(path)}),`
		: `Take the link at ${quoted(path)} away ${BY_HAND};`;
	return `${taken} or where it is meant and leads within the home folder, name the place it leads to in the row instead; a place outside the home no row hides, so move what is kept there into the home or take the row out.`;
}

/** What mends a row the disk spells otherwise. */
const AS_LISTED =
	"Spell the row as a listing of the folder above its place does.";

/**
 * The first of `places`, in the home folder `home`, that the disk
 * doesn't bear out, or nothing where each is as the disk has it or
 * isn't there yet.
 */
export function partedFromDisk(
	places: readonly HiddenPlace[],
	home: string,
	disk: {
		readonly kind: KindReader;
		readonly spelt: SpeltReader;
		readonly followed: FollowedReader;
	},
): PartedRow | undefined {
	for (const [at, place] of places.entries()) {
		const row = at + 1;
		const folder = place.home.endsWith("/");
		const tail = folder ? place.home.slice(0, -1) : place.home;
		const path = join(home, tail);
		const found = disk.kind(path);
		if (found === undefined) continue;
		const plain = plainAbove(path, home, disk.kind);
		if (found === "link") {
			return {
				row,
				does: "is a link on the disk",
				so: "which a command may have laid to lead elsewhere, so the fence would hide nothing sure there",
				mend: linkOrRow(path, plain),
				mends: "row",
			};
		}
		if ((found === "folder") !== folder) {
			return {
				row,
				does: folder
					? 'names a file with a closing "/"'
					: 'names a folder without its closing "/"',
				so: HIDES_NOTHING,
				mend: rowOrDisk(found, path, plain),
				mends: "row or its place",
			};
		}
		const really = disk.spelt(path);
		const meant = disk.followed(path);
		if (really !== meant && folded(really) === folded(meant)) {
			return {
				row,
				does: "isn't spelt as the disk spells its place",
				so: HIDES_NOTHING,
				mend: AS_LISTED,
				mends: "row",
			};
		}
	}
	return undefined;
}
