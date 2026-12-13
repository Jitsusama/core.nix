/**
 * Carrying away a tree that is refused part-way, through real git but
 * for the one call that fails.
 *
 * A tree is weighed in steps: read as a tree, on a branch, with an
 * origin, bundled, then its changes taken. One refused at the bundle or
 * at its changes is refused with what that step said, and is named in
 * no done file. And a quest's own trees go together, so its carry asks
 * nothing of the trees after the one refused.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	carryAway,
	carryQuestTrees,
} from "../../../../lib/internal/carry/carry-away.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-CARRY1";
const BOOM = { code: 128, stdout: "", stderr: "fatal: boom\n" };

/** A home with clones of one fresh origin at `~/src/app` and `~/src/lib`. */
async function homeWithTrees() {
	const origin = await bareOrigin(made);
	const home = folder(made, "home");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	const beside = await cloneAt(origin, join(home, "src", "lib"));
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { home, tree, beside, into };
}

describe("carrying away a tree refused part-way", () => {
	it("refuses one git couldn't bundle with what the bundling said", async () => {
		const { home, tree, into } = await homeWithTrees();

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
		expect(carried.handover.trees, "the done file names no tree").toEqual([]);
	});

	it("refuses one whose changes git couldn't take, rather than carrying it without them", async () => {
		const { home, tree, into } = await homeWithTrees();

		const carried = await carryAway({
			exec: (command, args) =>
				command === "env" && args.includes("add")
					? Promise.resolve(BOOM)
					: exec(command, args),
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
		expect(carried.handover.trees, "the done file names no tree").toEqual([]);
	});

	it("asks nothing of a quest's trees after the one refused", async () => {
		const { home, tree, beside, into } = await homeWithTrees();
		const asked: string[][] = [];

		const { trees } = await carryQuestTrees(
			(command, args) => {
				if (args.includes(beside)) asked.push([command, ...args]);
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
		expect(asked, "no git was asked of the tree after it").toEqual([]);
	});
});
