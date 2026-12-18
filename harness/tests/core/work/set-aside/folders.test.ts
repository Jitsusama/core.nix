/**
 * The folders in the work state folder the harness never wrote, which
 * a sweep names and counts and takes nothing of, and the one list of
 * the names it does write, held against each writer's own name.
 */

import { randomBytes } from "node:crypto";
import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	ASIDE_CHECKOUTS,
	noteAsideCheckout,
} from "../../../../lib/core/work/kept-work/aside-refs.ts";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import {
	KEPT_OUT,
	unknownFolders,
} from "../../../../lib/core/work/set-aside/folders.ts";
import { FROM_HOME } from "../../../../lib/core/work/snapshot-home.ts";
import {
	setAsideWhole,
	strandedDir,
} from "../../../../lib/core/work/stranded.ts";
import {
	KEPT_BRANCHES,
	keepBranch,
} from "../../../../lib/core/work/sweep-kept-branches.ts";
import { treeIdentity } from "../../../../lib/core/work/tree.ts";
import { WORK_NAMES } from "../../../../lib/core/work/work-names.ts";
import {
	cutTreeDir,
	treeRecordDir,
} from "../../../../lib/internal/work-records.ts";
import { WRITING, writeWhole } from "../../../../lib/internal/write-whole.ts";

/**
 * The folder of takes a sweep couldn't tell its holders of. Its writer
 * is the work extension's, which holds its own name to the list's row
 * by its type, so the name is said here and not read from it.
 */
const UNTOLD = "sweep-untold";

/** The names the list says are written in the work state folder. */
const WORK_FOLDERS = Object.entries(WORK_NAMES)
	.filter(([, row]) => row.in === "state")
	.map(([name]) => name);

let root = "";
beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "work-folders-")));
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** A folder named `name` in the work folder, holding `files` small files. */
function folder(name: string, files: number): string {
	const path = join(root, name);
	mkdirSync(path, { recursive: true });
	for (let file = 0; file < files; file++) {
		writeFileSync(join(path, `${file}.txt`), "x\n");
	}
	return path;
}

it("names a folder the harness never wrote, with its files and megabytes", async () => {
	const laid = folder("aside-1UEH9D", 2);
	mkdirSync(join(laid, "deeper"));
	// Bytes no disk packs smaller, so its megabytes are any disk's.
	writeFileSync(join(laid, "deeper", "big.bin"), randomBytes(2 * 1024 * 1024));

	expect(await unknownFolders([root])).toEqual([
		{ name: "aside-1UEH9D", files: 3, mb: 2 },
	]);
});

it("names none of the folders the harness writes, nor a file or a link beside them", async () => {
	// A link to a folder of the case's own, outside what is read.
	const work = join(root, "work");
	mkdirSync(work);
	for (const name of WORK_FOLDERS) mkdirSync(join(work, name));
	writeFileSync(join(work, "sweep.log"), "{}\n");
	symlinkSync(folder("outside", 3), join(work, "a-link"));

	expect(await unknownFolders([work])).toEqual([]);
});

it("stops counting at one bound between the folders, and names each it reached with none left", async () => {
	folder("a-small", 3);
	folder("laid-by-hand", 12);
	folder("too-late", 3);

	expect(await unknownFolders([root], 10)).toEqual([
		{ name: "a-small", files: 3, mb: 0 },
		{ name: "laid-by-hand", files: 7, mb: 0, more: true },
		{ name: "too-late", files: 0, mb: 0, more: true },
	]);
});

it("reads each folder it is given once, and none that isn't there", async () => {
	folder("one/laid", 1);
	folder("two/other", 1);

	expect(
		await unknownFolders([
			join(root, "one"),
			join(root, "two"),
			join(root, "one"),
			join(root, "none"),
		]),
	).toEqual([
		{ name: "laid", files: 1, mb: 0 },
		{ name: "other", files: 1, mb: 0 },
	]);
});

it("lists exactly the names the harness's writers give their folders", () => {
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));

	expect([...WORK_FOLDERS].sort()).toEqual(
		[
			basename(treeRecordDir()),
			basename(cutTreeDir()),
			basename(strandedDir(cutTreeDir())),
			KEPT_BRANCHES,
			WRITING,
			KEPT_OUT,
			ASIDE_CHECKOUTS,
			UNTOLD,
			FROM_HOME,
		].sort(),
	);
});

it("finds no folder unknown once each writer has written its own", async () => {
	const trees = join(root, "trees");
	const tree = join(trees, "snapshot-a");
	mkdirSync(tree, { recursive: true });
	writeFileSync(join(tree, ".git"), "gitdir: /nowhere\n");
	// The broker's record of a cut, which is written whole beside itself.
	createTreeMemory(join(root, "cut")).remember({
		identity: treeIdentity({
			intent: "worktree",
			repo: { key: "local:repo" },
			purpose: "a case",
			branch: "topic",
		}),
		path: tree,
		providerId: "git-worktree",
		sessions: [],
	});
	// A branch the sweep kept for a session, and a tree set aside whole.
	keepBranch(join(root, KEPT_BRANCHES), {
		checkout: "/a/checkout",
		branch: "topic",
		commit: "0".repeat(40),
		path: tree,
		sessions: ["a-session"],
		takenAt: Date.now(),
	});
	// The note of a repository that holds an ended tree's work.
	noteAsideCheckout(join(root, ASIDE_CHECKOUTS), "/a/checkout");
	// A file the sweep writes whole beside its lock, staged in a folder.
	writeWhole(join(root, "sweep-kept.json"), "{}");
	setAsideWhole(tree, strandedDir(trees));
	mkdirSync(join(root, KEPT_OUT));
	mkdirSync(join(root, UNTOLD));
	// The stores of commits another machine fetched for a snapshot.
	mkdirSync(join(root, FROM_HOME));

	expect(readdirSync(root).sort()).toEqual(
		[...WORK_FOLDERS, "sweep-kept.json"].sort(),
	);
	expect(await unknownFolders([root])).toEqual([]);
});
