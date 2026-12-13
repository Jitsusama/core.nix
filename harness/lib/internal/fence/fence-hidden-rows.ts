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
 *   person means is named by where it leads;
 * - its spelling: a Mac's volume opens a name in another case, or
 *   folded otherwise, as the folder it names, while its profile's
 *   rule is laid by the row's own spelling. Read from where the place
 *   really is (`realpathSync.native`, as `onDisk` in
 *   `../sandbox/unfenced-folder.ts` reads a folder's), and held only
 *   where the two differ by case or folding alone: a place past a
 *   link is another place, not another spelling. No Mac has run this.
 *
 * A row whose place isn't there yet parts in none of these ways.
 * What that costs: a fenced command that makes the other kind, or a
 * link, at such a row's path stops fenced work until it is taken away
 * outside the fence. A folder row's place a command could write at is
 * made before the fence for that reason (`rowsMadeFirst` in
 * `fence-home.ts`).
 */

import { lstatSync, realpathSync } from "node:fs";
import { join } from "node:path";
import type { HiddenPlace } from "../workplace/hidden.ts";

/** What lies at `path` on the disk, a link unfollowed, or nothing where that can't be told. */
export type KindReader = (
	path: string,
) => "file" | "folder" | "link" | undefined;

/** `path` as the disk spells where it really is, or as given where that can't be told. */
export type SpeltReader = (path: string) => string;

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

/** What the fence comes to where a row's form or spelling isn't the disk's. */
const HIDES_NOTHING = "so the fence would hide nothing there";

/**
 * What mends a row the disk contradicts: the row is the likelier slip,
 * but a command can make the other kind at a row's place before the
 * place is there, and then the row is right.
 */
const ROW_OR_DISK =
	"Mend the row's closing stroke, or where the row is as meant, take away what lies at its place.";

/**
 * What mends a row whose place is a link: a command's is taken away,
 * and the person's own is named by where it leads.
 */
const LINK_OR_ROW =
	"Take the link away, or where it is meant, name the place it leads to in the row instead.";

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
	disk: { readonly kind: KindReader; readonly spelt: SpeltReader },
): PartedRow | undefined {
	let homeSpelt: string | undefined;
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
				mend: LINK_OR_ROW,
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
				mend: ROW_OR_DISK,
				mends: "file",
			};
		}
		homeSpelt ??= disk.spelt(home);
		const meant = join(homeSpelt, tail);
		const really = disk.spelt(path);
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
