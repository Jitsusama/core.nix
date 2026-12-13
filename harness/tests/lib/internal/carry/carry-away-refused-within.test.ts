/**
 * Carrying away a tree that is refused part-way, through real git but
 * for the one call that fails.
 *
 * A tree is weighed in steps: read as a tree, on a branch, with an
 * origin, bundled, then its changes taken. One refused while it is
 * bundled or at its changes is refused with what that step said, is
 * named in no done file and leaves no file for the share. And a quest's
 * own trees go together, so its carry asks nothing of the trees after
 * the one refused.
 */

import { readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	carryAway,
	carryQuestTrees,
} from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-CARRY1";
const BOOM = { code: 128, stdout: "", stderr: "fatal: boom\n" };

/** A home with a clone of a fresh origin at `~/src/app`. */
async function homeWithTree() {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, home, tree, into };
}

/** The bundles and patches lying in `into`, where the share reads. */
function leftForShare(into: string): string[] {
	return readdirSync(into).filter((name) => /\.(bundle|patch)$/.test(name));
}

describe("carrying away a tree refused part-way", () => {
	it("refuses one git couldn't read while bundling it, with what that step said", async () => {
		const { home, tree, into } = await homeWithTree();

		const carried = await carryAway({
			exec: (command, args) =>
				args.includes("status") && args.includes("--porcelain")
					? Promise.resolve(BOOM)
					: exec(command, args),
			into,
			home,
			quest: QUEST,
			session: { id: "s-bundle", cwd: home },
			trees: [tree],
		});

		expect(carried.trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't say what this tree holds: fatal: boom",
			},
		]);
		expect(
			readHandover(carried.file)?.trees,
			"the done file names no tree",
		).toEqual([]);
	});

	// By its changes a tree with commits of its own has a bundle staged.
	it("refuses one whose changes git couldn't take, rather than carrying it without them", async () => {
		const { home, tree, into } = await homeWithTree();
		await git(tree, "checkout", "-q", "-b", "topic");
		await commit(tree, "work.txt", "unpushed\n");
		writeFileSync(join(tree, "README.md"), "changed\n");
		let bundled = 0;

		const carried = await carryAway({
			exec: (command, args) => {
				if (args.includes("bundle") && args.includes("create")) bundled += 1;
				return command === "env" && args.includes("add")
					? Promise.resolve(BOOM)
					: exec(command, args);
			},
			into,
			home,
			quest: QUEST,
			session: { id: "s-patch", cwd: home },
			trees: [tree],
		});

		expect(carried.trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't take its changes: fatal: boom",
			},
		]);
		expect(bundled, "its bundle was made before its changes failed").toBe(1);
		expect(
			readHandover(carried.file)?.trees,
			"the done file names no tree",
		).toEqual([]);
		expect(
			leftForShare(into),
			"neither its bundle nor a patch is left for the share",
		).toEqual([]);
	});

	it("asks nothing of a quest's trees after the one refused", async () => {
		const { origin, home, tree, into } = await homeWithTree();
		const beside = await cloneAt(origin, join(home, "src", "lib"));
		const asked: string[][] = [];

		const { trees } = await carryQuestTrees(
			(command, args) => {
				if (args.some((arg) => arg.includes(beside)))
					asked.push([command, ...args]);
				return args.includes("symbolic-ref") && args.includes(tree)
					? Promise.resolve(BOOM)
					: exec(command, args);
			},
			[tree, beside],
			into,
			home,
			QUEST,
		);

		expect(trees).toEqual([
			{
				kind: "refused",
				path: tree,
				why: "git couldn't read its branch: fatal: boom",
			},
			{
				kind: "refused",
				path: beside,
				why: `held back, since ${tree} was refused and a quest's own trees go together; its earlier carry stays as it was`,
			},
		]);
		expect(asked, "no git named the tree after it").toEqual([]);
	});
});
