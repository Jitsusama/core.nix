/**
 * The read of a tree set aside whole that runs no git: what it holds,
 * and which of its files are its checkout's.
 *
 * Git can't be asked, since it won't run there, so the tree's own
 * dates and the repository's own objects are read. A file is its
 * checkout's only where both hold (XL4N3E, 16 December):
 *
 * - It was written inside the checkout's minutes. A cut writes the
 *   tree's `.git` first and its files after, and setting the tree aside
 *   keeps that `.git`, dated as it was, as `.git-was`: its date is when
 *   the checkout began, and a checkout's file is written from then to
 *   `checkoutMinutes` on. One dated before it is no writing of this
 *   checkout's, as where `git worktree repair` wrote the `.git` again
 *   days into the work; one dated after it is work, or git's own later
 *   writing, which nothing here can tell apart.
 * - Where the repository the tree was cut from can be read, it holds
 *   the file's blob (`held-blobs.ts`). A file somebody wrote or changed
 *   in the tree's first minutes fails here.
 *
 * Every other file is one the taker moves out before the rest goes.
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
 *
 * Known wrong: where no repository can be read (it is gone, or names
 * its objects by SHA-256) the dates alone decide, so a file written or
 * changed in such a tree's first minutes goes with it; a checkout that
 * took longer than its minutes has its later files moved out though
 * they are its own, so a tree of a heavy checkout's size is mostly moved, not
 * removed; and a file git itself wrote later, as a rebase does, is
 * moved out though it is committed.
 */

import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { pathInTree } from "../plain-file.ts";
import { oneLine } from "../stranded.ts";
import { SWEEP_NUMBERS } from "../sweep-numbers.ts";
import { bytesOf, entriesUnder } from "./folders.ts";
import { blobName, type HeldBlobs } from "./held-blobs.ts";

/** The name a tree set aside keeps its `.git` under. */
export const GIT_WAS = ".git-was";

/** How many files are named before the thread is let go for a moment. */
const HASHED_AT_ONCE = 64;

/** How many bytes are hashed before it is let go, whatever the count. */
const HASHED_BYTES_AT_ONCE = 8 * 1024 * 1024;

/** {@link SWEEP_NUMBERS.hashedFileMb} in bytes. */
const HASHED_MOST = SWEEP_NUMBERS.hashedFileMb * 1024 * 1024;

/** What the read of one tree set aside found. */
export interface SetAsideRead {
	/** The entries that aren't folders. */
	files: number;
	bytes: number;
	/** When the newest thing in it, the tree's own folder included, was written. */
	newestMs: number;
	/**
	 * When the newest of its files was written, its folders left out:
	 * moving a file out of a tree redates the folder it lay in, and no
	 * file beside it.
	 */
	newestFileMs: number;
	/** When its checkout began, where its `.git-was` says. */
	checkoutMs?: number;
	/** The files written inside the checkout's minutes, by their paths in the tree, in order. */
	within: string[];
	/** The files written before or after them, in order: no checkout's. */
	outside: string[];
	/**
	 * Each file of `within` as it was seen: when it was written, its
	 * length and its inode. A second read that sees the same of each
	 * shows nothing was written between the two.
	 */
	seen: Map<string, string>;
	/** Why it can't be read as a checkout at all, where it can't. */
	whole?: string;
}

/** When an entry was last written: its content or its entry, whichever is later. */
function writtenAt(seen: { mtimeMs: number; ctimeMs: number }): number {
	return Math.max(seen.mtimeMs, seen.ctimeMs);
}

/**
 * Why the tree at `tree` can't be read as a checkout, by what stands
 * at its top, or nothing: two looks, with no walk of it.
 */
export async function wholeByItsTop(tree: string): Promise<string | undefined> {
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
 * Read the tree set aside at `tree`: count it, date it, and tell the
 * files written within `slackMs` of the start of its checkout from
 * those written before or after. Throws where part of it can't be
 * read.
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
		newestFileMs: 0,
		within: [],
		outside: [],
		seen: new Map(),
	};
	const whole = await wholeByItsTop(tree);
	if (whole === undefined) {
		read.checkoutMs = (await lstat(join(tree, GIT_WAS))).mtimeMs;
	} else {
		read.whole = whole;
	}
	for await (const { path, seen } of entriesUnder(tree)) {
		read.bytes += bytesOf(seen);
		read.newestMs = Math.max(read.newestMs, writtenAt(seen));
		// A second `.git` kept, file or folder: release keeps a tree's
		// `.git` under such a name where a `.git-was` already stood.
		if (!path.includes("/") && path.startsWith(`${GIT_WAS}-`)) {
			read.whole ??=
				"it kept more than one `.git-was`, so which names its repository can't be told";
		}
		if (seen.isDirectory()) {
			if (path.endsWith("/.git")) {
				// Whatever ran in the tree named the folders on the way.
				read.whole ??= `it holds a repository of its own at ${oneLine(path)}, whose commits may live nowhere else`;
			}
			continue;
		}
		read.files += 1;
		const written = writtenAt(seen);
		read.newestFileMs = Math.max(read.newestFileMs, written);
		if (path === GIT_WAS || read.checkoutMs === undefined) continue;
		if (written < read.checkoutMs || written > read.checkoutMs + slackMs) {
			read.outside.push(path);
			continue;
		}
		read.within.push(path);
		read.seen.set(path, `${written} ${seen.size} ${seen.ino}`);
	}
	read.within.sort();
	read.outside.sort();
	return read;
}

/** The files of one tree, told apart. */
export interface Checkouts {
	/** Its checkout's files, which go with it. */
	mine: string[];
	/** Every other, which is moved out first. */
	out: string[];
	/** Why the telling was given up part way, where the run was told to stop. */
	stopped?: string;
}

/**
 * The files of the tree at `tree`, as `read` found them, told apart:
 * its checkout's are those written inside the checkout's minutes
 * whose blob `blobs` holds, or all written inside them where no
 * repository stood to read. A file longer than `mostBytes` isn't
 * hashed and is no checkout's, as is one a link now stands on the way
 * to, and whatever is neither a file nor a link. `until` is asked each
 * time the thread is let go, and what it answers ends the telling.
 */
export async function checkoutsOf(
	tree: string,
	read: SetAsideRead,
	blobs: HeldBlobs | undefined,
	until?: () => string | undefined,
	mostBytes: number = HASHED_MOST,
): Promise<Checkouts> {
	if (blobs === undefined)
		return { mine: [...read.within], out: [...read.outside] };
	const mine: string[] = [];
	const out = [...read.outside];
	let files = 0;
	let bytes = 0;
	for (const path of read.within) {
		// Each name is a file read whole, on the thread a call watch shares.
		if (files === HASHED_AT_ONCE || bytes >= HASHED_BYTES_AT_ONCE) {
			files = 0;
			bytes = 0;
			await new Promise((next) => setImmediate(next));
			const stopped = until?.();
			if (stopped !== undefined) return { mine: [], out: [], stopped };
		}
		const at = pathInTree(tree, path);
		const named = at === undefined ? undefined : blobName(at, mostBytes);
		files += 1;
		bytes += named?.bytes ?? 0;
		if (named !== undefined && blobs.holds(named.name)) mine.push(path);
		else out.push(path);
	}
	return { mine, out: out.sort() };
}
