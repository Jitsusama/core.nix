/**
 * A cut at a path where a sweep left a folder for a parked session
 * clears it and cuts, by either of the two that cut trees: the work
 * tool's git provider and the quest's worktree provider.
 *
 * Over a real repository, since what is asked is whether git then
 * makes a tree in the folder that stays.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { createGitWorktreeProvider } from "../../../lib/core/internal/tree/providers/git-worktree.ts";
import { createGitTreeProvider } from "../../../lib/core/work/providers/git.ts";
import { type TreeRequest, treeIdentity } from "../../../lib/core/work/tree.ts";
import {
	TREE_TAKEN,
	writeTakenNote,
} from "../../../lib/core/work/tree-taken-file.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { exec } from "./support/sweep-live.ts";

let repo: string;
let trees: string;

beforeEach(async () => {
	repo = await freshRepo("tree-taken-cuts");
	trees = mkdtempSync(join(tmpdir(), "tree-taken-cuts-"));
	await git(repo, "branch", "parked-work");
});

afterEach(() => {
	rmSync(trees, { recursive: true, force: true });
	disposeRepo(repo);
});

/** Leave at `path` what a sweep leaves for the session parked there. */
function leftAt(path: string): void {
	mkdirSync(path, { recursive: true });
	writeTakenNote(path, {
		at: "2026-12-16T10:00:00.000Z",
		tree: path,
		sessions: ["01a2-parked"],
		words: ["A sweep took this tree."],
	});
}

/** The tree the work tool cuts at `parked-work`. */
const asked = (): TreeRequest => ({
	intent: "worktree",
	repo: { key: "local:tree-taken-cuts", localPath: repo },
	purpose: "wake",
	branch: "parked-work",
});

it("lets the work tool cut again where a folder was left for a park", async () => {
	const path = join(trees, treeIdentity(asked()).key);
	leftAt(path);

	const held = await createGitTreeProvider({ exec, stateDir: trees }).ensure(
		asked(),
	);

	expect(held.path, "the tree's place").toBe(path);
	expect(existsSync(join(path, ".git")), "a tree cut there").toBe(true);
	expect(existsSync(join(path, TREE_TAKEN)), "the file left there").toBe(false);
});

it("keeps the work tool from cutting over a hand's file beside the one left", async () => {
	const path = join(trees, treeIdentity(asked()).key);
	leftAt(path);
	writeFileSync(join(path, "draft.md"), "mine\n");

	await expect(
		createGitTreeProvider({ exec, stateDir: trees }).ensure(asked()),
	).rejects.toThrow("won't read");
	expect(existsSync(join(path, "draft.md")), "the hand's file").toBe(true);
});

it("lets a quest's tree be cut again where a folder was left for a park", async () => {
	const path = join(repo, ".worktrees", "quest-tree");
	leftAt(path);

	const handle = await createGitWorktreeProvider().create({
		name: "quest-tree",
		repoRoot: repo,
	});

	expect(handle.path, "the tree's place").toBe(path);
	expect(existsSync(join(path, ".git")), "a tree cut there").toBe(true);
	expect(existsSync(join(path, TREE_TAKEN)), "the file left there").toBe(false);
});

it("keeps a quest's tree from being cut over a hand's file beside the one left", async () => {
	const path = join(repo, ".worktrees", "quest-tree");
	leftAt(path);
	writeFileSync(join(path, "draft.md"), "mine\n");

	await expect(
		createGitWorktreeProvider().create({ name: "quest-tree", repoRoot: repo }),
	).rejects.toThrow(/already exists/);
	expect(existsSync(join(path, "draft.md")), "the hand's file").toBe(true);
});
