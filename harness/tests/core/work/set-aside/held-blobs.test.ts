/**
 * Whether the repository a tree was cut from holds a file's blob, read
 * with no git run, against repositories real git wrote.
 */

import { execFileSync } from "node:child_process";
import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import {
	blobName,
	type HeldBlobs,
	heldBlobsOf,
	namedGitDir,
} from "../../../../lib/core/work/set-aside/held-blobs.ts";
import { disposeRepo, git } from "../../../support/git-fixture.ts";
import { type Bench, bench, cutTree } from "./support/cut-aside.ts";

const made: Bench[] = [];
const opened: HeldBlobs[] = [];
afterEach(() => {
	for (const blobs of opened.splice(0)) blobs.close();
	for (const at of made.splice(0)) {
		disposeRepo(at.repo);
		rmSync(at.root, { recursive: true, force: true });
	}
});

/** A bench this file removes once its case ends. */
async function benchHere(files?: Record<string, string>): Promise<Bench> {
	const at = await bench(files);
	made.push(at);
	return at;
}

/** The blobs of the repository the tree at `tree` names, closed after the case. */
function blobsOf(tree: string): HeldBlobs {
	const blobs = heldBlobsOf(join(tree, ".git"));
	if (blobs === undefined) throw new Error("no objects were found to read");
	opened.push(blobs);
	return blobs;
}

/** Whether `blobs` holds what stands at `path`. */
function holds(blobs: HeldBlobs, path: string): boolean {
	const name = blobName(path);
	return name !== undefined && blobs.holds(name);
}

/** Whether `blobs` holds what stands at `path`, in a word a failure can say. */
function heldBy(blobs: HeldBlobs, path: string): "held" | "not held" {
	return holds(blobs, path) ? "held" : "not held";
}

it("names a file's content as git does", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");

	expect(blobName(join(tree, "src/main.ts"))?.toString("hex")).toBe(
		await git(tree, "rev-parse", "HEAD:src/main.ts"),
	);
});

it("finds a blob the repository keeps loose, and not one it never held", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	const blobs = blobsOf(tree);
	writeFileSync(join(tree, "notes.md"), "written by a reader\n");

	expect(heldBy(blobs, join(tree, "src/main.ts"))).toBe("held");
	expect(heldBy(blobs, join(tree, "notes.md"))).toBe("not held");
});

it("finds a blob the repository keeps in a pack", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	await git(at.repo, "repack", "-a", "-d", "-q");
	// No loose object is left to answer in the pack's place.
	expect(
		readdirSync(join(at.repo, ".git", "objects")).filter(
			(name) => name.length === 2,
		),
	).toEqual([]);

	const blobs = blobsOf(tree);

	expect(heldBy(blobs, join(tree, "src/main.ts"))).toBe("held");
	expect(heldBy(blobs, join(tree, "README.md"))).toBe("held");
	writeFileSync(join(tree, "README.md"), "changed since\n");
	expect(heldBy(blobs, join(tree, "README.md"))).toBe("not held");
});

it("finds each of a pack's many blobs, and none it lacks", async () => {
	// Enough that many names share a first byte, so each is found by
	// halving the run that shares it and not at the first look.
	const files = Object.fromEntries(
		Array.from({ length: 1500 }, (_, at) => [`many/${at}.txt`, `file ${at}\n`]),
	);
	const at = await benchHere(files);
	const tree = await cutTree(at, "snapshot-a");
	await git(at.repo, "repack", "-a", "-d", "-q");
	const blobs = blobsOf(tree);

	const missed = Object.keys(files).filter(
		(path) => !holds(blobs, join(tree, path)),
	);
	expect(missed).toEqual([]);
	for (let other = 0; other < 200; other++) {
		writeFileSync(join(tree, "many/0.txt"), `never committed ${other}\n`);
		expect(heldBy(blobs, join(tree, "many/0.txt"))).toBe("not held");
	}
});

it("names a link by the path it names, as git stores one", async () => {
	const at = await benchHere();
	symlinkSync("src/main.ts", join(at.repo, "main"));
	await git(at.repo, "add", "main");
	await git(at.repo, "commit", "-q", "-m", "a link");
	const tree = await cutTree(at, "snapshot-a");
	const blobs = blobsOf(tree);

	expect(heldBy(blobs, join(tree, "main"))).toBe("held");
	symlinkSync("elsewhere", join(tree, "other"));
	expect(heldBy(blobs, join(tree, "other"))).toBe("not held");
});

it("reads the repository still, once git's entry for the tree is gone", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	rmSync(join(at.repo, ".git", "worktrees"), { recursive: true });

	expect(heldBy(blobsOf(tree), join(tree, "src/main.ts"))).toBe("held");
});

it("reads the objects a repository borrows from another", async () => {
	const at = await benchHere();
	const borrower = join(at.root, "borrower");
	await git(at.root, "clone", "-q", "--shared", at.repo, borrower);
	const tree = join(at.trees, "snapshot-b");
	await git(borrower, "worktree", "add", "-q", "--detach", tree, "HEAD");

	expect(heldBy(blobsOf(tree), join(tree, "src/main.ts"))).toBe("held");
});

it("finds no objects where the repository is gone", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	rmSync(join(at.repo, ".git"), { recursive: true });

	expect(heldBlobsOf(join(tree, ".git"))).toBeUndefined();
});

it("reads none of a repository that names its objects by SHA-256", async () => {
	const root = mkdtempSync(join(tmpdir(), "held-blobs-sha256-"));
	try {
		execFileSync("git", ["init", "-q", "--object-format=sha256", root]);
		const tree = join(root, "tree");
		mkdirSync(tree);
		writeFileSync(join(tree, ".git"), `gitdir: ${join(root, ".git")}\n`);

		expect(heldBlobsOf(join(tree, ".git"))).toBeUndefined();
	} finally {
		rmSync(root, { recursive: true, force: true });
	}
});

it("names no git folder from a `.git` that says none by a whole path", async () => {
	const at = await benchHere();
	writeFileSync(join(at.root, "relative"), "gitdir: ../somewhere\n");
	writeFileSync(join(at.root, "other"), "not a git file\n");
	mkdirSync(join(at.root, "folder"));

	expect(namedGitDir(join(at.root, "relative"))).toBeUndefined();
	expect(namedGitDir(join(at.root, "other"))).toBeUndefined();
	expect(namedGitDir(join(at.root, "folder"))).toBeUndefined();
	expect(namedGitDir(join(at.root, "none"))).toBeUndefined();
});

it("names nothing for what is neither a file nor a link", async () => {
	const at = await benchHere();

	expect(blobName(at.trees)).toBeUndefined();
	expect(blobName(join(at.trees, "none"))).toBeUndefined();
});
