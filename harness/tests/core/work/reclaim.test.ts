/**
 * Taking back leaked trees, against real git.
 *
 * Performed rather than faked throughout. The claim that makes this
 * verb allowed to act at all is that removing a worktree leaves the
 * branch alone, and only git can be asked whether that is true.
 */

import { execFile } from "node:child_process";
import { chmodSync, existsSync, readdirSync, realpathSync } from "node:fs";
import { rm, writeFile } from "node:fs/promises";
import { afterEach, describe, expect, it } from "vitest";
import { createGitHistory } from "../../../lib/core/work/history.ts";
import { reclaimTrees } from "../../../lib/core/work/reclaim.ts";
import { orphanedTrees } from "../../../lib/core/work/tidy.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { emptiedSnapshot } from "./support/emptied-snapshot.ts";
import { idleMachine } from "./support/idle-machine.ts";
import { monitorWatch } from "./support/monitor-off.ts";

const exec = (command: string, args: readonly string[]) =>
	new Promise<{ code: number; stdout: string; stderr: string }>((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code:
					error === null ? 0 : typeof error.code === "number" ? error.code : 1,
				stdout: stdout ?? "",
				stderr: stderr ?? "",
			}),
		),
	);

let dirs: string[] = [];
afterEach(() => {
	for (const dir of dirs) disposeRepo(dir);
	dirs = [];
});

/** A repo with one worktree checked out at its own branch. */
async function repoWithTree(
	name: string,
): Promise<{ local: string; tree: string }> {
	const local = await freshRepo("reclaim");
	dirs.push(local);
	await git(local, "branch", name, "main");
	const tree = `${local}/.wt/${name}`;
	await git(local, "worktree", "add", "-q", tree, name);
	return { local, tree };
}

/** A repo with a snapshot holding only a file deleted and not staged. */
const repoWithEmptiedSnapshot = () => emptiedSnapshot("reclaim", dirs);

idleMachine();

describe("taking back a snapshot whose only changes are files deleted and not staged", () => {
	it("is offered where its pin is known, and taken though git would refuse", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		const history = createGitHistory({ exec });
		const planned = async (pinnedAt?: (path: string) => string | undefined) =>
			orphanedTrees({
				mainPath: realpathSync(local),
				worktrees: await history.worktrees(local, "main", {
					...(pinnedAt ? { pinnedAt } : {}),
				}),
				remembered: [],
			});

		expect((await planned()).reclaimable, "with no pin known").toEqual([]);
		const plan = await planned((path) => (path === tree ? commit : undefined));
		expect(plan.reclaimable).toEqual([{ path: tree, deletedAt: commit }]);

		const outcome = await reclaimTrees(
			{ exec, mainPath: local },
			plan.reclaimable,
		);

		expect(outcome.trees).toEqual([{ kind: "reclaimed", path: tree }]);
		expect(existsSync(tree), `${tree} is reclaimed`).toBe(false);
	});

	it("is read its last time with git's file monitor off", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		const { read, leftOn, watched } = monitorWatch(exec);

		await reclaimTrees({ exec: watched, mainPath: local }, [
			{ path: tree, deletedAt: commit },
		]);

		expect(read, "the reads of its index").toEqual([
			{ command: "status", tree },
		]);
		expect(leftOn, "the reads that left the monitor on").toEqual([]);
	});

	it("is left to git's refusal once it holds more than those deletions", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		await writeFile(`${tree}/notes.txt`, "written since it was offered");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, deletedAt: commit },
		]);

		expect(outcome.trees[0]?.kind).toBe("refused");
		expect(existsSync(`${tree}/notes.txt`), "its file is kept").toBe(true);
	});

	it("is left to git's refusal once its HEAD has left the pin", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		// Held by the tree's own HEAD and reflog alone, which go with it.
		await git(tree, "commit", "-q", "--allow-empty", "-m", "made here");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, deletedAt: commit },
		]);

		expect(outcome.trees[0]?.kind).toBe("refused");
		expect(existsSync(tree), `${tree} went`).toBe(true);
	});

	it("is left to git's refusal once it is put on a branch at its pin", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		// Deletions on a branch are work begun there, as a snapshot's are not.
		await git(tree, "switch", "-q", "-c", "begun-since");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, deletedAt: commit },
		]);

		expect(outcome.trees[0]?.kind).toBe("refused");
		expect(existsSync(tree), `${tree} went`).toBe(true);
	});

	it("is left to git's refusal where it holds a submodule's clone", async () => {
		const inner = await freshRepo("reclaim-inner");
		dirs.push(inner);
		const local = await freshRepo("reclaim");
		dirs.push(local);
		const files = ["-c", "protocol.file.allow=always"];
		await git(local, ...files, "submodule", "--quiet", "add", inner, "sub");
		await writeFile(`${local}/test_module.js`, "// tracked\n");
		await git(local, "add", "test_module.js");
		await git(local, "commit", "-q", "-m", "a fixture and a submodule");
		const commit = (await git(local, "rev-parse", "HEAD")).trim();
		const tree = `${realpathSync(local)}/.wt/read`;
		await git(local, "worktree", "add", "-q", "--detach", tree, commit);
		await git(tree, ...files, "submodule", "--quiet", "update", "--init");
		await rm(`${tree}/test_module.js`);

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, deletedAt: commit },
		]);

		// The submodule's clone lies under the tree's own git folder, and
		// what was made in it is held nowhere else.
		expect(outcome.trees[0]?.kind).toBe("refused");
		expect(existsSync(`${tree}/sub/.git`), "its submodule went").toBe(true);
	});

	it("is never offered of a tree on a branch", async () => {
		const { local, tree, commit } = await repoWithEmptiedSnapshot();
		await git(tree, "switch", "-q", "-c", "on-a-branch");

		const trees = await createGitHistory({ exec }).worktrees(local, "main", {
			pinnedAt: () => commit,
		});

		expect(trees.find((one) => one.path === tree)).toMatchObject({
			dirty: true,
		});
	});
});

describe("taking back a tree nothing owns", () => {
	it("removes the directory and leaves the branch behind", async () => {
		// This repo has no remote, so no trunk vouches for the branch and it
		// stays; a branch origin's trunk has goes with its tree, which
		// release-drops-merged-branch.test.ts holds.
		const { local, tree } = await repoWithTree("spent");
		// The commit that must survive, so this asks the question that
		// matters rather than only whether a directory went away.
		const before = await git(local, "rev-parse", "spent");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, branch: "spent" },
		]);

		expect(outcome.trees).toEqual([
			{ kind: "reclaimed", path: tree, branch: "spent" },
		]);
		expect(existsSync(tree), `${tree} is reclaimed`).toBe(false);
		// The whole justification for acting here: the work is still named.
		expect(await git(local, "rev-parse", "spent")).toEqual(before);
		expect(await git(local, "worktree", "list")).not.toContain(tree);
	});

	it("carries on past a tree git will not give up", async () => {
		const { local, tree } = await repoWithTree("stuck");
		const second = `${local}/.wt/fine`;
		await git(local, "branch", "fine", "main");
		await git(local, "worktree", "add", "-q", second, "fine");
		// Git refuses a tree with an untracked file in it, which is the
		// realistic obstacle: a build directory nobody committed.
		await writeFile(`${tree}/leftover.txt`, "untracked");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, branch: "stuck" },
			{ path: second, branch: "fine" },
		]);

		// One refusal must not strand the tree behind it.
		expect(outcome.trees[0]?.kind).toBe("refused");
		expect(outcome.trees[1]).toEqual({
			kind: "reclaimed",
			path: second,
			branch: "fine",
		});
		expect(existsSync(tree), `${tree}, which git refused, is kept`).toBe(true);
		expect(existsSync(second), `${second} is reclaimed`).toBe(false);
	});

	it("says why in git's own words rather than its own", async () => {
		const { local, tree } = await repoWithTree("dirty");
		await writeFile(`${tree}/leftover.txt`, "untracked");

		const outcome = await reclaimTrees({ exec, mainPath: local }, [
			{ path: tree, branch: "dirty" },
		]);

		const refused = outcome.trees[0];
		expect(refused?.kind).toBe("refused");
		// Git says "contains modified or untracked files"; the point is that
		// the reader is told what to go and look at.
		expect(refused?.kind === "refused" && refused.why).toMatch(
			/untracked|modified/,
		);
	});

	it.skipIf(process.getuid?.() === 0)(
		"keeps a tree whose entry git may not look in, every file of it",
		async () => {
			// An unreadable entry tells nothing of whether a cut still holds
			// it, so taking the tree would be a guess at someone's work.
			// No untracked file is left in it, which git would refuse to remove
			// over anyway, so only the entry's keeping decides.
			const { local, tree } = await repoWithTree("unread");
			const entry = `${local}/.git/worktrees/unread`;
			const files = readdirSync(tree, { recursive: true }).sort();
			chmodSync(entry, 0o000);
			try {
				const outcome = await reclaimTrees({ exec, mainPath: local }, [
					{ path: tree, branch: "unread" },
				]);

				expect(outcome.trees[0]?.kind).toBe("refused");
				expect(
					readdirSync(tree, { recursive: true }).sort(),
					"every file of the tree is kept",
				).toEqual(files);
				expect(files, "the tree held files to keep").toContain(".git");
			} finally {
				chmodSync(entry, 0o700);
			}
		},
	);

	it("does nothing at all when nothing was offered", async () => {
		const { local, tree } = await repoWithTree("kept");

		const outcome = await reclaimTrees({ exec, mainPath: local }, []);

		expect(outcome.trees).toEqual([]);
		expect(existsSync(tree), `${tree}, never offered, is kept`).toBe(true);
	});
});
