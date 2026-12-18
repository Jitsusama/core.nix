/**
 * A store real git made, for the fence's cases that run git through a
 * real bubblewrap in a git folder a machine keeps: a bare store with
 * three worktrees, a packed branch and one that isn't, the remote it
 * fetches from, a commit ahead of it, and a clone whose main checkout
 * commits.
 */

import { spawnSync } from "node:child_process";
import { join } from "node:path";

/** Where each part of a laid store is. */
export interface KeptStore {
	/** The bare store, with a packed branch `packed` and a loose one, `loose`. */
	readonly store: string;
	/** The store's remote, a commit ahead of it on `main`. */
	readonly remote: string;
	/** A clone of the remote, whose git folder is its `.git`. */
	readonly clone: string;
	/** The folder the store's worktrees `mine`, `other` and `third` are cut in. */
	readonly trees: string;
}

/**
 * `script` with git told to read no settings of the account's or the
 * machine's, and whom to commit as, so a case reads the same on every
 * machine and signs nothing.
 */
export const asGit = (script: string): string =>
	[
		"export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null",
		"export GIT_AUTHOR_NAME=someone GIT_AUTHOR_EMAIL=someone@example.com",
		"export GIT_COMMITTER_NAME=someone GIT_COMMITTER_EMAIL=someone@example.com",
		script,
	].join("\n");

/** A store laid under `base` by git itself, outside every fence. */
export function laidStore(base: string): KeptStore {
	const at: KeptStore = {
		store: join(base, "shared", "store.git"),
		remote: join(base, "remote.git"),
		clone: join(base, "clone"),
		trees: join(base, "trees"),
	};
	const steps = [
		`git init -q --bare -b main ${at.remote}`,
		`git init -q -b main ${at.clone}`,
		`git -C ${at.clone} commit -q --allow-empty -m first`,
		`git -C ${at.clone} push -q ${at.remote} main`,
		`git clone -q --bare ${at.remote} ${at.store}`,
		`git -C ${at.store} branch packed main`,
		`git -C ${at.store} pack-refs --all`,
		`git -C ${at.store} branch loose main`,
		`git -C ${at.store} worktree add -q -b third ${at.trees}/third main`,
		`git -C ${at.store} worktree add -q -b mine ${at.trees}/mine main`,
		`git -C ${at.store} worktree add -q -b other ${at.trees}/other main`,
		`git -C ${at.clone} commit -q --allow-empty -m second`,
		`git -C ${at.clone} push -q ${at.remote} main`,
	];
	const ran = spawnSync("sh", ["-ec", asGit(steps.join("\n"))], {
		encoding: "utf8",
	});
	if (ran.status !== 0) throw new Error(`no store was laid: ${ran.stderr}`);
	return at;
}
