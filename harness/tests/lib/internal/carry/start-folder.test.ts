/**
 * What a session's own carry would do with the folder it was started
 * in, read through real git: which checkouts it brings, which hold
 * nothing to bring, which no carry takes by their folder, which keep
 * the session where it is, and what the read itself never does.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { roomTreesLink } from "../../../../lib/internal/carry/arrival-place.ts";
import { bringsAnswered } from "../../../../lib/internal/carry/brings.ts";
import {
	type StartPlaces,
	startFolderRead,
} from "../../../../lib/internal/carry/start-folder.ts";
import {
	handedAs,
	ranIn,
	startGoing,
} from "../../../../lib/internal/carry/start-placed.ts";
import { startTakenBy } from "../../../../lib/internal/carry/start-taken.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

/** The link the suite's layout reaches a room's shared trees by. */
const ROOM_TREES_LINK = roomTreesLink() ?? [];
const made: string[] = [];
afterEach(() => {
	vi.restoreAllMocks();
	removeAll(made);
});

/** A machine's home, and the folders a start folder is judged against. */
function machine(largest?: number): StartPlaces {
	const home = folder(made, "home");
	return {
		home,
		trees: join(home, "state", "work", "trees"),
		...(largest === undefined ? {} : { largest }),
	};
}

/**
 * A checkout of its own at `at` under the home of `places`, on a
 * branch, holding nothing no remote has: under `src` unless `at` says
 * otherwise, where the fence keeps a repository's settings read-only.
 */
async function checkout(places: StartPlaces, at = "src/app") {
	const tree = await cloneAt(await bareOrigin(made), join(places.home, at));
	await git(tree, "checkout", "-q", "-b", "topic");
	return tree;
}

/** Such a checkout holding a file never added, so there is work of its own to bring. */
async function working(places: StartPlaces, at?: string) {
	const tree = await checkout(places, at);
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return tree;
}

/** A submodule `lib` added to `tree` and committed: its folder. */
async function withSubmodule(tree: string): Promise<string> {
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
	return lib;
}

/** The kind `folder` is judged, and its why where it has one. */
async function judged(folder: string, places: StartPlaces) {
	const read = await startFolderRead(exec, folder, places);
	return "why" in read ? `${read.kind}: ${read.why}` : read.kind;
}

describe("the folder a session was started in, as its carry would take it", () => {
	it("brings a checkout holding a commit no remote has, a change, or a file never added", async () => {
		const places = machine();
		const ahead = await checkout(places, "src/ahead");
		await commit(ahead, "work.txt", "unpushed\n");
		const changed = await checkout(places, "src/changed");
		writeFileSync(join(changed, "README.md"), "changed, never committed\n");
		const added = await working(places, "src/added");

		expect(await startFolderRead(exec, ahead, places), "a commit").toEqual({
			kind: "brought",
			folder: ahead,
			linked: 0,
			inside: [],
			added: 0,
		});
		expect(await judged(changed, places), "a change").toBe("brought");
		expect(await judged(added, places), "a file never added").toBe("brought");
	});

	// HBZALA's finding on core#12956: nothing said how many go.
	it("counts the files never added that go with it, and none that git ignores", async () => {
		const places = machine();
		const tree = await working(places);
		mkdirSync(join(tree, "notes"));
		writeFileSync(join(tree, "notes", "one.txt"), "never added\n");
		writeFileSync(join(tree, ".git", "info", "exclude"), "*.log\n");
		writeFileSync(join(tree, "build.log"), "ignored\n");

		const read = await startFolderRead(exec, tree, places);

		expect(read.kind === "brought" ? read.added : read.kind).toBe(2);
	});

	it("says a checkout holding nothing of its own is clean, so no tree is made of it for every session that moves", async () => {
		const places = machine();
		const tree = await checkout(places);

		expect(await judged(tree, places)).toBe(
			"clean: It holds nothing of its own: a remote has every commit of its branch, and no file in it is changed or new.",
		);
	});

	it("reads the checkout a folder lies in: named through a link, or beneath its top", async () => {
		const places = machine();
		const tree = await working(places);
		symlinkSync(tree, join(places.home, "link"));
		mkdirSync(join(tree, "docs", "deep"), { recursive: true });
		const brought = {
			kind: "brought",
			folder: tree,
			linked: 0,
			inside: [],
			added: 1,
		};

		expect(
			await startFolderRead(exec, join(places.home, "link"), places),
			"through a link",
		).toEqual(brought);
		expect(
			await startFolderRead(exec, join(tree, "docs", "deep"), places),
			"beneath its top",
		).toEqual(brought);
	});

	it("counts the worktrees linked to it, and reads none of them", async () => {
		const places = machine();
		const tree = await working(places);
		await git(tree, "worktree", "add", "-q", join(places.home, "a"), "-b", "a");
		await git(tree, "worktree", "add", "-q", join(places.home, "b"), "-b", "b");
		// A rebase half done in one of them is that worktree's, not this checkout's.
		mkdirSync(join(tree, ".git", "worktrees", "a", "rebase-merge"));

		expect(await startFolderRead(exec, tree, places)).toEqual({
			kind: "brought",
			folder: tree,
			linked: 2,
			inside: [],
			added: 1,
		});
	});

	it("names a worktree linked to it that lies inside it, never added, for its patch to leave out", async () => {
		const places = machine();
		const tree = await working(places);
		const inside = join(tree, ".worktrees", "side");
		await git(tree, "worktree", "add", "-q", inside, "-b", "side");

		expect(await startFolderRead(exec, tree, places)).toEqual({
			kind: "brought",
			folder: tree,
			linked: 1,
			inside: [".worktrees/side/"],
			added: 1,
		});
	});

	it.each([
		["the home folder", "", "It is the home folder, or holds it"],
		[
			"the work tool's trees",
			"state/work/trees/app",
			"It lies in the work tool's trees",
		],
		[
			"a room's shared trees",
			join(...ROOM_TREES_LINK, "app", "src"),
			"It lies in the folder a room's shared trees are reached through",
		],
	])(
		"takes none by its folder that lies in %s, which goes another way",
		async (_where, at, why) => {
			const places = machine();
			const tree = await working(places, at);

			expect(await judged(tree, places)).toContain(`apart: ${why}`);
		},
	);

	// A fenced command writes such a checkout's settings, and git run
	// here, outside every fence, would start what they name.
	it.each([
		["a folder the fence keeps no repository's settings in", "projects/app"],
		["a hypha's scratch", ".cache/pi/scratch/QEST-1/clone"],
	])(
		"starts no git in a checkout that lies in %s, and says only a read inside a fence may read it",
		async (_where, at) => {
			const places = machine();
			const tree = await working(places, at);
			const asked: string[] = [];
			const recording: Exec = (command, args) => {
				asked.push(command);
				return exec(command, args);
			};

			expect(await startFolderRead(recording, join(tree, "."), places)).toEqual(
				{ kind: "fenced", folder: tree },
			);
			expect(asked, "the programs it started").toEqual([]);
		},
	);

	it("refuses such a checkout with a rebase half done, which it tells with no git", async () => {
		const places = machine();
		const tree = await working(places, "projects/app");
		mkdirSync(join(tree, ".git", "rebase-merge"));
		const none: Exec = () => {
			throw new Error("a program was started");
		};

		expect(await judged(tree, places)).toContain(
			"refused: It can't go while a rebase is half done in it",
		);
		expect((await startFolderRead(none, tree, places)).kind).toBe("refused");
	});

	it("takes none by its folder that lies outside home, where a machine keeps what its sessions share", async () => {
		const places = machine();
		const shared = await working(
			{ ...places, home: folder(made, "shared") },
			"src/app",
		);
		// A room's home reaches such a checkout through a link.
		symlinkSync(join(shared, ".."), join(places.home, "src"));

		expect(await judged(join(places.home, "src", "app"), places)).toContain(
			"apart: It lies outside the home folder",
		);
	});

	it("takes none by its folder that is a worktree linked to a checkout elsewhere, or a submodule, so a session started in one leaves as it did", async () => {
		const places = machine();
		const tree = await checkout(places);
		const linked = join(places.home, "src", "linked");
		await git(tree, "worktree", "add", "-q", linked, "-b", "side");
		const lib = await withSubmodule(tree);

		expect(await judged(linked, places), "a linked worktree").toContain(
			"apart: It is a worktree linked to a checkout elsewhere, or a submodule",
		);
		expect(await judged(lib, places), "a submodule").toContain(
			"apart: It is a worktree linked to a checkout elsewhere, or a submodule",
		);
	});

	it("takes none by its folder that lies in no checkout, in a checkout's own git folder, or in one on no branch", async () => {
		const places = machine();
		const tree = await working(places);
		mkdirSync(join(places.home, "src", "notes"));
		const detached = await working(places, "src/pinned");
		await git(detached, "checkout", "-q", "--detach");

		expect(
			await judged(join(places.home, "src", "notes"), places),
			"in no checkout",
		).toContain("apart: It lies in no git checkout");
		expect(await judged(join(tree, ".git", "refs"), places), "in .git").toBe(
			"apart: It lies in a checkout's own git folder, where no work is.",
		);
		expect(await judged(join(places.home, "gone"), places), "gone").toBe(
			"apart: Nothing stands there.",
		);
		expect(await judged(detached, places), "on no branch").toContain(
			"apart: It is on no branch",
		);
	});

	// An arrival refuses such an origin, so it is refused where its
	// work still is, and not found stranded once its session has left.
	it("refuses one whose origin names a program for git to start", async () => {
		const places = machine();
		const bridged = await checkout(places, "src/bridged");
		await git(
			bridged,
			"config",
			"remote.origin.url",
			"hg::https://example.com/app",
		);

		expect(await judged(bridged, places)).toBe(
			"refused: Its origin names a program for git to start, which no machine takes from a done file, so it isn't carried: point its origin at an address git reaches itself first.",
		);
	});

	it("refuses one with no origin, with no commit, or whose settings name another work tree", async () => {
		const places = machine();
		const unset = await checkout(places, "src/unset");
		await git(unset, "remote", "remove", "origin");
		const unborn = join(places.home, "src", "unborn");
		mkdirSync(unborn, { recursive: true });
		await git(unborn, "init", "-q", "-b", "main");
		const elsewhere = await checkout(places, "src/elsewhere");
		await git(elsewhere, "config", "core.worktree", join(places.home, "other"));

		expect(await judged(unset, places)).toBe(
			"refused: It has no origin, so the other machine has nowhere to clone it from.",
		);
		expect(await judged(unborn, places)).toContain(
			"refused: It has no commit yet",
		);
		expect(await judged(elsewhere, places)).toContain(
			"refused: Its settings name another folder as its work tree",
		);
	});

	it.each([
		["rebase-merge", true, "a rebase"],
		["rebase-apply", true, "a rebase"],
		["MERGE_HEAD", false, "a merge"],
		["CHERRY_PICK_HEAD", false, "a cherry-pick"],
		["REVERT_HEAD", false, "a revert"],
		["BISECT_LOG", false, "a bisect"],
	] as const)(
		"refuses one whose git folder holds %s, as git leaves it while that is half done",
		async (left, isFolder, what) => {
			const places = machine();
			const tree = await working(places);
			if (isFolder) mkdirSync(join(tree, ".git", left));
			else writeFileSync(join(tree, ".git", left), "");

			expect(await judged(tree, places)).toContain(
				`refused: It can't go while ${what} is half done in it`,
			);
		},
	);

	it("refuses one whose submodule holds a change staged or a file never added, and brings one whose submodule is clean", async () => {
		const places = machine();
		const tree = await checkout(places);
		const lib = await withSubmodule(tree);
		expect(await judged(tree, places), "clean").toBe("brought");

		writeFileSync(join(lib, "draft.txt"), "never added\n");
		expect(await judged(tree, places), "a file never added").toContain(
			"refused: Its submodule lib holds a change staged or a file never added",
		);

		await git(lib, "add", "draft.txt");
		expect(await judged(tree, places), "a change staged").toContain(
			"refused: Its submodule lib holds a change staged or a file never added",
		);
	});

	it("refuses one whose submodule holds a commit on a branch no remote has, and not for one only a tag reaches", async () => {
		const places = machine();
		const tree = await checkout(places);
		const lib = await withSubmodule(tree);
		// A commit only a tag reaches: no push from there is owed for it.
		await git(lib, "checkout", "-q", "--detach");
		await commit(lib, "tagged.txt", "kept by a tag\n");
		await git(lib, "tag", "kept");
		await git(lib, "checkout", "-q", "-");
		expect(await judged(tree, places), "only a tag reaches it").toBe("brought");

		await git(lib, "checkout", "-q", "-b", "inner");
		await commit(lib, "inner.txt", "unpushed\n");
		expect(await judged(tree, places), "on a branch").toContain(
			"refused: Its submodule lib holds 1 commit no remote has",
		);
	});

	it("refuses one whose index names a repository inside it that keeps its own git folder there, which .gitmodules never named", async () => {
		const places = machine();
		const tree = await checkout(places);
		await cloneAt(await bareOrigin(made), join(tree, "vendored"));
		await git(tree, "add", "vendored");
		await git(tree, "commit", "-q", "-m", "add vendored");

		expect(await judged(tree, places)).toContain(
			"refused: It holds a repository of its own at vendored whose git folder lies outside the checkout's own",
		);
	});

	it("refuses one whose index names more repositories inside it than a carry reads", async () => {
		const places = machine();
		const tree = await checkout(places);
		const head = await git(tree, "rev-parse", "HEAD");
		for (let one = 0; one < 21; one++) {
			await git(
				tree,
				"update-index",
				"--add",
				"--cacheinfo",
				`160000,${head},sub-${one}`,
			);
		}

		expect(await judged(tree, places)).toContain(
			"refused: It has 21 submodules, more than the 20 a carry reads",
		);
	});

	it("refuses one holding another repository never added, which a patch can't carry", async () => {
		const places = machine();
		const tree = await checkout(places);
		await cloneAt(await bareOrigin(made), join(tree, "vendored"));

		expect(await judged(tree, places)).toContain(
			"refused: It holds another repository, vendored/, never added and not ignored",
		);
	});

	it("refuses one whose commits no remote has, or files never added, pass what the share carries", async () => {
		const small = machine(64);
		const ahead = await checkout(small, "src/ahead");
		await commit(ahead, "work.txt", `${"unpushed ".repeat(64)}\n`);
		const added = await checkout(small, "src/added");
		writeFileSync(join(added, "draft.txt"), "x".repeat(65));

		expect(await judged(ahead, small)).toContain(
			"refused: Its commits no remote has take",
		);
		expect(await judged(added, small)).toBe(
			"refused: Its files never added take 65 bytes, over the 64 bytes the share carries in one file: have git ignore what needn't go, or move it out, first.",
		);
	});

	it("says a checkout git can't read is unread: how git ended, at which git, and none of its words", async () => {
		const places = machine();
		const tree = await working(places);
		const failing: Exec = async () => ({ code: 128, stdout: "", stderr: "x" });
		const slow: Exec = async () => ({ code: 124, stdout: "", stderr: "" });

		expect(await startFolderRead(failing, tree, places)).toEqual({
			kind: "unread",
			why: "Git ended 128 reading it (git symbolic-ref); what it said isn't passed on.",
		});
		expect(await startFolderRead(slow, tree, places)).toEqual({
			kind: "unread",
			why: "Git took longer than 10 seconds reading it (git symbolic-ref).",
		});
	});

	it("says a checkout is unread where git answers a count with no number, and never that it holds none", async () => {
		const places = machine();
		const tree = await working(places);
		const wordless: Exec = async (_command, args) => ({
			code: 0,
			stdout: args.includes("remote.origin.url") ? "somewhere\n" : "",
			stderr: "",
		});

		expect(await startFolderRead(wordless, tree, places)).toEqual({
			kind: "unread",
			why: "Git gave no number for the size of its commits no remote has.",
		});
	});

	it("says a checkout is unread once its whole read has taken a minute, however quick each git was", async () => {
		const places = machine();
		const tree = await working(places);
		// Each look at the clock finds twenty seconds gone.
		let now = 0;
		vi.spyOn(Date, "now").mockImplementation(() => {
			now += 20_000;
			return now;
		});

		const read = await startFolderRead(exec, tree, places);

		expect(read.kind === "unread" ? read.why : read.kind).toContain(
			"Reading it took longer than 60 seconds in all",
		);
	});

	it("gives every git it runs the checkout whole, no monitor, no hooks and no lock, in a repository inside it too", async () => {
		const places = machine();
		const tree = await checkout(places);
		await withSubmodule(tree);
		const asked: (readonly string[])[] = [];
		const recording: Exec = (command, args) => {
			asked.push([command, ...args]);
			return exec(command, args);
		};

		await startFolderRead(recording, tree, places);

		expect(asked.length, "it asked git").toBeGreaterThan(8);
		expect(
			asked.some((words) => words.includes(`--git-dir=${tree}/lib/.git`)),
			"in the submodule too",
		).toBe(true);
		for (const words of asked) {
			expect(words.slice(0, 7), words.join(" ")).toEqual([
				"git",
				"--no-pager",
				"--no-optional-locks",
				"-c",
				"core.fsmonitor=false",
				"-c",
				"core.hooksPath=/dev/null",
			]);
			expect(words[7], words.join(" ")).toMatch(/^--git-dir=/);
			expect(words[8], words.join(" ")).toMatch(/^--work-tree=/);
		}
	});
});

describe("pi-carry brings, as it answers", () => {
	it("exits 66 and says why on stderr alone where the folder couldn't be read", async () => {
		const places = machine();
		const tree = await working(places);
		const failing: Exec = async () => ({ code: 128, stdout: "", stderr: "x" });
		const out = vi.spyOn(process.stdout, "write").mockReturnValue(true);
		const err = vi.spyOn(process.stderr, "write").mockReturnValue(true);

		const code = await bringsAnswered(["brings", tree], {}, places, failing);

		expect(code).toBe(66);
		expect(out, "nothing on stdout").not.toHaveBeenCalled();
		expect(err).toHaveBeenCalledWith(
			`pi-carry: ${tree} wasn't read: Git ended 128 reading it (git symbolic-ref); what it said isn't passed on.\n`,
		);
	});
});

describe("the checkout a session was started in, as its carry takes it", () => {
	it("takes none that a tree it takes already holds", async () => {
		const places = machine();
		const tree = await working(places);
		mkdirSync(join(tree, "docs"));

		expect(
			await startTakenBy("s-1", tree, [tree], places, exec),
			"the tree itself",
		).toBeUndefined();
		expect(
			await startTakenBy("s-1", join(tree, "docs"), [tree], places, exec),
			"a folder inside it",
		).toBeUndefined();
	});

	it("takes none that holds nothing of its own", async () => {
		const places = machine();
		const tree = await checkout(places);

		expect(await startTakenBy("s-1", tree, [], places, exec)).toBeUndefined();
	});

	it("names it at a place of its own in the work tool's trees, by its name, the session and its path", async () => {
		const places = machine();
		const tree = await working(places);

		const one = await startTakenBy("s-1", tree, [], places, exec);
		const other = await startTakenBy("s-2", tree, [], places, exec);

		expect(startGoing(one)?.place).toMatch(
			new RegExp(`^${places.trees}/app-[0-9a-f]{16}$`),
		);
		expect(
			startGoing(other)?.place,
			"another session's lies elsewhere",
		).not.toBe(startGoing(one)?.place);
	});

	it("takes none where the work tool cuts its trees outside home, so no place could be named for it", async () => {
		const places = { ...machine(), trees: folder(made, "trees") };
		const tree = await working(places);

		expect(await judged(tree, places)).toContain(
			"apart: The work tool cuts its trees outside the home folder here",
		);
		expect(
			await startTakenBy("s-1", tree, [], places, exec),
			"so the session goes as it did",
		).toBeUndefined();
	});
});

describe("how a done file names a checkout taken by its folder", () => {
	const start = {
		folder: "/home/kestrel/src/app",
		place: "/home/kestrel/state/trees/app-0123",
	};
	const tree = {
		path: "~/src/app",
		origin: "o",
		branch: "b",
		head: "h",
		needs: [],
	};

	it("names its tree at its place, as the session's own, and every other tree as it was read", () => {
		expect(handedAs(tree, start.folder, "/home/kestrel", start)).toEqual({
			...tree,
			path: "~/state/trees/app-0123",
			own: true,
		});
		expect(
			handedAs(tree, "/home/kestrel/src/other", "/home/kestrel", start),
			"another tree",
		).toBe(tree);
		expect(handedAs(tree, start.folder, "/home/kestrel", undefined)).toBe(tree);
	});

	it("names the session's folder within that place, where it ran in the checkout or beneath it", () => {
		expect(ranIn(start.folder, "/home/kestrel", [], start)).toBe(
			"~/state/trees/app-0123",
		);
		expect(ranIn(`${start.folder}/docs`, "/home/kestrel", [], start)).toBe(
			"~/state/trees/app-0123/docs",
		);
		expect(
			ranIn("/home/kestrel/src/apple", "/home/kestrel", [], start),
			"a folder beside it",
		).toBe("~/src/apple");
	});
});
