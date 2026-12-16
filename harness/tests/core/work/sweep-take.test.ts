/**
 * What the sweep reads of a tree it has moved aside, just before the
 * tree goes, against real git: the last look there is, since nothing
 * after it asks git whether the tree may be removed.
 */

import { execFile } from "node:child_process";
import { realpathSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import { afterEach, describe, expect, it } from "vitest";
import { whyGitKeeps } from "../../../lib/core/work/sweep-take.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

const exec = (command: string, args: readonly string[]) =>
	new Promise<{ code: number; stdout: string; stderr: string }>((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code:
					error === null ? 0 : typeof error.code === "number" ? error.code : 1,
				stdout: stdout ?? "",
				stderr: stderr ?? "",
			}),
		),
	);

let dirs: string[] = [];
afterEach(() => {
	for (const dir of dirs) disposeRepo(dir);
	dirs = [];
});

/** What git's remove would say of a tree holding a change. */
const CHANGED = "it contains modified or untracked files";

/**
 * A snapshot detached at a commit that holds one file, which is then
 * deleted from the snapshot and not staged.
 */
async function emptiedSnapshot(): Promise<{ tree: string; commit: string }> {
	const local = await freshRepo("sweep-take");
	dirs.push(local);
	await writeFile(`${local}/test_module.js`, "// tracked\n");
	await git(local, "add", "test_module.js");
	await git(local, "commit", "-q", "-m", "a fixture");
	const commit = (await git(local, "rev-parse", "HEAD")).trim();
	const tree = `${realpathSync(local)}/.wt/read`;
	await git(local, "worktree", "add", "-q", "--detach", tree, commit);
	await rm(`${tree}/test_module.js`);
	return { tree, commit };
}

describe("why git would keep a snapshot holding only files deleted and not staged", () => {
	it("says nothing while it stands detached at the pin it was offered at", async () => {
		const { tree, commit } = await emptiedSnapshot();

		expect(await whyGitKeeps(exec, tree, commit)).toBeUndefined();
	});

	it("keeps it where no pin was given, as git's own remove would", async () => {
		const { tree } = await emptiedSnapshot();

		expect(await whyGitKeeps(exec, tree)).toBe(CHANGED);
	});

	it("keeps it once its HEAD has left the pin", async () => {
		const { tree, commit } = await emptiedSnapshot();
		// Held by the tree's own HEAD and reflog alone, which go with it.
		await git(tree, "commit", "-q", "--allow-empty", "-m", "made here");

		expect(await whyGitKeeps(exec, tree, commit)).toBe(CHANGED);
	});

	it("keeps it once it is put on a branch at its pin", async () => {
		const { tree, commit } = await emptiedSnapshot();
		// Deletions on a branch are work begun there.
		await git(tree, "switch", "-q", "-c", "begun-since");

		expect(await whyGitKeeps(exec, tree, commit)).toBe(CHANGED);
	});
});
