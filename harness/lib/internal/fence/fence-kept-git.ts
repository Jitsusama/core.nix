/**
 * What the agent fence lays in each git folder a machine keeps
 * (`fence-machine-keeps.ts`), past its settings, hooks and `info`.
 *
 * Those four bound read-only left the folder's top writable, and no
 * bind closes a name not yet there: a command could make a `commondir`
 * in the top, which sends git run outside the fence to the settings and
 * hooks of whatever folder it names. Laying the name first is no way
 * out. An empty `commondir` stops every git in the store ("failed to
 * read"), and one saying `.` is a file written into a store the
 * machine's own units read, which each guard of this package that
 * refuses a checkout holding a `commondir` would take for a plant. So
 * the top is bound read-only whole, as a repository home's git folder
 * and a worktree's shared one are (`fence-git-root.ts`), with what a
 * commit and a fetch write bound back writable (`GIT_WRITTEN`), and its
 * `worktrees`, where a fenced `git worktree add` makes a tree's own git
 * folder. In each worktree's git folder already there, what sends git
 * elsewhere (`WORKTREE_LINKS`) is bound read-only, and the folders
 * above pinned (`fence-pins.ts`), so none is moved aside for another.
 * One git didn't finish, or didn't make, is read-only whole.
 *
 * What that costs a fenced command, and the way round each. Git writes
 * each file of the top by a new `.lock` renamed over it, so in a kept
 * store's own top `HEAD`, `index`, `packed-refs`, `FETCH_HEAD` and
 * `shallow` are refused:
 *
 * - A commit in the store's own main checkout, and a fetch run in the
 *   store itself, fail. Run them from a worktree, whose own git folder
 *   holds its `HEAD`, `index` and `FETCH_HEAD`.
 * - `git pack-refs`, deleting a packed branch or tag, pruning a packed
 *   ref and a fetch that moves the store's shallow line fail, and are
 *   told the route (`fence-git-route.ts`): the work tool, whose git pi
 *   runs in its own process, outside the fence of each command. A commit
 *   to a branch that is packed passes, with git's error for the
 *   `packed-refs.lock` it couldn't make on stderr.
 * - `git worktree remove` of a worktree that was there when the
 *   command began takes the tree's files and then fails on its git
 *   folder, whose links are mounts, leaving an entry a `git worktree
 *   prune` outside clears. A tree is given back through the work tool
 *   instead. One the same command made is its to remove.
 * - `git lfs` and `git rerere` in a store that holds no `lfs` or
 *   `rr-cache` yet fail to make one (`MADE_AT_NEED`).
 *
 * Where a node starts a whole pi inside one fence (`fence-run.ts`), the
 * work tool's git runs inside it too and is refused the same: its
 * fetch in a kept store's own top, its packing of refs, and the giving
 * back of a tree that was there before that pi began.
 *
 * Not closed: a worktree a command makes is the command's, links and
 * all, until the next fence is laid, and so is a tree's own `.git`
 * file; an entry of `worktrees` that is a link can't be bound over.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { DISK, type Disk } from "./fence-disk.ts";
import { GIT_WRITTEN, WORKTREE_LINKS } from "./fence-git-code.ts";
import { below, closes, mountsOf } from "./fence-pins.ts";

/** Where a repository keeps its worktrees' own git folders. */
const WORKTREES = "worktrees";

/** bubblewrap's arguments binding `path` over itself under `flag`. */
const bound = (flag: string, path: string) => [flag, path, path];

/**
 * Whether `own`, a folder in a repository's `worktrees`, is a
 * worktree's git folder as git leaves it: its `commondir` and `gitdir`
 * plain files, and its `config.worktree` one or not there.
 */
function finished(own: string, disk: Disk): boolean {
	const [commondir, gitdir, config] = WORKTREE_LINKS.map((name) =>
		disk.kind(join(own, name)),
	);
	return (
		commondir === "file" &&
		gitdir === "file" &&
		(config === "file" || config === undefined)
	);
}

/** The folders in `worktrees`, each a worktree's own git folder or meant as one. */
function ownFolders(worktrees: string, disk: Disk): string[] {
	if (disk.kind(worktrees) !== "folder") return [];
	return disk
		.entries(worktrees)
		.map((name) => join(worktrees, name))
		.filter((own) => disk.kind(own) === "folder");
}

/**
 * bubblewrap's arguments for the git folders a machine keeps, laid
 * after `laid`: each one's top read-only, what git writes and its
 * `worktrees` bound back, and in each worktree's own git folder there
 * what sends git elsewhere read-only, or the whole of one git didn't
 * finish. A finished one is pinned here, bound over itself before its
 * links, rather than left to `pinnedAbove`, which would search every
 * mount for each: 70 worktrees then cost a command 70 ms. A folder the last mount of `laid` to hold it already closes
 * is left as that keeps it, which is no wider: a repository home's, or
 * a bare repository's beneath the working folder.
 */
export function keptGitArgs(
	gitFolders: readonly string[],
	disk: Disk,
	laid: readonly string[],
): string[] {
	const mounts = mountsOf(laid);
	const closedBefore = (git: string) => {
		const holder = mounts
			.filter(({ to }) => to !== undefined && (to === git || below(git, to)))
			.at(-1);
		return holder !== undefined && closes(holder);
	};
	return gitFolders
		.filter((git) => disk.kind(git) === "folder" && !closedBefore(git))
		.flatMap((git) => [
			...bound("--ro-bind", git),
			...[...GIT_WRITTEN, WORKTREES]
				.map((name) => join(git, name))
				.filter((path) => disk.kind(path) === "folder")
				.flatMap((path) => bound("--bind", path)),
			...ownFolders(join(git, WORKTREES), disk).flatMap((own) =>
				finished(own, disk)
					? [
							...bound("--bind", own),
							...WORKTREE_LINKS.map((name) => join(own, name))
								.filter((path) => disk.kind(path) === "file")
								.flatMap((path) => bound("--ro-bind", path)),
						]
					: bound("--ro-bind", own),
			),
		]);
}

/**
 * What git makes in a git folder's top at need, which a read-only top
 * would refuse it: where a commit from a worktree logs a branch, which
 * a bare store has none of until then, and where `git worktree add`
 * makes a tree's own git folder. Not `lfs` or `rr-cache`: git takes a
 * `rr-cache` that is there for a wish to record resolutions, and a
 * store that keeps neither yet is refused them inside.
 */
const MADE_AT_NEED = ["logs", WORKTREES] as const;

/**
 * Made in the kept git folder `git` before a command could make it:
 * the folders git makes in its top at need (`MADE_AT_NEED`), since the
 * top is read-only inside, and an empty `config.worktree`, which reads
 * to git as none, in each worktree's git folder that has none, since
 * nothing can be bound where nothing is. What can't be made is left,
 * as `madeFirst` leaves it.
 */
export function worktreesMadeFirst(git: string): void {
	const worktrees = join(git, WORKTREES);
	const tried = (make: () => void) => {
		try {
			make();
		} catch {
			// There already, made by another session meanwhile, or not this
			// account's to write, where no command of its can make it either.
		}
	};
	for (const name of MADE_AT_NEED) {
		const folder = join(git, name);
		if (DISK.kind(folder) === undefined) tried(() => mkdirSync(folder));
	}
	for (const own of ownFolders(worktrees, DISK)) {
		if (!finished(own, DISK)) continue;
		// Never through a link laid since, nor over a file made since.
		tried(() =>
			writeFileSync(join(own, "config.worktree"), "", { flag: "wx" }),
		);
	}
}

/**
 * Whether pi's own file tools are refused a write to `path` for the
 * kept git folder `git`, there yet or not: the folder itself, all in
 * its top but what the fence binds back writable, and in its
 * `worktrees` what sends each tree's git elsewhere.
 */
export function keptGitRefusesWrite(path: string, git: string): boolean {
	if (path === git) return true;
	if (!below(path, git)) return false;
	const [part = "", , link = ""] = relative(git, path).split(sep);
	const among = (names: readonly string[], name: string) =>
		names.includes(name);
	return part === WORKTREES
		? among(WORKTREE_LINKS, link)
		: !among(GIT_WRITTEN, part);
}
