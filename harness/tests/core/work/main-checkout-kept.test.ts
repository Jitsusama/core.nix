/**
 * A repository's main checkout, asked about from a tree beside it,
 * against real git.
 *
 * A survey is asked from wherever the asker stands, and a session
 * stands in a linked worktree as often as in the checkout the others
 * hang off. Only git says which of the trees it lists that one is, so
 * the listing and the removal are both performed here: on 16 December
 * a tidy asked from a worktree of a person's own clone listed the
 * clone itself as a tree nothing holds.
 */

import { execFile } from "node:child_process";
import { existsSync, symlinkSync } from "node:fs";
import { writeFile } from "node:fs/promises";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { createGitHistory } from "../../../lib/core/work/history.ts";
import { reclaimTrees } from "../../../lib/core/work/reclaim.ts";
import { orphanedTrees } from "../../../lib/core/work/tidy.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

const exec: Exec = (command, args) =>
	new Promise((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code:
					error === null ? 0 : typeof error.code === "number" ? error.code : 1,
				stdout: stdout ?? "",
				stderr: stderr ?? "",
			}),
		),
	);

/** `exec`, with every git command asked through it kept in `asked`. */
function watching(): { asked: string[][]; watched: Exec } {
	const asked: string[][] = [];
	return {
		asked,
		watched: (command, args) => {
			if (command === "git") asked.push([...args]);
			return exec(command, args);
		},
	};
}

/** Why the main checkout stays, as a person reads it. */
const HANGS_OFF = "it is the checkout the others hang off";

let dirs: string[] = [];
afterEach(() => {
	for (const dir of dirs) disposeRepo(dir);
	dirs = [];
});

/**
 * A clone on `main`, clean, with two worktrees beside it at branches
 * `main` already holds: where a session stands, and one nothing holds.
 */
async function cloneWithTrees(): Promise<{
	main: string;
	stood: string;
	spare: string;
}> {
	const main = await freshRepo("main-checkout");
	dirs.push(main);
	const stood = `${main}/.wt/stood`;
	const spare = `${main}/.wt/spare`;
	await git(main, "worktree", "add", "-q", "-b", "stood", stood);
	await git(main, "worktree", "add", "-q", "-b", "spare", spare);
	return { main, stood, spare };
}

describe("the main checkout, listed from a tree beside it", () => {
	it("is marked as the one the others hang off, and no other is", async () => {
		const { main, stood, spare } = await cloneWithTrees();

		const trees = await createGitHistory({ exec }).worktrees(stood, "main");

		// The main one first, as git lists it, and the rest in git's order.
		expect(trees.map((tree) => [tree.path, tree.main])).toEqual([
			[main, true],
			[spare, undefined],
			[stood, undefined],
		]);
	});

	it("is named first to a caller that keeps trees unasked, and is asked nothing once kept", async () => {
		const { main, stood } = await cloneWithTrees();
		await writeFile(`${main}/notes.txt`, "the person's own, uncommitted");
		const { asked, watched } = watching();

		const trees = await createGitHistory({ exec }).worktrees(stood, "main", {
			kept: (path, listed) => path === listed[0],
			statusExec: watched,
		});

		expect(
			asked.filter((args) => args[args.indexOf("-C") + 1] === main),
			"the statuses asked of the main checkout",
		).toEqual([]);
		expect(trees[0]).toMatchObject({ path: main, main: true });
		expect(trees[0], "nothing says what it holds").not.toHaveProperty("dirty");
	});

	it("is kept by the plan whatever it holds, which offers only the tree nothing holds", async () => {
		const { main, stood, spare } = await cloneWithTrees();
		await writeFile(`${main}/notes.txt`, "the person's own, uncommitted");

		const plan = orphanedTrees({
			askedFrom: stood,
			worktrees: await createGitHistory({ exec }).worktrees(stood, "main"),
			remembered: [],
		});

		expect(plan.reclaimable).toEqual([{ path: spare, branch: "spare" }]);
		expect(plan.retained).toContainEqual({ path: main, why: HANGS_OFF });
	});

	it("is marked from the main checkout itself too", async () => {
		const { main } = await cloneWithTrees();

		const trees = await createGitHistory({ exec }).worktrees(main, "main");

		expect(trees.filter((tree) => tree.main).map((tree) => tree.path)).toEqual([
			main,
		]);
	});
});

describe("a reclaim offered the main checkout", () => {
	it("refuses it in its own words, asked from a tree beside it, and git is never asked to remove it", async () => {
		const { main, stood } = await cloneWithTrees();
		const { asked, watched } = watching();

		const outcome = await reclaimTrees({ exec: watched, mainPath: stood }, [
			{ path: main, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
		]);
		expect(
			asked.filter((args) => args.includes("remove")),
			"the removals asked of git",
		).toEqual([]);
		expect(existsSync(`${main}/README.md`), "its files are kept").toBe(true);
	});

	it("refuses it asked from the main checkout itself", async () => {
		const { main } = await cloneWithTrees();
		const { asked, watched } = watching();

		const outcome = await reclaimTrees({ exec: watched, mainPath: main }, [
			{ path: main, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
		]);
		expect(asked.filter((args) => args.includes("remove"))).toEqual([]);
	});

	it("refuses it named through a link, as a path a caller was handed may be", async () => {
		const { main, stood } = await cloneWithTrees();
		const linked = `${main}-linked`;
		symlinkSync(main, linked);
		dirs.push(linked);
		const { asked, watched } = watching();

		const outcome = await reclaimTrees({ exec: watched, mainPath: stood }, [
			{ path: linked, branch: "main" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: linked, why: HANGS_OFF },
		]);
		expect(asked.filter((args) => args.includes("remove"))).toEqual([]);
	});

	it("carries on to the tree behind it, and keeps the main checkout's branch", async () => {
		const { main, stood, spare } = await cloneWithTrees();

		const outcome = await reclaimTrees({ exec, mainPath: stood }, [
			{ path: main, branch: "main" },
			{ path: spare, branch: "spare" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "refused", path: main, why: HANGS_OFF },
			{ kind: "reclaimed", path: spare, branch: "spare" },
		]);
		expect(existsSync(spare), `${spare} is reclaimed`).toBe(false);
		expect(await git(main, "branch", "--list", "main")).toContain("main");
	});
});
