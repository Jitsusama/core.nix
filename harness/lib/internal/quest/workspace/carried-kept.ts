/**
 * Putting a carried worktree's work aside before the machine's sweep
 * gives the tree back (`./carried-here.ts`, which says when).
 *
 * A tree a carry brought whose sessions have ended and that holds
 * work its remote lacks stood for good: nobody was left to push it,
 * and the sweep takes nothing that would lose work. On 18 December
 * 2026, 48 such trees stood on two cloud machines, each holding one
 * commit no remote had. So the work is
 * given a place of its own first, the way the tree sweep gives an
 * ended tree's one (`../../../core/work/sweep-put-aside.ts`): one
 * commit above the tree's HEAD under `refs/pi-aside/` in the
 * repository it was cut from, holding every change, every file never
 * added and what git ignores that no build makes again. Its parent
 * is the commit the tree stood at, so every commit its HEAD reached
 * is held with it.
 *
 * That repository reads it back before this answers: the ref names
 * the commit, by the checkout alone, and the commit stands above the
 * one the tree stood at. Where the work can't be kept so, the tree
 * and its index are as they were and no ref is left; where it was
 * kept and doesn't read back, the tree stands with its work staged
 * in it. Nothing here removes a tree.
 *
 * Known wrong: a ref is deleted thirty days on by the sweep's taking
 * of kept work, and only where its checkout was noted for that
 * (`extensions/work-integration/sweep-kept-work.ts`), which the taker
 * does as it is told what keeps the work.
 */

import { basename, dirname } from "node:path";
import type { Exec } from "../../../core/exec/index.ts";
import { SWEEP_NUMBERS } from "../../../core/work/sweep-numbers.ts";
import { putAside } from "../../../core/work/sweep-put-aside.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { messageOf } from "../../carry/message.ts";

/** How a give-back puts a worktree's work aside before the tree goes. */
export interface KeepFirst {
	/** Why the tree goes, which the commit that keeps its work says. */
	readonly why: string;
	/** The moment nothing of its work may have changed after. */
	readonly stillSince: number;
	/** The time now, in milliseconds since the epoch. */
	readonly now: number;
	/**
	 * Told what keeps the work, once its repository has read it back
	 * and before the tree is removed, so it is written down whatever
	 * follows.
	 */
	readonly kept: (aside: KeptAside) => void;
}

/** A worktree's work, kept in the repository it was cut from. */
export interface KeptAside {
	/** The ref that holds it there, under `refs/pi-aside/`. */
	readonly ref: string;
	/** The commit the ref names. */
	readonly commit: string;
	/** The checkout the ref is read in. */
	readonly checkout: string;
	/** How many files differ from the commit the tree stood at. */
	readonly files: number;
}

/** How long a ref that keeps a tree's work is kept, as a line says it. */
export const KEPT_DAYS = `${SWEEP_NUMBERS.keptWorkDays} days`;

/** The git folders of a worktree: its own, and its checkout's. */
interface Folders {
	readonly own: string;
	readonly shared: string;
}

/**
 * Puts the work of the worktree at `path` aside in the repository it
 * was cut from, whose git folders are `folders`, by the git `exec`
 * runs. Answers why the tree stands where the work couldn't be kept
 * or didn't read back, and nothing once it is kept and `keep.kept`
 * was told.
 */
export async function keptFirst(
	path: string,
	{ own, shared }: Folders,
	exec: Exec,
	keep: KeepFirst,
): Promise<string | undefined> {
	const checkout = basename(shared) === ".git" ? dirname(shared) : shared;
	const unkept = (why: string) =>
		`its work couldn't be put aside first, so it stands: ${oneLine(why)}`;
	let put: Awaited<ReturnType<typeof putAside>>;
	try {
		put = await putAside(exec, {
			tree: path,
			gitDir: own,
			main: checkout,
			path,
			why: keep.why,
			stillSince: keep.stillSince,
			now: keep.now,
		});
	} catch (error) {
		return unkept(messageOf(error));
	}
	if ("kept" in put) return unkept(put.kept);
	// The monitor a checkout's settings name is never run, as nowhere
	// in a give-back.
	const inCheckout = (...args: string[]) =>
		exec("git", ["-C", checkout, "-c", "core.fsmonitor=false", ...args]);
	const read = await inCheckout(
		"rev-parse",
		"--verify",
		"-q",
		`${put.ref}^{commit}`,
	);
	const above = await inCheckout(
		"merge-base",
		"--is-ancestor",
		put.head,
		put.ref,
	);
	if (
		read.code !== 0 ||
		read.stdout.trim() !== put.commit ||
		above.code !== 0
	) {
		return `its work was put aside as ${put.ref} in ${checkout}, which didn't read back there as the commit that holds it, so it stands, with that work staged in it`;
	}
	keep.kept({
		ref: put.ref,
		commit: put.commit,
		checkout,
		files: put.files,
	});
	return undefined;
}
