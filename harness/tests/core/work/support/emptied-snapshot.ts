/**
 * A snapshot the way the disk guard leaves one whose commit tracks a
 * file in a folder it empties: detached at its commit, with that one
 * tracked file deleted from it and not staged. For the cases of what
 * takes such a tree back and what still keeps it; the identity a
 * snapshot's record is written under, for a case that writes one; and
 * such a snapshot among the sweep's live records.
 */

import { mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { TreeMemory } from "../../../../lib/core/work/memory.ts";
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

/** The folder a commit of {@link snapshotHolding} keeps its file in. */
export const INSTALL = join("fixture", "node_modules");

/**
 * A snapshot named `name` among a sweep set-up's records, held by
 * `owner`, pinned at a commit of its own on main that holds one file
 * under a folder named `node_modules`.
 */
export async function snapshotHolding(
	setup: { main: string; state: string; memory: TreeMemory },
	name: string,
	owner: { pid: number; startedAt: number },
): Promise<{ tree: string; commit: string }> {
	mkdirSync(join(setup.main, INSTALL), { recursive: true });
	writeFileSync(join(setup.main, INSTALL, "test_module.js"), `// ${name}\n`);
	await git(setup.main, "add", "-f", join(INSTALL, "test_module.js"));
	await git(setup.main, "commit", "-q", "-m", `a fixture for ${name}`);
	const commit = (await git(setup.main, "rev-parse", "HEAD")).trim();
	const tree = join(setup.state, name);
	await git(setup.main, "worktree", "add", "-q", "--detach", tree, commit);
	setup.memory.remember({
		identity: snapshotAt(commit),
		path: tree,
		providerId: "git-worktree",
		owners: [owner],
	});
	return { tree, commit };
}

/** Empty the folder a tree's commit keeps a file in, as the guard does. */
export function emptied(tree: string): void {
	rmSync(join(tree, INSTALL), { recursive: true });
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
