/**
 * A tree's folder looked at once its release has answered: the word a
 * broker's release fails by where the folder still stands, and what
 * such a folder holds at its top, for whoever says so.
 *
 * A provider's answer was taken on trust: a release of a clean tree
 * answered as done on a cloud machine while its folder stood whole, 71
 * GB of it, and the tool said «Released» of it. Only the folder says
 * whether a tree went.
 */

import { existsSync, readdirSync } from "node:fs";
import { count } from "../../ui/count.ts";

/**
 * Thrown by a broker's release where the tree's provider answered as
 * done and its folder still stands. Thrown inside the removal, so the
 * tree's records are put back as they stood and its session holds it
 * still: the record is all a second release finds the tree by. The
 * message is the cause alone, for a caller that names the tree itself.
 */
export class FolderStands extends Error {
	/** Where the folder stands. */
	readonly path: string;
	/** The provider that answered as done. */
	readonly providerId: string;

	constructor(path: string, providerId: string) {
		super(
			`its provider, ${providerId}, answered the release as done and left its folder standing`,
		);
		this.name = "FolderStands";
		this.path = path;
		this.providerId = providerId;
	}
}

/** Whether anything a path reaches still stands at `path`. */
export function folderStands(path: string): boolean {
	return existsSync(path);
}

/**
 * What the folder at `path` holds at its top, to follow its path in a
 * sentence: how many entries, and whether a `.git` is among them, which
 * says the checkout is whole. One reading of one folder, never a walk:
 * what a standing tree weighs can take minutes to count, and reads its
 * whole disk to do it.
 */
export function holdsAtTop(path: string): string {
	let names: string[];
	try {
		names = readdirSync(path);
	} catch {
		// Unreadable, or gone since it was seen: said as not listed.
		return "which couldn't be listed";
	}
	if (names.length === 0) return "holding nothing";
	const git = names.includes(".git") ? ", its .git among them" : "";
	return `holding ${count(names.length, "entry", "entries")} at its top${git}`;
}
