/**
 * What a session is told of a tree its carry leaves because it is on
 * no branch (lib/internal/carry/stays-unsaid.ts): the commit to cut
 * it again at and what changed in it stays behind, read through real
 * git.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	saidOfWhatStays,
	whatStaysUnsaid,
} from "../../../../lib/internal/carry/stays-unsaid.ts";
import {
	cloneIgnoringLogs,
	detach,
	exec,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A tree on no branch, at the commit it answers, ignoring logs. */
async function treeOffBranch(name = "app") {
	const cloned = await cloneIgnoringLogs(made, name);
	await detach(cloned.tree);
	return cloned;
}

/** A carry of `trees` to skiff from odysseus, with no fact under no quest. */
const leaving = (trees: readonly string[], run: Exec = exec) => ({
	exec: run,
	trees,
	to: "skiff",
	here: "odysseus",
	folder: trees[0] ?? "/",
	loose: async () => 0,
});

/** The lines a session is told, less the two that frame them. */
async function linesOf(
	trees: readonly string[],
	run: Exec = exec,
): Promise<string[]> {
	const said = await whatStaysUnsaid(leaving(trees, run));
	return (said ?? "").split("\n").slice(1, -1);
}

describe("what a session is told of a tree its carry leaves on no branch", () => {
	it("names the commit a clean one is at, to cut it again at", async () => {
		const { tree, at } = await treeOffBranch();

		expect(await linesOf([tree])).toEqual([
			`- ${tree}: it is on no branch, so it stays whole. It is at ${at} with nothing changed: where it is wanted on skiff, cut it there at that commit.`,
		]);
	});

	it("counts the paths changed or never added there, and none git ignores", async () => {
		const { tree, at } = await treeOffBranch();
		writeFileSync(join(tree, ".gitignore"), "*.log\n*.tmp\n");
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		writeFileSync(join(tree, "run.log"), "ignored\n");

		expect(await linesOf([tree])).toEqual([
			`- ${tree}: it is on no branch, so it stays whole. It is at ${at}, and 2 paths changed or never added there stay with it.`,
		]);
	});

	it("says one changed path as one", async () => {
		const { tree, at } = await treeOffBranch();
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		expect(await linesOf([tree])).toEqual([
			`- ${tree}: it is on no branch, so it stays whole. It is at ${at}, and 1 path changed or never added there stays with it.`,
		]);
	});

	it("says why where git couldn't say what is changed there", async () => {
		const { tree, at } = await treeOffBranch();
		const unlisted: Exec = async (command, args) =>
			args.includes("status")
				? { code: 128, stdout: "", stderr: "fatal: no index\n" }
				: await exec(command, args);

		expect(await linesOf([tree], unlisted)).toEqual([
			`- ${tree}: it is on no branch, so it stays whole. It is at ${at}; git couldn't say what is changed there: fatal: no index`,
		]);
	});

	it("names it before what git ignores in a tree that goes", async () => {
		const { tree, at } = await treeOffBranch();
		const { tree: going } = await cloneIgnoringLogs(made, "lib");
		writeFileSync(join(going, "run.log"), "ignored\n");

		expect(await linesOf([going, tree])).toEqual([
			`- ${tree}: it is on no branch, so it stays whole. It is at ${at} with nothing changed: where it is wanted on skiff, cut it there at that commit.`,
			`- ${going}: 1 path git ignores: "run.log"`,
		]);
	});
});

describe("the line for a tree on no branch whose commit git couldn't name", () => {
	const said = (changed: number | { readonly unread: string }) =>
		saidOfWhatStays({
			to: "skiff",
			here: "odysseus",
			offBranch: [{ tree: "/home/app", changed }],
			ignored: [],
		})?.split("\n")[1];

	it("says so, and what is changed there all the same", () => {
		expect(said(0)).toBe(
			"- /home/app: it is on no branch, so it stays whole. Git couldn't name its commit, and nothing is changed there.",
		);
		expect(said(3)).toBe(
			"- /home/app: it is on no branch, so it stays whole. Git couldn't name its commit, and 3 paths changed or never added there stay with it.",
		);
	});

	it("lets no tree or reason start a line of its own", () => {
		const lines = saidOfWhatStays({
			to: "skiff",
			here: "odysseus",
			offBranch: [
				{ tree: "/home/a\n- pp", changed: { unread: "fatal:\n- no index" } },
			],
			ignored: [],
		})?.split("\n");

		expect(lines).toHaveLength(3);
		expect(lines?.[1]).toBe(
			"- /home/a\\x0a- pp: it is on no branch, so it stays whole. Git couldn't name its commit; git couldn't say what is changed there: fatal: - no index",
		);
	});
});
