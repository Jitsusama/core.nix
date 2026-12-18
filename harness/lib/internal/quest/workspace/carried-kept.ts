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
 * The checkout is noted first as one that holds kept work, so a ref
 * left by a keep that was stopped is still found and deleted when
 * its days are up; a checkout that can't be noted has nothing put
 * aside in it. The repository reads the keep back before this
 * answers: the ref names the commit, by the checkout alone, and the
 * commit stands above the one the tree stood at.
 *
 * A keep leaves the tree's index holding all of its work, staged,
 * which is what the taker's last look reads the tree against
 * ({@link movedSince}) and why git must be told to take a tree that
 * holds a file of it. So wherever the tree stands after all, its
 * index is put back as it was, with its times, and a later pass
 * keeps its work afresh:
 *
 * - The work can't be kept: nothing is left, by the keep's own undo.
 * - It doesn't read back: its ref is deleted and the index put back.
 * - The tree moved since, or git won't remove it: the index is put
 *   back, and the ref stays for its days, holding the work as the
 *   keep found it ({@link Kept.stands}).
 * - The pass was stopped part way, by its unit's clock or a kill:
 *   the next pass puts the index back as it ends that pass's mark
 *   ({@link stoppedKeepUndone}), and a ref that was made stays for
 *   its days.
 *
 * Nothing here removes a tree.
 *
 * Known wrong: a file git ignores that is written between the keep
 * and the removal is in no status, so it goes unkept, and nothing
 * holds a tree still between the last look and git's own removal
 * either, so a file written in that moment to a tree removed by
 * force goes too. A ref that
 * holds the work of a tree that then stood stays its thirty days
 * beside the ref a later keep makes, its objects shared. An index
 * put back after a pass was stopped has the time of that keep, not
 * its own, which is before any later listing.
 */

import {
	existsSync,
	lstatSync,
	lutimesSync,
	renameSync,
	rmSync,
	type Stats,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import type { Exec } from "../../../core/exec/index.ts";
import { SWEEP_NUMBERS } from "../../../core/work/sweep-numbers.ts";
import { INDEX_BEFORE, putAside } from "../../../core/work/sweep-put-aside.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { messageOf } from "../../carry/message.ts";
import { gitFolders } from "./git-folders.ts";

/** How a give-back puts a worktree's work aside before the tree goes. */
export interface KeepFirst {
	/** Why the tree goes, which the commit that keeps its work says. */
	readonly why: string;
	/** The moment nothing of its work may have changed after. */
	readonly stillSince: number;
	/** The time now, in milliseconds since the epoch. */
	readonly now: number;
	/**
	 * Notes `checkout` as one whose repository holds kept work, before
	 * anything is put aside there. Where it throws nothing is put
	 * aside and the tree stands.
	 */
	readonly begins: (checkout: string) => void;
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

/** A keep that held and read back, as the taker of its tree goes by it. */
export interface Kept {
	/** The commit the tree stood at as its work was kept. */
	readonly head: string;
	/** The commit that keeps its work, whose tree the index now holds. */
	readonly commit: string;
	/** How many files differ from the commit the tree stood at. */
	readonly files: number;
	/**
	 * `why` the tree stands after all, with what became of the keep:
	 * its index is put back as it was, and the ref stays.
	 */
	readonly stands: (why: string) => string;
}

/** How long a ref that keeps a tree's work is kept, as a line says it. */
export const KEPT_DAYS = `${SWEEP_NUMBERS.keptWorkDays} days`;

/** The times a file had. */
type Stamped = Pick<Stats, "atime" | "mtime">;

/**
 * Puts the index in the git folder `own` back from the copy a keep
 * left beside it, with the times `stamped` says it had: why it
 * couldn't, as where no copy stands, or nothing once it is back.
 * `stopped` says the keep's own run is over, so a lock on the index
 * is one its git left.
 */
function indexBack(
	own: string,
	stamped: Stamped | undefined,
	stopped = false,
): string | undefined {
	const copy = join(own, INDEX_BEFORE);
	const index = join(own, "index");
	if (!existsSync(copy)) return `no ${INDEX_BEFORE} stands beside it`;
	try {
		if (!lstatSync(copy).isFile()) {
			return `${INDEX_BEFORE} beside it is no plain file`;
		}
		if (stopped) rmSync(`${index}.lock`, { force: true });
		renameSync(copy, index);
		// Its time too: a later keep reads the index's own time for
		// whether the tree lay still.
		if (stamped) lutimesSync(index, stamped.atime, stamped.mtime);
		return undefined;
	} catch (error) {
		return oneLine(messageOf(error));
	}
}

/**
 * Undoes what a keep that was stopped part way left in the tree at
 * `path`, where its pass ran no more: the index it staged is put
 * back from the copy beside it and the lock its git left dropped.
 * Answers what it did, as a line says it, or nothing where no keep
 * of the tree was under way.
 */
export function stoppedKeepUndone(path: string): string | undefined {
	const folders = gitFolders(path);
	if (!folders || folders === "unread") return undefined;
	if (!existsSync(join(folders.own, INDEX_BEFORE))) return undefined;
	const why = indexBack(folders.own, undefined, true);
	return why === undefined
		? "the index a keep of its work had staged is put back as it was before that keep"
		: `the index a keep of its work had staged couldn't be put back, so every later keep of it is refused: ${why}`;
}

/**
 * Puts the work of the worktree at `path` aside in the repository it
 * was cut from, by the git `exec` runs. Answers why the tree stands
 * where its checkout couldn't be noted, the work couldn't be kept or
 * it didn't read back, the tree then as it was; and otherwise the
 * keep, once `keep.kept` was told, with the tree's index holding
 * all of its work.
 */
export async function keptFirst(
	path: string,
	exec: Exec,
	keep: KeepFirst,
): Promise<Kept | string> {
	const folders = gitFolders(path);
	if (!folders || folders === "unread") {
		return "its git folder couldn't be read to put its work aside";
	}
	const { own, shared } = folders;
	const checkout = basename(shared) === ".git" ? dirname(shared) : shared;
	try {
		keep.begins(checkout);
	} catch (error) {
		return `its checkout couldn't be noted as one that holds kept work, so nothing of it was put aside and it stands: ${oneLine(messageOf(error))}`;
	}
	const unkept = (why: string) =>
		`its work couldn't be put aside first, so it stands: ${oneLine(why)}`;
	let stamped: Stamped | undefined;
	let put: Awaited<ReturnType<typeof putAside>>;
	try {
		stamped = lstatSync(join(own, "index"));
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
	const { ref, commit, head, files } = put;
	// The monitor a checkout's settings name is never run, as nowhere
	// in a give-back.
	const inCheckout = (...args: string[]) =>
		exec("git", ["-C", checkout, "-c", "core.fsmonitor=false", ...args]);
	const read = await inCheckout(
		"rev-parse",
		"--verify",
		"-q",
		`${ref}^{commit}`,
	);
	const above = await inCheckout("merge-base", "--is-ancestor", head, ref);
	const unstaged = (): string => {
		const back = indexBack(own, stamped);
		return back === undefined
			? "its index is put back as it was"
			: `its work stands staged in it, since its index couldn't be put back: ${back}`;
	};
	if (read.code !== 0 || read.stdout.trim() !== commit || above.code !== 0) {
		// Only where it still names that commit, so nothing else goes.
		const dropped = await inCheckout("update-ref", "-d", ref, commit);
		const left =
			dropped.code === 0
				? "that ref is deleted"
				: "that ref couldn't be deleted and stays there for its days";
		return `its work was put aside as ${ref} in ${checkout}, which didn't read back there as the commit that holds it, so it stands: ${left}, and ${unstaged()}`;
	}
	keep.kept({ ref, commit, checkout, files });
	return {
		head,
		commit,
		files,
		stands: (why) =>
			`${why}; its work as it then was is kept, for ${KEPT_DAYS}, by the ref said before this, and ${unstaged()}`,
	};
}

/**
 * Why the worktree `git` runs in is no longer as the keep `kept`
 * found it, or nothing where it is: its HEAD at the commit it stood
 * at, its index holding the tree the keep's commit holds, and no
 * file of it unlike that index or never added. Asked after the keep
 * has read back and before the tree is removed, since nothing holds
 * a tree still meanwhile. It writes nothing.
 */
export async function movedSince(
	git: (...args: string[]) => ReturnType<Exec>,
	{ head, commit }: Pick<Kept, "head" | "commit">,
): Promise<string | undefined> {
	const since = "as its work was put aside";
	const at = await git("rev-parse", "--verify", "-q", "HEAD^{commit}");
	if (at.code !== 0 || at.stdout.trim() !== head) {
		return `its HEAD moved ${since}, or git couldn't say where it stands`;
	}
	const same = await git("diff-index", "--cached", "--quiet", commit, "--");
	if (same.code !== 0) {
		return `its index changed ${since}, or git couldn't compare it`;
	}
	const status = await git(
		"--no-optional-locks",
		"status",
		"--porcelain=v1",
		"-z",
		"--no-renames",
		"--untracked-files=all",
		"--ignore-submodules=none",
	);
	if (status.code !== 0) {
		return `git couldn't say whether a file of it was written ${since}`;
	}
	// Each entry is two letters, a space and a name: the second letter
	// says how the file differs from the index, a blank that it doesn't.
	const written = status.stdout
		.split("\0")
		.some((entry) => entry !== "" && entry[1] !== " ");
	return written ? `a file of it was written ${since}` : undefined;
}
