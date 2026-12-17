/**
 * A real repository, a worktree git cut from it, and that worktree set
 * aside whole as reclaim sets one aside, for the cases of what a sweep
 * counts and takes back of the trees set aside.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setAsideWhole } from "../../../../../lib/core/work/stranded.ts";
import { freshRepo, git } from "../../../../support/git-fixture.ts";

/** A day, in milliseconds. */
export const DAY_MS = 24 * 60 * 60 * 1000;

/** An hour, in milliseconds. */
export const HOUR_MS = 60 * 60 * 1000;

/** Where a case's repository and folders are. */
export interface Bench {
	/** The folder everything but the repository lies in. */
	readonly root: string;
	/** The repository trees are cut from, holding one commit. */
	readonly repo: string;
	/** Where trees are cut. */
	readonly trees: string;
	/** Where they are set aside whole. */
	readonly stranded: string;
	/** Where what fails the read of one is moved out to. */
	readonly keptOut: string;
}

/**
 * A fresh repository whose one commit holds `files`, each a path and
 * its text, and the folders a work state folder holds beside it.
 */
export async function bench(
	files: Readonly<Record<string, string>> = { "src/main.ts": "a checkout\n" },
): Promise<Bench> {
	const repo = await freshRepo("set-aside");
	for (const [path, text] of Object.entries(files)) {
		mkdirSync(dirname(join(repo, path)), { recursive: true });
		writeFileSync(join(repo, path), text);
	}
	await git(repo, "add", "-A");
	await git(repo, "commit", "-q", "-m", "what a checkout writes");
	const root = realpathSync(mkdtempSync(join(tmpdir(), "set-aside-")));
	const trees = join(root, "work", "trees");
	mkdirSync(trees, { recursive: true });
	return {
		root,
		repo,
		trees,
		stranded: join(root, "work", "stranded"),
		keptOut: join(root, "work", "stranded-kept"),
	};
}

/** A worktree git cut from the bench's repository, detached, named `name`. */
export async function cutTree(at: Bench, name: string): Promise<string> {
	const tree = join(at.trees, name);
	await git(at.repo, "worktree", "add", "-q", "--detach", tree, "HEAD");
	return tree;
}

/** The tree at `tree` set aside whole, as reclaim does it: where it went. */
export function aside(at: Bench, tree: string): string {
	return setAsideWhole(tree, at.stranded);
}

/**
 * Write `text` at `path`, dated `afterMs` past now: a file written
 * long after the checkout that made its tree.
 */
export function writtenLater(
	path: string,
	text: string,
	afterMs: number = HOUR_MS,
): void {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, text);
	const at = new Date(Date.now() + afterMs);
	utimesSync(path, at, at);
}
