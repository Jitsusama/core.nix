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
 * keeps the session where it is, saying why. Each checkout lies under
 * `src`, where the fence keeps a repository's settings read-only: the
 * carry's own git runs outside the fence, and is started in no
 * checkout whose settings a fenced command could have written.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import { roomTreesLink } from "../../../lib/internal/carry/arrival-place.ts";
import { arrivalFolder } from "../../../lib/internal/carry/arrive.ts";
import {
	credentialsRead,
	type ReadsCredentials,
} from "../../../lib/internal/carry/credential-files.ts";
import { underHome } from "../../../lib/internal/carry/handover.ts";
import { CARRY_LEAVES } from "../../../lib/internal/carry/older-files.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { uuidv7 } from "../../../lib/internal/session/uuidv7.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import {
	KEY,
	REPORTS,
	standIn,
} from "../../lib/internal/carry/support/gitleaks.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	detach,
	exec,
	folder,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
import { loaded, session } from "./support/carrying.ts";
import { carriedStart, namesNone, treesOf } from "./support/carrying-start.ts";

/** The link the suite's layout reaches a room's shared trees by. */
const ROOM_TREES_LINK = roomTreesLink() ?? [];
const QUEST = "QEST-20261216-STARTF";
// An id as pi makes one, which holds when its session began: at the
// epoch, so every file a case makes was made since.
const ID = uuidv7(0);
// And one begun an hour from now, which every file here is older than.
const LATE = uuidv7(Date.now() + 3_600_000);

/** The one session these cases carry, and the folders they make. */
const leaving = carriedStart(ID, QUEST);
const { made, handover } = leaving;
/** The session begun after every file here was made. */
const late = carriedStart(LATE, QUEST);

afterEach(() => {
	vi.restoreAllMocks();
	vi.unstubAllEnvs();
	late.cleared();
	leaving.cleared();
});

/** The file of the session `id`, as pi keeps one, saying where it ran and, where given, the log it was rolled over from. */
function fileOf(cwd: string, id = ID, parentSession?: string): string {
	const file = join(folder(made, "sessions"), `2026-12-16_${id}.jsonl`);
	writeFileSync(
		file,
		`${JSON.stringify({ type: "session", id, cwd, parentSession })}\n`,
	);
	return file;
}

/**
 * A checkout of its own at `at` under `home`, on a branch with a
 * commit no remote has, a change never committed and a file never
 * added: the checkout, that commit and its origin.
 */
async function started(home: string, at = "src/app") {
	const origin = await bareOrigin(made);
	const tree = await cloneAt(origin, join(home, at));
	await git(tree, "checkout", "-q", "-b", "topic");
	const head = await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return { tree, head, origin };
}

/** Carries the session started in `cwd` to skiff, keeping what it is told; the session `id` whose done file `left` reads, where one is said, and the read for a credential its carry makes, where a case is about one. */
async function carriedFrom(
	home: string,
	cwd: string,
	id = ID,
	left = leaving,
	reads: () => ReadsCredentials = namesNone,
) {
	loaded(id, QUEST);
	const told: string[] = [];
	await carryThisSession(session(id, cwd, fileOf(cwd, id)), "skiff", {
		home,
		trees: treesOf(home),
		reads,
		note: (text) => {
			told.push(text);
		},
	});
	return { told, done: left.done() };
}

/**
 * The carry of the session started in `cwd`, as it is refused, and
 * the looks taken at whether its run is idle, which winding it down
 * takes.
 */
function refusedFrom(home: string, cwd: string) {
	loaded(ID, QUEST);
	const ctx = session(ID, cwd, fileOf(cwd));
	const idle = vi.spyOn(ctx, "isIdle");
	const carried = carryThisSession(ctx, "skiff", {
		home,
		trees: treesOf(home),
		reads: namesNone,
	});
	return { carried, idle };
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

		expect(named?.own, "marked the session's own").toBe(true);

		const arriving = folder(made, "arriving");
		const scratch = leaving.scratch();
		expect(
			await leaving.arrivedAt(arriving),
			"the arrival goes through whole",
		).toBe(true);
		const placed = underHome(named?.path ?? "", arriving);
		await leaving.cameAsLeft(placed, head);
		expect(
			done === undefined ? undefined : arrivalFolder(done, arriving, scratch),
			"and the session starts in it",
		).toBe(placed);
	});

	it.each([
		[
			"a machine whose own checkout of that repository is on the same branch",
			async (_home: string, origin: string) => {
				const arriving = folder(made, "arriving");
				// Where an arrival looks for a checkout of this origin.
				const theirs = await cloneAt(origin, join(arriving, "src", "origin"));
				await git(theirs, "checkout", "-q", "-b", "topic");
				return { arriving, theirs };
			},
		],
		[
			"the machine it left, where the checkout it was started in is on that branch still",
			async (home: string) => ({
				arriving: home,
				theirs: join(home, "src", "origin"),
			}),
		],
	])(
		"arrives whole on %s, as a clone apart with branches of its own",
		async (_where, there) => {
			const home = folder(made, "home");
			const { tree, head, origin } = await started(home, "src/origin");
			const { done } = await carriedFrom(home, tree);
			const { arriving, theirs } = await there(home, origin);
			const before = await stoodAs(theirs);

			expect(await leaving.arrivedAt(arriving), "whole").toBe(true);

			const placed = underHome(done?.trees[0]?.path ?? "", arriving);
			await leaving.cameAsLeft(placed, head);
			expect(await stoodAs(theirs), "which stands as it stood").toBe(before);
		},
	);

	it("takes the checkout a session was started beneath the top of, and names its folder within that tree", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		mkdirSync(join(tree, "docs"));

		const { done } = await carriedFrom(home, join(tree, "docs"));

		expect(done?.trees, "the checkout goes").toHaveLength(1);
		expect(done?.cwd).toBe(`${done?.trees[0]?.path}/docs`);
	});

	it("takes its earlier carry's files out of the handover with the next, where the next writes none of that name", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		const first = await carriedFrom(home, tree);
		const patch = first.done?.trees[0]?.patch ?? "";
		expect(existsSync(join(handover(), patch)), "the first wrote a patch").toBe(
			true,
		);
		closeLanded(ID);
		// Committed since, so the next carry has no changes to patch.
		await git(tree, "add", "-A");
		await git(tree, "commit", "-q", "-m", "commit the rest");

		const { done } = await carriedFrom(home, tree);

		expect(done?.trees[0]?.patch, "the next names no patch").toBeUndefined();
		expect(existsSync(join(handover(), patch)), "and the first's is gone").toBe(
			false,
		);
	});

	it("leaves a worktree linked to it that lies inside it out of its patch, and where it stood", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		const inside = join(tree, ".worktrees", "side");
		await git(tree, "worktree", "add", "-q", inside, "-b", "side");

		const { done } = await carriedFrom(home, tree);

		const patch = readFileSync(
			join(handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "its own file never added goes").toContain("draft.txt");
		expect(patch, "and the worktree inside it doesn't").not.toContain(
			".worktrees",
		);
		expect(existsSync(join(inside, ".git")), "which stands").toBe(true);
	});

	// The steward's term: what lay there before the session is the
	// person's, and goes to no machine other sessions share. A session's
	// presence says `older-files` on the strength of this carry, and a
	// mover lets it leave by that word: the word goes when this case does.
	it("leaves a file never added that lay there before the session began, and tells the session which stayed", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);

		const { told, done } = await carriedFrom(home, tree, LATE, late);

		const patch = readFileSync(
			join(handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "its change goes").toContain("+changed, never committed");
		expect(patch, "and the older file doesn't").not.toContain("draft.txt");
		expect(CARRY_LEAVES, "which is the word its presence says").toContain(
			"older-files",
		);
		expect(told.join("\n"), "the session is told").toContain(
			'1 file lay there before this session began and is unchanged since, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: "draft.txt". Ask for one where it is needed.',
		);
		expect(
			readFileSync(join(tree, "draft.txt"), "utf8"),
			"and it stands where it lay",
		).toBe("never added\n");
	});

	// The steward's term: a credential never leaves the person's own
	// machine by a carry. A session's presence says `credential-files`
	// on the strength of this carry, and a mover lets it leave by that
	// word: the word goes when this case does.
	it("leaves a file never added that reads as holding a credential, tells the session which, and names in its done file each that went", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		writeFileSync(join(tree, "deploy.key"), KEY);
		const { program } = await standIn(made, REPORTS);

		const { told, done } = await carriedFrom(home, tree, ID, leaving, () =>
			credentialsRead({ program }),
		);

		const patch = readFileSync(
			join(handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "the file made since goes").toContain("draft.txt");
		expect(patch, "and the one read as a credential doesn't").not.toContain(
			"deploy.key",
		);
		expect(patch, "by its name or by what it holds").not.toContain(
			"PRIVATE KEY",
		);
		expect(CARRY_LEAVES, "which is the word its presence says").toContain(
			"credential-files",
		);
		expect(told.join("\n"), "the session is told").toContain(
			'Of its files never added that would have gone, 1 read as holding a credential, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: "deploy.key". Ask for it where it is needed.',
		);
		expect(
			done?.neverAdded,
			"and its done file names what went and counts what stayed",
		).toEqual({
			count: 1,
			bytes: 12,
			files: [{ name: "draft.txt", bytes: 12 }],
			kept: { matched: 1, unread: 0 },
		});
		expect(
			readFileSync(join(tree, "deploy.key"), "utf8"),
			"and it stands where it lay",
		).toBe(KEY);
	});

	// A patch takes every file never added that lies there when it is
	// made, and the read was made before it: what came between the two
	// was read by nothing.
	it("leaves a file never added that was made after its read, and one written again, where they lie, and counts them in its done file", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		writeFileSync(join(tree, "notes.txt"), "a note\n");
		// Made as the read is: after the carry looked at each file.
		const reads: ReadsCredentials = async () => {
			writeFileSync(join(tree, "late.key"), KEY);
			writeFileSync(join(tree, "draft.txt"), KEY);
			return undefined;
		};

		const { done } = await carriedFrom(home, tree, ID, leaving, () => reads);

		const patch = readFileSync(
			join(handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "the file that lies as it was read goes").toContain(
			"notes.txt",
		);
		expect(patch, "the one made since doesn't").not.toContain("late.key");
		expect(patch, "nor the one written again").not.toContain("draft.txt");
		expect(patch, "nor what either holds").not.toContain("PRIVATE KEY");
		expect(done?.neverAdded).toEqual({
			count: 1,
			bytes: 7,
			files: [{ name: "notes.txt", bytes: 7 }],
			since: 2,
		});
		expect(
			readFileSync(join(tree, "late.key"), "utf8"),
			"and each stands where it lay",
		).toBe(KEY);
	});

	// Every other case hands its carry a read. This one hands it none,
	// on a machine a person sits at, so the read is the one a real carry
	// makes: with a gitleaks in the system's own profile the key reads
	// as one, and with none it is read by nothing. It stays either way.
	it("reads for a credential by itself where it is handed no read, so a key never goes from a machine a person sits at", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, undefined);
		const home = folder(made, "home");
		const { tree } = await started(home);
		writeFileSync(join(tree, "deploy.key"), KEY);
		loaded(ID, QUEST);
		const told: string[] = [];

		await carryThisSession(session(ID, tree, fileOf(tree)), "skiff", {
			home,
			trees: treesOf(home),
			note: (text) => {
				told.push(text);
			},
		});

		const done = leaving.done();
		const patch = readFileSync(
			join(handover(), done?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "its change goes").toContain("+changed, never committed");
		expect(patch, "and the key doesn't").not.toContain("deploy.key");
		expect(patch, "by its name or by what it holds").not.toContain(
			"PRIVATE KEY",
		);
		expect(told.join("\n"), "the session is told").toContain(
			"Of its files never added that would have gone,",
		);
		expect(done?.neverAdded, "and its done file counts it").toHaveProperty(
			"kept",
		);
	});

	// A session rolled over into a fresh log has a fresh id: read by
	// that alone, what it made before the roll would stay behind.
	it("takes a file never added that the session made before it was rolled over into a fresh log", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		const rolled = session(LATE, tree, fileOf(tree, LATE, fileOf(tree, ID)));
		loaded(LATE, QUEST);

		await carryThisSession(rolled, "skiff", {
			home,
			trees: treesOf(home),
			reads: namesNone,
		});

		const patch = readFileSync(
			join(handover(), late.done()?.trees[0]?.patch ?? ""),
			"utf8",
		);
		expect(patch, "made by the log it was rolled over from").toContain(
			"draft.txt",
		);
	});

	it("leaves the checkout as it stood, on no record of the work tool's", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home);
		const before = await stoodAs(tree);

		await carriedFrom(home, tree);

		expect(await stoodAs(tree), "nothing of it changed").toBe(before);
		expect(
			leaving.recorded(),
			"and no record names it, which a sweep would read as the session's to remove",
		).toEqual([]);
		expect(
			existsSync(treesOf(home)),
			"and nothing is made in the work tool's trees here",
		).toBe(false);
	});

	it("takes none of the worktrees linked to it, and says how many stay", async () => {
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
				join(home, "src", "app"),
			);
			await git(tree, "checkout", "-q", "-b", "topic");
			await commit(tree, "work.txt", "ours\n");
			await begin(tree);

			const { carried, idle } = refusedFrom(home, tree);

			await expect(carried).rejects.toThrow(`${what} is half done in it`);
			expect(
				idle,
				"refused before its run was wound down, so it ends nothing",
			).not.toHaveBeenCalled();
			expect(leaving.done(), "and nothing is carried").toBeUndefined();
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

		await expect(refusedFrom(home, tree).carried).rejects.toThrow(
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
			"~/src/app",
		],
		[
			"in a checkout that holds nothing of its own, which leaves nothing behind",
			async (home: string) => {
				const tree = await cloneAt(
					await bareOrigin(made),
					join(home, "src", "app"),
				);
				await git(tree, "checkout", "-q", "-b", "topic");
				return tree;
			},
			"~/src/app",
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
				const linked = join(home, "src", "linked");
				await git(tree, "worktree", "add", "-q", linked, "-b", "side");
				return linked;
			},
			"~/src/linked",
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

	// A fenced command writes its settings, and git started in it
	// outside a fence would start what they name. The sessions here run
	// their commands in no fence, so there is nothing to read it in;
	// one that has a fence is carrying-start-fenced.test.ts's.
	it("goes without a checkout whose git settings the fence doesn't keep, where its commands run in no fence, and is told it stays and why", async () => {
		const home = folder(made, "home");
		const { tree } = await started(home, "projects/app");
		const before = await stoodAs(tree);

		const { done, told } = await carriedFrom(home, tree);

		expect(done?.trees, "no tree is named").toEqual([]);
		expect(done?.cwd, "and its folder is named as it stood").toBe(
			"~/projects/app",
		);
		const stays = told.filter((text) =>
			text.includes("a carry left the checkout it was started in"),
		);
		expect(stays, "told once").toHaveLength(1);
		expect(stays[0]).toContain(`${tree}, on no record of the work tool's`);
		expect(stays[0]).toContain("this session's commands run in none");
		expect(await stoodAs(tree), "and the checkout stands as it stood").toBe(
			before,
		);
	});
});
