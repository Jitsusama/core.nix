/**
 * The folders a carry's walk of a scratch reads, each through no
 * link: the scratch's own entries, and the quest's folder apart,
 * under the cache's own workspaces, where the scratch lies under
 * another root (scratch-packed.ts walks both); and the trees a
 * carry left in the scratch, which no walk names.
 */

import type { Dirent } from "node:fs";
import { lstat, readdir, realpath } from "node:fs/promises";
import { basename, join, relative, sep } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { cacheWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { messageOf } from "./message.ts";
import { type Stayed, WHY } from "./scratch-goes.ts";
import type { Apart } from "./scratch-going.ts";

/** Why a file or folder that couldn't be read stays. */
export function unread(error: unknown): string {
	return `it couldn't be read (${errnoOf(error) ?? messageOf(error)})`;
}

/** The entries of `folder` by name, or nothing where it is no folder. */
export async function entriesOf(folder: string): Promise<Dirent[] | undefined> {
	try {
		const at = await lstat(folder);
		if (!at.isDirectory()) return undefined;
		const entries = await readdir(folder, { withFileTypes: true });
		return entries.sort((a, b) => (a.name < b.name ? -1 : 1));
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return undefined;
		throw error;
	}
}

/**
 * Why a scratch that is there and is no folder stays whole, a link
 * to one too, since no link is followed. Nothing where it isn't
 * there. Asked once its entries were asked for and none answered, so
 * a folder met here came since.
 */
export async function whyNoFolder(
	scratch: string,
): Promise<string | undefined> {
	try {
		const at = await lstat(scratch);
		if (at.isSymbolicLink()) return WHY.link;
		return at.isDirectory() ? WHY.moved : WHY.noFolder;
	} catch (error) {
		return errnoOf(error) === "ENOENT" ? undefined : unread(error);
	}
}

/**
 * The quest's folder under the cache's own workspaces, where the
 * scratch lies under another root, and its entries by name; or what
 * stays of it whole: the folder where it is a link to anywhere but
 * the scratch, since no link is followed, is no folder, or can't be
 * read. Nothing stays where it isn't there, holds nothing, or is the
 * scratch by another name. A case names its own folder as `apart`.
 */
export async function apartOf(packing: {
	readonly scratch: string;
	readonly apart?: string | undefined;
}): Promise<(Apart & { readonly entries: readonly Dirent[] }) | Stayed[]> {
	const { scratch } = packing;
	const named = packing.apart ?? join(cacheWorkspacesRoot(), basename(scratch));
	try {
		const root = await realpath(named);
		if (root === (await realpath(scratch).catch(() => scratch))) return [];
		if ((await lstat(named)).isSymbolicLink()) {
			return [{ path: named, why: WHY.link }];
		}
		const entries = await entriesOf(root);
		if (entries === undefined) return [{ path: named, why: WHY.noFolder }];
		return { root, named, entries };
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return [];
		return [{ path: `${named}/`, why: unread(error) }];
	}
}

/**
 * Each tree of `packing.left`, those a carry was given and left
 * where they stood, that stands in the scratch, as one that stays
 * and is needed: nothing of it went by a bundle, and the carry
 * didn't look whether anything in it was changed. The walk names none
 * of them, since it would name one only where it reached it and found
 * a `.git` there: it stops at a folder that stays by its name, as the
 * quest's temporary folder and build output do, counting that folder
 * as made again, and it packs a folder git reads no tree in. One
 * that is gone stays nowhere; one that can't be looked at is named.
 */
export async function leftIn(packing: {
	readonly scratch: string;
	readonly left?: readonly string[] | undefined;
}): Promise<Stayed[]> {
	const within = join(packing.scratch, sep);
	const stayed: Stayed[] = [];
	for (const tree of packing.left ?? []) {
		if (!tree.startsWith(within)) continue;
		let folder = true;
		try {
			folder = (await lstat(tree)).isDirectory();
		} catch (error) {
			const code = errnoOf(error);
			if (code === "ENOENT" || code === "ENOTDIR") continue;
		}
		const path = relative(packing.scratch, tree).split(sep).join("/");
		stayed.push({
			path: folder ? `${path}/` : path,
			why: WHY.left,
			needed: true,
		});
	}
	return stayed;
}
