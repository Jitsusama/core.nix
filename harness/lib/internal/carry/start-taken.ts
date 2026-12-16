/**
 * The checkout a session was started in, as its own carry takes it.
 *
 * A session's carry takes the trees the work tool's records say it
 * holds, and with the last of its hypha's sessions those its hypha
 * lists (quest-trees-along.ts). The folder a person started it in is
 * on neither where it is a checkout of their own, so the carry took
 * nothing of it, and the session arrived without the branch it was
 * working on.
 *
 * So where that folder lies in a checkout that holds work of its own
 * and the carry can bring whole (start-folder.ts), it goes as one
 * more tree: bundled and patched where it stands, as any tree is, and
 * named in the done file at a place of its own in the work tool's
 * trees (start-placed.ts), where the arrival makes it and files it as
 * the session's, under the carry's own record, which no sweep or
 * release of the work tool's takes. On the machine it leaves no record is written for it and
 * none of its files, branches or settings changes: a record would
 * read to a sweep as the session's to remove, and the checkout is the
 * person's, with other sessions and other worktrees standing in it.
 * All that lands there is the loose objects git writes as the patch
 * of its changes is made, which nothing names and git's own tidying
 * takes. Settling judges the place the done file names, where nothing
 * stands on this machine, so it lets go of nothing and the checkout
 * stays.
 *
 * A checkout the carry can't bring whole keeps the session where it
 * is, saying why, where before the session left without it. A folder
 * in no such checkout, in one that goes by another road, or in one
 * that holds nothing of its own, changes nothing: the session goes as
 * it always did.
 */

import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { codesShown } from "../../mesh/one-line.ts";
import { automatedText } from "../automated.ts";
import { nameFor } from "./carry-away.ts";
import { withinHome } from "./handover.ts";
import { folderAt } from "./held-once.ts";
import {
	linkedSaid,
	type StartFolder,
	type StartPlaces,
	startFolderRead,
	startReads,
} from "./start-folder.ts";
import type { StartPlaced } from "./start-placed.ts";

/** The checkout a session was started in, as its carry takes it. */
export interface StartTaken extends StartPlaced {
	/** How many worktrees are linked to it, which stay where they are. */
	readonly linked: number;
}

/** Throws, saying why, where `read`, of the checkout `cwd` lies in, keeps its session here. */
function keptFor(cwd: string, read: StartFolder): void {
	if (read.kind !== "refused" && read.kind !== "unread") return;
	throw new Error(
		`the checkout this session was started in, ${codesShown(folderAt(cwd))}, ${read.kind === "refused" ? "can't go with it whole" : "couldn't be read"}, so nothing was carried: ${read.why}`,
	);
}

/**
 * What the carry of `session`, started in `cwd`, takes of the checkout
 * that folder lies in, by its folder: nothing where a tree among
 * `taken`, those it takes already, holds it, or where no carry takes
 * it so or it holds nothing of its own. Throws, saying why, where it
 * is a checkout the carry can't bring whole or can't read.
 */
export async function startTakenBy(
	session: string,
	cwd: string,
	taken: readonly string[],
	places: StartPlaces,
	exec: Exec = startReads(),
): Promise<StartTaken | undefined> {
	const real = folderAt(cwd);
	const holds = (tree: string) => {
		const folder = folderAt(tree);
		return real === folder || real.startsWith(`${folder}/`);
	};
	if (taken.some(holds)) return undefined;
	const read = await startFolderRead(exec, cwd, places);
	keptFor(cwd, read);
	if (read.kind !== "brought") return undefined;
	const place = join(places.trees, nameFor(read.folder, session));
	const { folder, linked, inside } = read;
	return { folder, place, linked, inside };
}

/** Every tree that goes with a session: its own, its hypha's, and its start folder. */
export function goesWith(gathered: {
	readonly trees: readonly string[];
	readonly along: readonly string[];
	readonly start?: StartTaken | undefined;
}): string[] {
	const { trees, along, start } = gathered;
	return [...trees, ...along, ...(start === undefined ? [] : [start.folder])];
}

/** What a session is told of the checkout it was started in, which its carry takes. */
export function saidOfStart(start: StartTaken, home: string): string {
	return `This session was started in a checkout of its own, ${codesShown(start.folder)}, on no record of the work tool's, so its carry takes it by its folder: its branch, its commits no remote has and its changes arrive as a tree of this session's own at ${codesShown(withinHome(start.place, home))}, where it starts. The checkout on the machine it left stays as it is${linkedSaid(start.linked)}.`;
}

/**
 * Tells the session through `note` that its carry takes the checkout
 * it was started in, and what stays, before its log is carried, so it
 * reads it where it arrives, and answers whether it was told, so a
 * carry that then doesn't go can say so; nothing where it takes none
 * or has no way to say it. A carry never stops for what it says.
 */
export async function tellOfStart(
	start: StartTaken | undefined,
	home: string,
	note: ((text: string) => void | Promise<void>) | undefined,
): Promise<boolean> {
	if (start === undefined || note === undefined) return false;
	try {
		await note(
			automatedText(
				"a carry took the checkout it was started in",
				saidOfStart(start, home),
			),
		);
		return true;
	} catch {
		// Said or not, the carry goes on.
		return false;
	}
}
