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
 * naming the place and the command (`rowOrDisk`, `linkOrRow`), and what the row's program writes through such a
 * link before the rows are next read lands where the link leads,
 * which the command that laid it reads. A folder row's place a command could write at is
 * made before the fence for that reason (`rowsMadeFirst` in
 * `fence-home.ts`).
 *
 * Nor does anything here tell such a row from one that names the
 * wrong place: both are read and laid, nothing is there to probe, and
 * a folder row's place made first stands as an empty folder. So each
 * row whose place holds nothing is told by its number wherever the
 * rows read are said, the pre-flight's pass and the config's report
 * (`rowsWithNothing`, `foundSaid`), for the person who wrote it to
 * hold against the disk.
 */

import { existsSync, lstatSync, readdirSync, realpathSync } from "node:fs";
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
	/** What a session outside the fence mends: the file, or the row or what lies at it. */
	readonly mends: "file" | "row";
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

/** Whether the folder at `path` holds anything, read outside the fence. */
export function holdsSomething(path: string): boolean {
	try {
		return readdirSync(path).length > 0;
	} catch {
		// Missing, not a folder or unreadable: nothing to prove hidden.
		return false;
	}
}

/**
 * Which of `places`, counted from one, hold nothing in the home
 * folder `home`: a file that isn't there, a folder that isn't or that
 * holds nothing. Such a row may be one whose place comes later, and
 * is refused nothing; it is told because a row naming the wrong place
 * is found the same way.
 */
export function rowsWithNothing(
	places: readonly HiddenPlace[],
	home: string,
): number[] {
	return places.flatMap((place, at) => {
		const path = join(home, place.home);
		const holds = place.home.endsWith("/")
			? holdsSomething(path)
			: existsSync(path);
		return holds ? [] : [at + 1];
	});
}

/**
 * What follows a count of the `rows` a machine named, where they were
 * read: that each names a place holding something, or which, by the
 * numbers in `nothing`, name one that holds nothing and what to check
 * them against; nothing after a count of none.
 */
export function foundSaid(rows: number, nothing: readonly number[]): string {
	if (rows === 0) return "";
	if (nothing.length === 0) return ", each naming a place that holds something";
	const [which, one, its] =
		nothing.length === 1
			? [`row ${nothing[0]} names a place that holds`, "it", "the"]
			: [`rows ${nothing.join(", ")} name places that hold`, "one", "its"];
	return `; ${which} nothing yet, as a row naming the wrong place would: where ${one} should hold something, check ${its} row against a listing of the folder above it`;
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
 * likelier the place the row meant, and its stroke the slip.
 */
function rowOrDisk(found: "file" | "folder", path: string): string {
	const taking =
		found === "file"
			? `rm -- ${quoted(path)}`
			: `rmdir -- ${quoted(path)}, which takes only a folder that holds nothing`;
	return `Mend the row's closing stroke, or where the row is as meant, take away the ${found} at its place (${taking}).`;
}

/**
 * What mends a row whose place, `path`, is a link: a command's is
 * taken away, by the command named for the same reason as
 * `rowOrDisk`'s, and the person's own is named by where it leads,
 * where a row can name that.
 */
function linkOrRow(path: string): string {
	return `Take the link away (rm -- ${quoted(path)}), or where it is meant and leads within the home folder, name the place it leads to in the row instead; a place outside the home no row hides, so move what is kept there into the home or take the row out.`;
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
		if (found === "link") {
			return {
				row,
				does: "is a link on the disk",
				so: "which a command may have laid to lead elsewhere, so the fence would hide nothing sure there",
				mend: linkOrRow(path),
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
				mend: rowOrDisk(found, path),
				mends: "file",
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
