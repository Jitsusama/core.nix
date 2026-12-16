/**
 * The read of a tree set aside whole that runs no git: what it holds,
 * and whether that is a checkout's files alone.
 *
 * Git can't be asked, since it won't run there, so the tree's own
 * dates are read. A cut writes the tree's `.git` first and its files
 * after, and setting the tree aside keeps that `.git`, dated as it
 * was, as `.git-was`: its date is when the checkout began. A file
 * written within a few minutes of it (`checkoutMinutes`) is the
 * checkout's writing. One written later is a checkout's only where
 * the repository the tree was cut from holds its blob
 * (`held-blobs.ts`); every other is work nothing else holds.
 *
 * A file's date is the later of when its content and its entry last
 * changed: a copy that keeps dates, or a clock set back, leaves a
 * content date from before the checkout on a file that came after it,
 * and the entry's date is the kernel's alone to write.
 *
 * Some trees can't be read this way at all, and stay whole: one with
 * no `.git-was` to date its checkout by, one whose `.git-was` is a
 * folder or that holds a `.git` folder deeper in, each a repository
 * whose commits may live nowhere else, one that still holds a `.git`
 * and so may still name git's entry, and one that kept a second
 * `.git-was`, where which of them names its repository can't be told.
 */

import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { bytesOf, entriesUnder } from "./folders.ts";
import { blobName, type HeldBlobs } from "./held-blobs.ts";

/** The name a tree set aside keeps its `.git` under. */
export const GIT_WAS = ".git-was";

/** How many files are named before the thread is let go for a moment. */
const HASHED_AT_ONCE = 64;

/** What the read of one tree set aside found. */
export interface SetAsideRead {
	/** The entries that aren't folders. */
	files: number;
	bytes: number;
	/** When the newest thing in it, the tree's own folder included, was written. */
	newestMs: number;
	/** When its checkout began, where its `.git-was` says. */
	checkoutMs?: number;
	/** The files written past the checkout's minutes, by their paths in the tree, in order. */
	later: string[];
	/** Why it can't be read as a checkout at all, where it can't. */
	whole?: string;
}

/** When an entry was last written: its content or its entry, whichever is later. */
function writtenAt(seen: { mtimeMs: number; ctimeMs: number }): number {
	return Math.max(seen.mtimeMs, seen.ctimeMs);
}

/** Why the tree at `tree` can't be read as a checkout, by what stands at its top, or nothing. */
async function unreadableWhy(tree: string): Promise<string | undefined> {
	const at = async (name: string) => {
		try {
			return await lstat(join(tree, name));
		} catch {
			// Nothing by that name.
			return undefined;
		}
	};
	if ((await at(".git")) !== undefined) {
		return "it still holds a `.git`, so it may still name git's entry for it";
	}
	const was = await at(GIT_WAS);
	if (was?.isDirectory()) {
		return "its `.git-was` is a folder, a repository of its own whose commits may live nowhere else";
	}
	if (!was?.isFile()) {
		return "it holds no `.git-was` file to say when its checkout began";
	}
	return undefined;
}

/**
 * Read the tree set aside at `tree`: count it, date it, and name the
 * files written more than `slackMs` past the start of its checkout.
 * Throws where part of it can't be read.
 */
export async function readSetAside(
	tree: string,
	slackMs: number,
): Promise<SetAsideRead> {
	const top = await lstat(tree);
	const read: SetAsideRead = {
		files: 0,
		bytes: bytesOf(top),
		newestMs: writtenAt(top),
		later: [],
	};
	const whole = await unreadableWhy(tree);
	if (whole === undefined) {
		read.checkoutMs = (await lstat(join(tree, GIT_WAS))).mtimeMs;
	} else {
		read.whole = whole;
	}
	for await (const { path, seen } of entriesUnder(tree)) {
		read.bytes += bytesOf(seen);
		read.newestMs = Math.max(read.newestMs, writtenAt(seen));
		if (seen.isDirectory()) {
			if (path.endsWith("/.git")) {
				read.whole ??= `it holds a repository of its own at ${path}, whose commits may live nowhere else`;
			}
			continue;
		}
		read.files += 1;
		if (!path.includes("/") && path.startsWith(`${GIT_WAS}-`)) {
			read.whole ??=
				"it kept more than one `.git-was`, so which names its repository can't be told";
		}
		if (path === GIT_WAS || read.checkoutMs === undefined) continue;
		if (writtenAt(seen) > read.checkoutMs + slackMs) read.later.push(path);
	}
	read.later.sort();
	return read;
}

/**
 * The files among `later`, each a path in `tree`, that are no
 * checkout's: those whose blob `blobs` doesn't hold, every one where
 * no repository stood to read, and whatever is neither a file nor a
 * link.
 */
export async function notCheckouts(
	tree: string,
	later: readonly string[],
	blobs: HeldBlobs | undefined,
): Promise<string[]> {
	if (blobs === undefined) return [...later];
	const unheld: string[] = [];
	for (const [at, path] of later.entries()) {
		// Each name is a file read whole, on the thread a call watch shares.
		if (at % HASHED_AT_ONCE === HASHED_AT_ONCE - 1) {
			await new Promise((next) => setImmediate(next));
		}
		const name = blobName(join(tree, path));
		if (name === undefined || !blobs.holds(name)) unheld.push(path);
	}
	return unheld;
}
