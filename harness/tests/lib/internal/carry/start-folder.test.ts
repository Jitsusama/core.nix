/**
 * What a session's own carry would do with the folder it was started
 * in, read through real git: which checkouts it brings, which no
 * carry takes by their folder, which keep the session where it is,
 * and what the read itself never does.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { ROOM_TREES_LINK } from "../../../../lib/internal/carry/arrival-place.ts";
import { bringsAnswered } from "../../../../lib/internal/carry/brings.ts";
import {
	type StartPlaces,
	startFolderRead,
} from "../../../../lib/internal/carry/start-folder.ts";
import {
	handedAs,
	ranIn,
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

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine's home, and the folders a start folder is judged against. */
function machine(largest?: number): StartPlaces {
	const home = folder(made, "home");
	return {
		home,
		trees: join(home, "state", "work", "trees"),
		scratches: join(home, "cache", "scratch"),
		...(largest === undefined ? {} : { largest }),
	};
}

/** A checkout of its own at `at` under the home of `places`, on a branch. */
async function checkout(places: StartPlaces, at = "projects/app") {
	const tree = await cloneAt(await bareOrigin(made), join(places.home, at));
	await git(tree, "checkout", "-q", "-b", "topic");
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
	return read.kind === "brought" ? read.kind : `${read.kind}: ${read.why}`;
}

describe("the folder a session was started in, as its carry would take it", () => {
	it("brings a checkout of its own on a branch with an origin, clean or not", async () => {
		const places = machine();
		const tree = await checkout(places);
		expect(await startFolderRead(exec, tree, places), "clean").toEqual({
			kind: "brought",
			folder: tree,
			linked: 0,
		});

		await commit(tree, "work.txt", "unpushed\n");
		writeFileSync(join(tree, "draft.txt"), "never added\n");

		expect(await judged(tree, places), "with work no remote has").toBe(
			"brought",
		);
	});

	it("reads a checkout named through a link as the folder it leads to", async () => {
		const places = machine();
		const tree = await checkout(places);
		symlinkSync(tree, join(places.home, "link"));

		expect(
			await startFolderRead(exec, join(places.home, "link"), places),
		).toEqual({ kind: "brought", folder: tree, linked: 0 });
	});

	it("counts the worktrees linked to it, and reads none of them", async () => {
		const places = machine();
		const tree = await checkout(places);
		await git(tree, "worktree", "add", "-q", join(places.home, "a"), "-b", "a");
		await git(tree, "worktree", "add", "-q", join(places.home, "b"), "-b", "b");
		// A rebase half done in one of them is that worktree's, not this checkout's.
		mkdirSync(join(tree, ".git", "worktrees", "a", "rebase-merge"));

		expect(await startFolderRead(exec, tree, places)).toEqual({
			kind: "brought",
			folder: tree,
			linked: 2,
		});
	});

	it.each([
		["the home folder", "", "It is the home folder, or holds it"],
		[
			"a hypha's scratch",
			"cache/scratch/QEST-1/clone",
			"It lies in a hypha's scratch",
		],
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
			const tree = await checkout(places, at);

			expect(await judged(tree, places)).toContain(`apart: ${why}`);
		},
	);

	it("takes none by its folder that lies outside home, where a machine keeps what its sessions share", async () => {
		const places = machine();
		const shared = await checkout(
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
		const linked = join(places.home, "projects", "linked");
		await git(tree, "worktree", "add", "-q", linked, "-b", "side");
		const lib = await withSubmodule(tree);

		expect(await judged(linked, places), "a linked worktree").toContain(
			"apart: It is a worktree linked to a checkout elsewhere, or a submodule",
		);
		expect(await judged(lib, places), "a submodule").toContain(
			"apart: It is a worktree linked to a checkout elsewhere, or a submodule",
		);
	});

	it("takes none by its folder that is no checkout's top, or on no branch", async () => {
		const places = machine();
		const tree = await checkout(places);
		mkdirSync(join(tree, "docs"));
		const detached = await checkout(places, "projects/pinned");
		await git(detached, "checkout", "-q", "--detach");

		expect(await judged(join(tree, "docs"), places), "inside one").toContain(
			"apart: It is no git checkout's top",
		);
		expect(await judged(join(places.home, "gone"), places), "gone").toBe(
			"apart: Nothing stands there.",
		);
		expect(await judged(detached, places), "on no branch").toContain(
			"apart: It is on no branch",
		);
	});

	it("refuses one with no origin, with no commit, or whose settings name another work tree", async () => {
		const places = machine();
		const unset = await checkout(places, "projects/unset");
		await git(unset, "remote", "remove", "origin");
		const unborn = join(places.home, "projects", "unborn");
		mkdirSync(unborn, { recursive: true });
		await git(unborn, "init", "-q", "-b", "main");
		const elsewhere = await checkout(places, "projects/elsewhere");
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
		const ahead = await checkout(small, "projects/ahead");
		await commit(ahead, "work.txt", `${"unpushed ".repeat(64)}\n`);
		const added = await checkout(small, "projects/added");
		writeFileSync(join(added, "draft.txt"), "x".repeat(65));

		expect(await judged(ahead, small)).toContain(
			"refused: Its commits no remote has take",
		);
		expect(await judged(added, small)).toBe(
			"refused: Its files never added take 65 bytes, over the 64 bytes the share carries in one file: have git ignore what needn't go, or move it out, first.",
		);
	});

	it("says a checkout git can't read is unread, with how git ended and none of its words", async () => {
		const places = machine();
		const tree = await checkout(places);
		const failing: Exec = async () => ({
			code: 128,
			stdout: "",
			stderr: "fatal: a fenced command's words\n",
		});
		const slow: Exec = async () => ({ code: 124, stdout: "", stderr: "" });

		expect(await startFolderRead(failing, tree, places)).toEqual({
			kind: "unread",
			why: "Git ended 128 reading it; what it said isn't passed on.",
		});
		expect(await startFolderRead(slow, tree, places)).toEqual({
			kind: "unread",
			why: "Git took longer than 10 seconds reading it.",
		});
	});
});

describe("pi-carry brings, as it answers", () => {
	it("exits 66 and says why on stderr alone where the folder couldn't be read", async () => {
		const places = machine();
		const tree = await checkout(places);
		const failing: Exec = async () => ({ code: 128, stdout: "", stderr: "x" });

		expect(await bringsAnswered(["brings", tree], {}, places, failing)).toBe(
			66,
		);
	});
});

describe("the checkout a session was started in, as its carry takes it", () => {
	it("takes none that a tree it takes already holds", async () => {
		const places = machine();
		const tree = await checkout(places);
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

	it("names it at a place of its own in the work tool's trees, by its name, the session and its path", async () => {
		const places = machine();
		const tree = await checkout(places);

		const one = await startTakenBy("s-1", tree, [], places, exec);
		const other = await startTakenBy("s-2", tree, [], places, exec);

		expect(one?.place).toMatch(
			new RegExp(`^${places.trees}/app-[0-9a-f]{16}$`),
		);
		expect(other?.place, "another session's lies elsewhere").not.toBe(
			one?.place,
		);
	});

	it("takes none where the work tool cuts its trees outside home, so no place could be named for it", async () => {
		const places = { ...machine(), trees: folder(made, "trees") };
		const tree = await checkout(places);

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
		folder: "/home/kestrel/projects/app",
		place: "/home/kestrel/state/trees/app-0123",
	};
	const tree = {
		path: "~/projects/app",
		origin: "o",
		branch: "b",
		head: "h",
		needs: [],
	};

	it("names its tree at its place, and every other tree as it was read", () => {
		expect(handedAs(tree, start.folder, "/home/kestrel", start).path).toBe(
			"~/state/trees/app-0123",
		);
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
			ranIn("/home/kestrel/projects/apple", "/home/kestrel", [], start),
			"a folder beside it",
		).toBe("~/projects/apple");
	});
});
