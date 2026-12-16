/**
 * A snapshot at its pin whose only changes are files deleted and not
 * staged holds nothing its commit doesn't, so the sweep takes it as it
 * takes a clean one, by the idle rule and once its holder has ended;
 * never a worktree on a branch, and never a snapshot with any other
 * change. On 16 December a Mac kept 30 snapshots of one repository for
 * one line each, a tracked file under a folder named `node_modules`
 * which the disk guard had emptied as an install.
 * Against a real repository and remote, as the other sweep cases are.
 */

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ENDED_AT_HELD_COMMIT } from "../../../../lib/core/work/sweep-why.ts";
import { KEPT_UNCOMMITTED } from "../../../../lib/core/work/tidy.ts";
import { treeIdentity } from "../../../../lib/core/work/tree.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	IDLE,
	leaveAlone,
	type Setup,
	sweepWhileOpen,
} from "../support/idle-worktree.ts";
import { disposeAll, ENDED, RUNNING, setUp } from "../support/sweep-live.ts";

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
	it("goes by the idle rule, and one with any other change stays", async () => {
		const setup = await setUp();
		const deleted = await snapshotHolding(setup, "deleted", RUNNING);
		const staged = await snapshotHolding(setup, "staged", RUNNING);
		const written = await snapshotHolding(setup, "written", RUNNING);
		emptied(deleted.tree);
		await git(staged.tree, "rm", "-q", join(INSTALL, "test_module.js"));
		emptied(written.tree);
		writeFileSync(join(written.tree, "notes.txt"), "mine\n");
		for (const { tree } of [deleted, staged, written]) {
			await leaveAlone(setup, tree, IDLE);
		}

		const outcome = await sweepWhileOpen(setup);

		expect(outcome.taken.map((one) => one.path)).toEqual([deleted.tree]);
		expect(outcome.refused).toEqual([]);
		expect(existsSync(deleted.tree), `${deleted.tree} stands`).toBe(false);
		expect(existsSync(staged.tree), `${staged.tree} went`).toBe(true);
		expect(existsSync(written.tree), `${written.tree} went`).toBe(true);
	});

	it("goes once its holder has ended, and one with a staged deletion is kept for it", async () => {
		const setup = await setUp();
		const deleted = await snapshotHolding(setup, "deleted", ENDED);
		const staged = await snapshotHolding(setup, "staged", ENDED);
		emptied(deleted.tree);
		await git(staged.tree, "rm", "-q", join(INSTALL, "test_module.js"));

		const outcome = await setup.sweep();

		expect(outcome.taken).toEqual([
			{ path: deleted.tree, why: ENDED_AT_HELD_COMMIT },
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

	it("keeps a worktree on a branch that holds no more than such deletions", async () => {
		const setup = await setUp();
		mkdirSync(join(setup.main, INSTALL), { recursive: true });
		writeFileSync(join(setup.main, INSTALL, "test_module.js"), "// kept\n");
		await git(setup.main, "add", "-f", join(INSTALL, "test_module.js"));
		await git(setup.main, "commit", "-q", "-m", "a fixture");
		await git(setup.main, "push", "-q", "origin", "main");
		const tree = await setup.cut("on-a-branch", ["-b", "on-a-branch", "@"]);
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
