/**
 * A snapshot at its pin whose only changes are files deleted and not
 * staged holds nothing its commit doesn't, so the sweep takes it as it
 * takes a clean one, by the idle rule and once its holder has ended;
 * never a tree on a branch, and never a snapshot with any other
 * change, both read again once the tree is moved aside. On 16 December a Mac kept 30 snapshots of one repository for
 * one line each, a tracked file under a folder named `node_modules`
 * which the disk guard had emptied as an install.
 * Against a real repository and remote, as the other sweep cases are.
 */

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	ENDED_EMPTIED_AT_HELD_COMMIT,
	ENDED_EMPTIED_AT_PIN,
	IDLE_EMPTIED,
} from "../../../../lib/core/work/sweep-why.ts";
import { KEPT_UNCOMMITTED } from "../../../../lib/core/work/tidy.ts";
import { treeIdentity } from "../../../../lib/core/work/tree.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	IDLE,
	leaveAlone,
	type Setup,
	sweepWhileOpen,
} from "../support/idle-worktree.ts";
import {
	disposeAll,
	ENDED,
	exec,
	pinnedWhereNoRefHolds,
	RUNNING,
	setUp,
} from "../support/sweep-live.ts";

afterEach(disposeAll);

/** The folder a commit of {@link snapshotHolding} keeps its file in. */
const INSTALL = join("fixture", "node_modules");

/**
 * A snapshot named `name`, held by `owner`, pinned at a commit of its
 * own on main that holds one file under a folder named `node_modules`.
 */
async function snapshotHolding(
	setup: Setup,
	name: string,
	owner: typeof ENDED,
): Promise<{ tree: string; commit: string }> {
	mkdirSync(join(setup.main, INSTALL), { recursive: true });
	writeFileSync(join(setup.main, INSTALL, "test_module.js"), `// ${name}\n`);
	await git(setup.main, "add", "-f", join(INSTALL, "test_module.js"));
	await git(setup.main, "commit", "-q", "-m", `a fixture for ${name}`);
	const commit = (await git(setup.main, "rev-parse", "HEAD")).trim();
	const tree = join(setup.state, name);
	await git(setup.main, "worktree", "add", "-q", "--detach", tree, commit);
	setup.memory.remember({
		identity: treeIdentity({
			intent: "snapshot",
			repo: { key: "local:repo" },
			purpose: "review",
			commit,
		}),
		path: tree,
		providerId: "git-worktree",
		owners: [owner],
	});
	return { tree, commit };
}

/** Empty the folder a tree's commit keeps a file in, as the guard does. */
function emptied(tree: string): void {
	rmSync(join(tree, INSTALL), { recursive: true });
}

describe("a snapshot whose only changes are files deleted and not staged", () => {
	it("goes by the idle rule, saying so, and one with any other change or on a branch stays", async () => {
		const setup = await setUp();
		const deleted = await snapshotHolding(setup, "deleted", RUNNING);
		const staged = await snapshotHolding(setup, "staged", RUNNING);
		const written = await snapshotHolding(setup, "written", RUNNING);
		const branched = await snapshotHolding(setup, "branched", RUNNING);
		emptied(deleted.tree);
		await git(staged.tree, "rm", "-q", join(INSTALL, "test_module.js"));
		emptied(written.tree);
		writeFileSync(join(written.tree, "notes.txt"), "mine\n");
		// Put on a branch at its pin: its reflog still names that commit
		// alone, and what is deleted there is work begun on the branch.
		await git(branched.tree, "switch", "-q", "-c", "begun-here");
		emptied(branched.tree);
		for (const { tree } of [deleted, staged, written, branched]) {
			await leaveAlone(setup, tree, IDLE);
		}

		const outcome = await sweepWhileOpen(setup);

		expect(outcome.taken.map((one) => one.path)).toEqual([deleted.tree]);
		expect(outcome.taken[0]?.why).toBe(
			`unused for 24 h while its session stayed open${IDLE_EMPTIED}`,
		);
		expect(outcome.refused).toEqual([]);
		expect(existsSync(deleted.tree), `${deleted.tree} stands`).toBe(false);
		for (const { tree } of [staged, written, branched]) {
			expect(existsSync(tree), `${tree} went`).toBe(true);
		}
	});

	it("goes once its holder has ended, and one with a staged deletion is kept for it", async () => {
		const setup = await setUp();
		const deleted = await snapshotHolding(setup, "deleted", ENDED);
		const staged = await snapshotHolding(setup, "staged", ENDED);
		// At a commit no ref holds, as a pull request's head is once its
		// branch is pushed again over it: the commit holds the file too.
		const unheld = join(setup.state, "unheld");
		const pin = await pinnedWhereNoRefHolds(setup.main, setup.memory, unheld);
		emptied(deleted.tree);
		emptied(unheld);
		await git(staged.tree, "rm", "-q", join(INSTALL, "test_module.js"));

		const outcome = await setup.sweep();

		expect(
			[...outcome.taken].sort((one, other) =>
				one.path.localeCompare(other.path),
			),
		).toEqual([
			{ path: deleted.tree, why: ENDED_EMPTIED_AT_HELD_COMMIT },
			{ path: unheld, commit: pin, why: ENDED_EMPTIED_AT_PIN },
		]);
		expect(outcome.refused).toEqual([]);
		expect(existsSync(deleted.tree), `${deleted.tree} stands`).toBe(false);
		expect(
			outcome.kept.map((one) => [
				one.path,
				one.why.startsWith(KEPT_UNCOMMITTED),
			]),
		).toEqual([[staged.tree, true]]);
	});

	it("is put back with what was written in it since it was offered", async () => {
		const setup = await setUp();
		const { tree } = await snapshotHolding(setup, "written-since", ENDED);
		emptied(tree);
		// Written once the tree is moved aside, before git reads it there:
		// the last read there is, since nothing after it asks git.
		const writesAsItGoes: Exec = async (command, args) => {
			const at = args[args.indexOf("-C") + 1] ?? "";
			if (args.includes("status") && at.startsWith(`${tree}.going-`)) {
				writeFileSync(join(at, "notes.txt"), "mine\n");
			}
			return exec(command, args);
		};

		const outcome = await setup.sweep([], undefined, { exec: writesAsItGoes });

		expect(outcome.taken).toEqual([]);
		expect(outcome.refused.map((one) => one.path)).toEqual([tree]);
		expect(existsSync(join(tree, "notes.txt")), "its file is kept").toBe(true);
	});

	it("keeps one a quest claims until spent, whose session comes back to what it deleted", async () => {
		const setup = await setUp();
		const { tree } = await snapshotHolding(setup, "claimed", ENDED);
		emptied(tree);

		const outcome = await setup.sweep({ held: [], untilSpent: [tree] });

		expect(outcome.taken).toEqual([]);
		expect(
			outcome.kept.map((one) => [
				one.path,
				one.why.startsWith(KEPT_UNCOMMITTED),
			]),
		).toEqual([[tree, true]]);
	});

	it("keeps one put on a branch at its pin, whose deletions are work begun there", async () => {
		const setup = await setUp();
		const { tree } = await snapshotHolding(setup, "on-a-branch", ENDED);
		await git(tree, "switch", "-q", "-c", "on-a-branch");
		emptied(tree);

		const outcome = await setup.sweep();

		expect(outcome.taken).toEqual([]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
		expect(
			outcome.kept.map((one) => [
				one.path,
				one.why.startsWith(KEPT_UNCOMMITTED),
			]),
		).toEqual([[tree, true]]);
	});
});
