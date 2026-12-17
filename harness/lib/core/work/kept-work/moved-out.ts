/**
 * The folders of what trees set aside held that was no checkout's,
 * as kept work a sweep may take once past its days.
 *
 * A take of a tree set aside moves every file its checkout didn't
 * write to a folder of the tree's name in the kept-out folder, and
 * writes how many beside it (`../set-aside/take-one.ts`). That folder
 * is somebody's work no commit holds, and until 16 December nothing
 * ever took one. Here each is listed for the rule in `goes.ts`:
 *
 * - made when its record was last written, which each part of a tree
 *   moved into it writes anew, so a tree taken in parts counts from
 *   its last part; by the folder's own date only where no record
 *   stands, since a removal that failed part-way moves that date and
 *   would start its days again;
 * - named by the tree it came from, its folder's name less the eight
 *   characters setting it aside added, which a hypha that still lists
 *   that tree is known by;
 * - staying while the tree it came from still stands set aside, whose
 *   take may move more into it, while a process works in it, and
 *   where nothing can say whether one does.
 *
 * One goes under the mark a take of a tree makes
 * (`../set-aside/taken.ts`), so no take moves a file into a folder as
 * it goes, by a walk that starts in the kept-out folder and is told
 * the one name, and its record goes after it.
 */

import { lstatSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { join } from "node:path";
import { removeNamedIn } from "../../../internal/files/remove-tree.ts";
import { isOwnFolder } from "../set-aside/move-out.ts";
import { movedTo, type TakeAsk } from "../set-aside/take-one.ts";
import { marked } from "../set-aside/taken.ts";
import type { KeptWork } from "./goes.ts";

/** What the record of a folder's files is named, after the folder. */
const MOVED = ".moved";

/** What setting a tree aside adds to its name: a dash and eight hex characters. */
const ASIDE_SUFFIX = /-[0-9a-f]{8}$/;

/** Where the folders are, and what says a process works in one. */
export interface MovedOutAsk extends Pick<TakeAsk, "busyAmong"> {
	/** The folder trees are set aside whole in. */
	readonly dir: string;
	/** The folder beside it that what was no checkout's is moved out to. */
	readonly keptOut: string;
}

/** When `path` was last written, or nothing where nothing stands there. */
function writtenAt(path: string): number | undefined {
	return lstatSync(path, { throwIfNoEntry: false })?.mtimeMs;
}

/**
 * Why the folder `name` stays this run, or nothing: the tree it came
 * from still stands set aside, a process works in it, or the machine
 * can't say whether one does.
 */
async function staysFor(
	ask: MovedOutAsk,
	name: string,
): Promise<string | undefined> {
	if (isOwnFolder(join(ask.dir, name))) {
		return "the tree it was moved out of still stands set aside";
	}
	if (ask.busyAmong === undefined) {
		return "nothing was given to say whether a process works in it";
	}
	const real = realpathSync(join(ask.keptOut, name));
	const busy = await ask.busyAmong([real]);
	if (busy === undefined) {
		return "the machine can't say whether a process works in it";
	}
	return busy.has(real) ? "a process works in it" : undefined;
}

/** Remove the folder `name` and its record, under a take's mark. */
function take(keptOut: string, name: string): void {
	const mark = marked(keptOut);
	if (typeof mark === "string") throw new Error(mark);
	try {
		if (!isOwnFolder(keptOut)) {
			throw new Error(`${keptOut} is no folder of its own`);
		}
		removeNamedIn(keptOut, name);
		// Its count, which says nothing once the folder is gone.
		rmSync(join(keptOut, `${name}${MOVED}`), { force: true });
	} finally {
		mark.lift();
	}
}

/**
 * Every folder of moved-out files in `ask.keptOut`, as kept work; none
 * where the folder isn't one of its own or can't be listed. A take's
 * own folders, named with a dot, are no tree's.
 */
export function movedOutKept(ask: MovedOutAsk): KeptWork[] {
	if (!isOwnFolder(ask.keptOut)) return [];
	let names: string[];
	try {
		names = readdirSync(ask.keptOut, { withFileTypes: true })
			.filter((entry) => entry.isDirectory() && !entry.name.startsWith("."))
			.map((entry) => entry.name)
			.sort();
	} catch {
		// Unlisted, so nothing in it is counted or taken.
		return [];
	}
	return names.map((name) => {
		const folder = join(ask.keptOut, name);
		const moved = movedTo(folder);
		return {
			kind: "folder",
			name: folder,
			// No date at all, as of a folder gone since the listing, is no
			// number, which stays.
			madeAt: writtenAt(`${folder}${MOVED}`) ?? writtenAt(folder) ?? Number.NaN,
			tree: name.replace(ASIDE_SUFFIX, ""),
			...(moved === undefined
				? {}
				: { files: moved.files, bytes: moved.bytes }),
			staysFor: () => staysFor(ask, name),
			take: () => take(ask.keptOut, name),
		};
	});
}
