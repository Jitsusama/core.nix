/**
 * A snapshot the way the disk guard leaves one whose commit tracks a
 * file in a folder it empties: detached at its commit, with that one
 * tracked file deleted from it and not staged. For the cases of what
 * takes such a tree back and what still keeps it; and the identity a
 * snapshot's record is written under, for a case that writes one.
 */

import { realpathSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import {
	type TreeIdentity,
	treeIdentity,
} from "../../../../lib/core/work/tree.ts";
import { freshRepo, git } from "../../../support/git-fixture.ts";

/**
 * The identity the broker gives a snapshot of the local repository
 * pinned at `commit`, so a record's pin is read back from the key it
 * really writes.
 */
export function snapshotAt(commit: string): TreeIdentity {
	return treeIdentity({
		intent: "snapshot",
		repo: { key: "local:repo" },
		purpose: "review",
		commit,
	});
}

/** Where an emptied snapshot and its repository are, and its commit. */
export interface EmptiedSnapshot {
	readonly local: string;
	readonly tree: string;
	readonly commit: string;
}

/**
 * A fresh repository named `name`, pushed onto `made` for its test to
 * dispose of, with a snapshot detached at a commit that holds one
 * file, which is then deleted from the snapshot and not staged.
 */
export async function emptiedSnapshot(
	name: string,
	made: string[],
): Promise<EmptiedSnapshot> {
	const local = await freshRepo(name);
	made.push(local);
	await writeFile(`${local}/test_module.js`, "// tracked\n");
	await git(local, "add", "test_module.js");
	await git(local, "commit", "-q", "-m", "a fixture");
	const commit = (await git(local, "rev-parse", "HEAD")).trim();
	const tree = `${realpathSync(local)}/.wt/read`;
	await git(local, "worktree", "add", "-q", "--detach", tree, commit);
	await rm(`${tree}/test_module.js`);
	return { local, tree, commit };
}
