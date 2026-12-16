/**
 * A steered session's carry and the checkout it was started in.
 *
 * A session a person starts in a plain git checkout holds that folder
 * on no record of the work tool's, so its carry took nothing of it:
 * the session arrived in its hypha's scratch, and the branch, the
 * commits no remote has and the changes it was working on stayed on
 * the machine it left. On 16 December three idle sessions on a laptop
 * could not leave for that: what moves idle sessions passed each as
 * one no carry brings its folder for.
 *
 * So the carry takes such a checkout by its folder, through real git
 * here: it arrives as a tree of the session's own in the work tool's
 * trees, where every arrival takes one, the checkout it left stands
 * untouched and on no record, and what the carry can't bring whole
 * keeps the session where it is, saying why.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { ROOM_TREES_LINK } from "../../../lib/internal/carry/arrival-place.ts";
import { arrivalFolder, arrive } from "../../../lib/internal/carry/arrive.ts";
import {
	doneFileOf,
	handoverOf,
	readHandover,
	underHome,
} from "../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questsDir } from "../../../lib/internal/paths.ts";
import { sessionRegistryDir } from "../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	recordedTrees,
	treeRecordDir,
} from "../../../lib/internal/work-records.ts";
import { fakeClock } from "../../lib/internal/carry/support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	detach,
	exec,
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
import { loaded, session } from "./support/carrying.ts";

const QUEST = "QEST-20261216-STARTF";
const ID = "s-started";

const made: string[] = [];
afterEach(() => {
	// A carried hold stays until its session's close lands.
	closeLanded(ID);
	vi.restoreAllMocks();
	for (const kept of [
		sessionRegistryDir(),
		treeRecordDir(),
		questsDir(),
		questWorkspacesRoot(),
	])
		rmSync(kept, { recursive: true, force: true });
	removeAll(made);
});

/** Where the work tool cuts its trees under `home`, on either machine. */
const treesOf = (home: string) => join(home, "state", "work", "trees");

/** This machine's handover folder for the quest. */
const handover = () => handoverOf(questWorkspacesRoot(), QUEST, thisMachine());

/** The session's file, as pi keeps one, saying where it ran. */
function fileOf(cwd: string): string {
	const file = join(folder(made, "sessions"), `2026-12-16_${ID}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id: ID, cwd })}\n`);
	return file;
}

/**
 * A checkout of its own at `at` under `home`, on a branch with a
 * commit no remote has, a change never committed and a file never
 * added: the checkout and that commit.
 */
async function started(home: string, at = "projects/app") {
	const tree = await cloneAt(await bareOrigin(made), join(home, at));
	await git(tree, "checkout", "-q", "-b", "topic");
	const head = await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return { tree, head };
}

/** Carries the session started in `cwd` to skiff, keeping what it is told. */
async function carriedFrom(home: string, cwd: string) {
	loaded(ID, QUEST);
	const told: string[] = [];
	await carryThisSession(session(ID, cwd, fileOf(cwd)), "skiff", {
		home,
		trees: treesOf(home),
		note: (text) => {
			told.push(text);
		},
	});
	return { told, done: readHandover(doneFileOf(handover(), ID)) };
}

/** The carry of the session started in `cwd`, as it is refused. */
function refusedFrom(home: string, cwd: string): Promise<string> {
	loaded(ID, QUEST);
	return carryThisSession(session(ID, cwd, fileOf(cwd)), "skiff", {
		home,
		trees: treesOf(home),
	});
}

/** What git says stands changed in `tree`, and the commit it is at. */
async function stoodAs(tree: string): Promise<string> {
	return `${await git(tree, "rev-parse", "HEAD")}\n${await git(tree, "status", "--porcelain")}`;
}

describe("a steered session's carry and the checkout it was started in", () => {
	it("takes it by its folder, and it arrives as a tree of the session's own with its branch, its commit no remote has and its changes", async () => {
		const home = folder(made, "home");
		const { tree, head } = await started(home);

		const { done } = await carriedFrom(home, tree);

		expect(done?.trees, "its done file names the one tree").toHaveLength(1);
		const named = done?.trees[0];
		expect(
			named?.path,
			"directly within the work tool's trees, where every arrival takes a tree",
		).toMatch(/^~\/state\/work\/trees\/app-[0-9a-f]{16}$/);
		expect(done?.cwd, "and the session's folder is that tree").toBe(
			named?.path,
		);
		expect(named?.head, "at the commit no remote has").toBe(head);

		const arriving = folder(made, "arriving");
		const scratch = join(questWorkspacesRoot(), QUEST);
		const whole = await arrive({
			exec,
			from: handover(),
			session: ID,
			home: arriving,
			scratch,
			clock: fakeClock(),
			say: () => {},
			timed: () => undefined,
			takeNotes: async (_quest, notes) => notes.length,
			inUse: () => undefined,
			sessions: folder(made, "store"),
			trees: treesOf(arriving),
			records: join(arriving, "state", "work", "cut"),
		});
		expect(whole, "the arrival goes through whole").toBe(true);
		const placed = underHome(named?.path ?? "", arriving);
		expect(await git(placed, "rev-parse", "HEAD"), "its commit came").toBe(
			head,
		);
		expect(
			await git(placed, "rev-parse", "--abbrev-ref", "HEAD"),
			"on its branch",
		).toBe("topic");
		expect(
			readFileSync(join(placed, "README.md"), "utf8"),
			"with its change never committed",
		).toBe("changed, never committed\n");
		expect(
			readFileSync(join(placed, "draft.txt"), "utf8"),
			"and its file never added",
		).toBe("never added\n");
		expect(
			done === undefined ? undefined : arrivalFolder(done, arriving, scratch),
			"and the session starts in it",
		).toBe(placed);
	});

	it("leaves the checkout as it stood, on no record of the work tool's", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		const before = await stoodAs(tree);

		await carriedFrom(home, tree);

		expect(await stoodAs(tree), "nothing of it changed").toBe(before);
		expect(
			recordedTrees(treeRecordDir()),
			"and no record names it, which a sweep would read as the session's to remove",
		).toEqual([]);
		expect(
			existsSync(treesOf(home)),
			"and nothing is made in the work tool's trees here",
		).toBe(false);
	});

	it("takes none of the worktrees linked to it, reads none, and says how many stay", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		await git(tree, "worktree", "add", "-q", join(home, "linked-a"), "-b", "a");
		await git(tree, "worktree", "add", "-q", join(home, "linked-b"), "-b", "b");
		writeFileSync(join(home, "linked-a", "half.txt"), "work under way\n");

		const { told, done } = await carriedFrom(home, tree);

		expect(done?.trees, "the checkout alone goes").toHaveLength(1);
		expect(
			told.filter((text) => text.includes("linked to it")),
			"and the session is told, once, how many stay",
		).toEqual([expect.stringContaining("the 2 worktrees linked to it")]);
		expect(
			readFileSync(join(home, "linked-a", "half.txt"), "utf8"),
			"each as it stood",
		).toBe("work under way\n");
	});

	it.each([
		[
			"a rebase",
			async (tree: string) => {
				await git(tree, "checkout", "-q", "-b", "other", "origin/main");
				await commit(tree, "work.txt", "theirs\n");
				await git(tree, "checkout", "-q", "topic");
				await exec("git", ["-C", tree, "rebase", "other"]);
			},
		],
		[
			"a merge",
			async (tree: string) => {
				await git(tree, "checkout", "-q", "-b", "other", "origin/main");
				await commit(tree, "work.txt", "theirs\n");
				await git(tree, "checkout", "-q", "topic");
				await exec("git", ["-C", tree, "merge", "other"]);
			},
		],
		[
			"a bisect",
			async (tree: string) => {
				await git(tree, "bisect", "start");
			},
		],
	])(
		"keeps the session here while %s is half done in it, saying so",
		async (what, begin) => {
			const home = folder(made, "home");
			const tree = await cloneAt(
				await bareOrigin(made),
				join(home, "projects", "app"),
			);
			await git(tree, "checkout", "-q", "-b", "topic");
			await commit(tree, "work.txt", "ours\n");
			await begin(tree);

			await expect(refusedFrom(home, tree)).rejects.toThrow(
				`${what} is half done in it`,
			);
			expect(
				readHandover(doneFileOf(handover(), ID)),
				"and nothing is carried",
			).toBeUndefined();
		},
	);

	it("keeps the session here for a submodule holding a commit its remote lacks", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		await git(
			tree,
			"-c",
			"protocol.file.allow=always",
			"submodule",
			"add",
			"-q",
			await bareOrigin(made),
			"lib",
		);
		await git(tree, "commit", "-q", "-m", "add lib");
		const lib = join(tree, "lib");
		await git(lib, "config", "user.email", "test@example.com");
		await git(lib, "config", "user.name", "Test");
		await git(lib, "config", "commit.gpgsign", "false");
		await commit(lib, "inner.txt", "unpushed\n");

		await expect(refusedFrom(home, tree)).rejects.toThrow(
			"Its submodule lib holds 1 commit no remote has",
		);
	});

	it.each([
		[
			"on no branch",
			async (home: string) => {
				const { tree } = await started(home);
				await detach(tree);
				return tree;
			},
			"~/projects/app",
		],
		[
			"in the folder a room's shared trees are reached through",
			async (home: string) =>
				(await started(home, join(...ROOM_TREES_LINK, "app", "src"))).tree,
			`~/${[...ROOM_TREES_LINK, "app", "src"].join("/")}`,
		],
		[
			// Where a session a hypha's own tree was cut for is started:
			// such sessions leave today, and one kept for it never would.
			"in a worktree linked to a checkout elsewhere that no record names",
			async (home: string) => {
				const { tree } = await started(home);
				const linked = join(home, "projects", "linked");
				await git(tree, "worktree", "add", "-q", linked, "-b", "side");
				return linked;
			},
			"~/projects/linked",
		],
		[
			// A room's sessions share the checkouts outside its home.
			"in a checkout outside home",
			async () => (await started(folder(made, "shared"))).tree,
			undefined,
		],
		[
			"in the work tool's trees",
			async (home: string) =>
				(await started(home, "state/work/trees/app")).tree,
			"~/state/work/trees/app",
		],
		[
			"in a folder that is no checkout",
			async (home: string) => {
				mkdirSync(join(home, "notes"));
				return join(home, "notes");
			},
			"~/notes",
		],
	])(
		"goes as it did, taking nothing by its folder, where it was started %s",
		async (_where, begin, ran) => {
			const home = folder(made, "home");
			const cwd = await begin(home);

			const { done } = await carriedFrom(home, cwd);

			expect(done?.trees, "no tree is named").toEqual([]);
			expect(done?.cwd, "and its folder is named as it stood").toBe(ran ?? cwd);
		},
	);
});
