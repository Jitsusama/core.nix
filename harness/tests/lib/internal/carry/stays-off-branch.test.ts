/**
 * What a session is told of a tree its carry leaves because it is on
 * no branch (lib/internal/carry/stays-unsaid.ts): the commit to cut
 * it again at, and that nothing more was read of it.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { whatStaysUnsaid } from "../../../../lib/internal/carry/stays-unsaid.ts";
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

/** What is said of `tree` on no branch at `at`. */
const lineOf = (tree: string, at: string) =>
	`- ${tree}: it is on no branch, so it stays whole. It is at ${at}; what is changed or never added there wasn't read, nor whether a remote holds that commit.`;

const COMMIT = "0123456789abcdef0123456789abcdef01234567";

/** A git that says every tree is on no branch, at `COMMIT`. */
const allOffBranch: Exec = async (_command, args) =>
	args.includes("symbolic-ref")
		? { code: 1, stdout: "", stderr: "" }
		: { code: 0, stdout: `${COMMIT}\n`, stderr: "" };

describe("what a session is told of a tree on no branch", () => {
	it("names the commit it is at, to cut it again at", async () => {
		const { tree, at } = await treeOffBranch();

		expect(await linesOf([tree])).toEqual([lineOf(tree, at)]);
	});

	it("says the same of one with paths changed or never added", async () => {
		const { tree, at } = await treeOffBranch();
		writeFileSync(join(tree, ".gitignore"), "*.log\n*.tmp\n");
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		expect(await linesOf([tree])).toEqual([lineOf(tree, at)]);
	});

	it("asks git for its head and nothing more", async () => {
		const { tree } = await treeOffBranch();
		const asked: string[] = [];

		await linesOf([tree], (command, args) => {
			asked.push(args.filter((word) => !word.startsWith("-")).join(" "));
			return exec(command, args);
		});

		expect(asked).toEqual([
			`${tree} symbolic-ref HEAD`,
			`${tree} rev-parse HEAD`,
		]);
	});

	it("names it before what git ignores in a tree that goes", async () => {
		const { tree, at } = await treeOffBranch();
		const { tree: going } = await cloneIgnoringLogs(made, "lib");
		writeFileSync(join(going, "run.log"), "ignored\n");

		expect(await linesOf([going, tree])).toEqual([
			lineOf(tree, at),
			`- ${going}: 1 path git ignores: "run.log"`,
		]);
	});

	it("lets no tree start a line of its own", async () => {
		expect(await linesOf(["/home/a\n- pp"], allOffBranch)).toEqual([
			lineOf("/home/a\\x0a- pp", COMMIT),
		]);
	});

	it("names twenty and counts the rest", async () => {
		const trees = (count: number) =>
			Array.from({ length: count }, (_, at) => `/home/tree-${at}`);

		const one = await linesOf(trees(21), allOffBranch);
		const three = await linesOf(trees(23), allOffBranch);

		expect(one).toHaveLength(21);
		expect(one.slice(19)).toEqual([
			lineOf("/home/tree-19", COMMIT),
			"- 1 more tree on no branch stays whole too, not named here.",
		]);
		expect(three.at(-1)).toBe(
			"- 3 more trees on no branch stay whole too, not named here.",
		);
		expect(await linesOf(trees(20), allOffBranch)).toHaveLength(20);
	});
});
