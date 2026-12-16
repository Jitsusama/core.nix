/**
 * The work tool's cut at a path where a sweep left a folder for a
 * parked session clears it and cuts, unless a session stands in a
 * folder below the top, which the cut would remove from under it.
 *
 * Over a real repository, since what is asked is whether git then
 * makes a tree in the folder that stays. A quest's own trees are cut
 * by another provider and never taken by the sweep, so none of this
 * reaches them.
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

it("cuts at the top a woken session stands in, asking nobody, since that folder stays", async () => {
	const path = join(trees, treeIdentity(asked()).key);
	leftAt(path);
	const askedOf: string[][] = [];

	await createGitTreeProvider({
		exec,
		stateDir: trees,
		standsIn: async (folders) => {
			askedOf.push([...folders]);
			return true;
		},
	}).ensure(asked());

	expect(existsSync(join(path, ".git")), "a tree cut there").toBe(true);
	expect(askedOf, "who was asked of a folder that stays").toEqual([]);
});

it("refuses to cut while a session stands in a folder below the top, which a cut removes", async () => {
	const path = join(trees, treeIdentity(asked()).key);
	const below = join(path, "docs", "guide");
	leftAt(below);
	const askedOf: string[][] = [];
	const provider = (stands: boolean) =>
		createGitTreeProvider({
			exec,
			stateDir: trees,
			standsIn: async (folders) => {
				askedOf.push([...folders]);
				return stands;
			},
		});

	await expect(provider(true).ensure(asked())).rejects.toThrow(
		"a session stands in a folder below it that a sweep made again",
	);

	expect(askedOf, "the folders asked of").toEqual([
		[join(path, "docs"), below],
	]);
	expect(existsSync(join(below, TREE_TAKEN)), "the file it starts by").toBe(
		true,
	);

	// Once it has ended, the same cut clears the way and is made.
	const held = await provider(false).ensure(asked());

	expect(existsSync(join(held.path, ".git")), "a tree cut there").toBe(true);
	expect(existsSync(join(path, "docs")), "the folders left below").toBe(false);
});
