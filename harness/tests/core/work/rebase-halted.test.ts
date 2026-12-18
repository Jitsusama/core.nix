/**
 * Whether a rebase is halted part-way in a tree, asked of real git:
 * both folders git keeps for one are asked of one git, a line each,
 * since a carry asks this of every tree a session holds before it may
 * leave. A git that doesn't answer is asked once more, since no
 * answer reads as no rebase.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../lib/core/exec/index.ts";
import { createGitRebaser } from "../../../lib/core/work/rebase.ts";

const made: string[] = [];
afterEach(() => {
	for (const one of made.splice(0)) {
		rmSync(one, { recursive: true, force: true });
	}
});

/** A fresh git tree with one commit, in a folder named `name`. */
function gitTree(name = "tree"): string {
	const root = mkdtempSync(join(tmpdir(), "rebase-halted-"));
	made.push(root);
	const tree = join(root, name);
	execFileSync("git", ["init", "-q", tree]);
	execFileSync("git", [
		"-C",
		tree,
		"-c",
		"user.name=Test",
		"-c",
		"user.email=test@example.com",
		"commit",
		"-q",
		"--allow-empty",
		"-m",
		"start",
	]);
	return tree;
}

const halted = (tree: string, exec: Exec = spawnExec()) =>
	createGitRebaser({ exec }).halted(tree);

describe("whether a rebase is halted part-way in a tree", () => {
	it("reads none in a tree where git keeps neither folder", async () => {
		expect(await halted(gitTree()), "whether one is halted").toBe(false);
	});

	it.each(["rebase-merge", "rebase-apply"])(
		"reads one where git keeps %s",
		async (kept) => {
			const tree = gitTree();
			mkdirSync(join(tree, ".git", kept));

			expect(await halted(tree), "whether one is halted").toBe(true);
		},
	);

	// A linked tree's git folder is said by its whole path, which is
	// its checkout's to name.
	it.each(["rebase-merge", "rebase-apply"])(
		"reads %s in a linked tree whose git folder's path holds a line's end",
		async (kept) => {
			const main = gitTree("one\ntwo");
			const linked = join(main, "..", "linked");
			execFileSync("git", ["-C", main, "worktree", "add", "-q", linked]);
			mkdirSync(join(main, ".git", "worktrees", "linked", kept));

			expect(await halted(linked), "whether one is halted").toBe(true);
		},
	);

	it("asks a git that didn't answer once more", async () => {
		const tree = gitTree();
		mkdirSync(join(tree, ".git", "rebase-apply"));
		let asked = 0;

		const read = await halted(tree, (command, args) => {
			asked += 1;
			return asked === 1
				? Promise.resolve({ code: 128, stdout: "", stderr: "fatal: busy\n" })
				: spawnExec()(command, args);
		});

		expect(read, "whether one is halted").toBe(true);
		expect(asked).toBe(2);
	});

	it("reads none where git answers neither time, and asks no third", async () => {
		let asked = 0;

		const read = await halted(gitTree(), () => {
			asked += 1;
			return Promise.resolve({ code: 128, stdout: "", stderr: "fatal\n" });
		});

		expect(read, "whether one is halted").toBe(false);
		expect(asked).toBe(2);
	});
});
