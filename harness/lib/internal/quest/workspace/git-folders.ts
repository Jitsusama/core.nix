/**
 * Where git keeps a tree: its own git folder, and the one it shares
 * with the checkout that cut it. Read from the tree's files alone,
 * following no link and running no git, since a carried tree's
 * judging asks it before any git reads the tree
 * (`./carried-here.ts`), and a keep of its work writes there
 * (`./carried-kept.ts`).
 */

import { lstatSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

/** The git folders of a tree: its own, and its checkout's. */
export interface GitFolders {
	readonly own: string;
	readonly shared: string;
}

/**
 * The folders git keeps the tree at `path` in: its own, and the one
 * it shares with the checkout that cut it, which is its own where
 * none did. Nothing where no `.git` stands there, and `unread` where
 * one stands that is no folder and no plain file, or names no folder,
 * or where what names the shared folder is no plain file.
 */
export function gitFolders(path: string): GitFolders | "unread" | undefined {
	const dot = join(path, ".git");
	let own = dot;
	try {
		if (!lstatSync(dot).isDirectory()) {
			const said = plainly(dot);
			const named = said ? /^gitdir: (.+)$/m.exec(said)?.[1] : undefined;
			if (!named) return "unread";
			own = resolve(path, named.trim());
		}
	} catch {
		// Nothing git reads stands there.
		return undefined;
	}
	const shared = plainly(join(own, "commondir"));
	if (shared === false) return "unread";
	// No such file: no checkout cut it, and its folder is its own.
	return {
		own,
		shared: shared === undefined ? own : resolve(own, shared.trim()),
	};
}

/**
 * What the plain file at `file` says: nothing where nothing stands
 * there, and `false` where what stands is no plain file or can't be
 * read. A link is never followed, lest another's folder be read, and
 * a pipe never opened, since its read waits for a writer.
 */
function plainly(file: string): string | false | undefined {
	try {
		if (!lstatSync(file).isFile()) return false;
	} catch {
		// Nothing stands there.
		return undefined;
	}
	try {
		return readFileSync(file, "utf8");
	} catch {
		// It stands and couldn't be read.
		return false;
	}
}
