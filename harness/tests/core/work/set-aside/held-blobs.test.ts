/**
 * Whether the repository a tree was cut from holds a file's blob, read
 * with no git run, against repositories real git wrote.
 */

import { execFileSync } from "node:child_process";
import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	statSync,
	symlinkSync,
	truncateSync,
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
	if ("unread" in blobs) throw new Error(blobs.unread);
	opened.push(blobs);
	return blobs;
}

/** A length no file of these cases reaches. */
const ANY_LENGTH = 64 * 1024 * 1024;

/** Git's name for what stands at `path`, in hex, or nothing. */
function nameOf(path: string, mostBytes = ANY_LENGTH): string | undefined {
	return blobName(path, mostBytes)?.name.toString("hex");
}

/** Whether `blobs` holds what stands at `path`. */
function holds(blobs: HeldBlobs, path: string): boolean {
	const named = blobName(path, ANY_LENGTH);
	return named !== undefined && blobs.holds(named.name);
}

/** The objects folder of the bench's repository. */
function objects(at: Bench): string {
	return join(at.repo, ".git", "objects");
}

/** Whether `blobs` holds what stands at `path`, in a word a failure can say. */
function heldBy(blobs: HeldBlobs, path: string): "held" | "not held" {
	return holds(blobs, path) ? "held" : "not held";
}

it("names a file's content as git does", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");

	expect(nameOf(join(tree, "src/main.ts"))).toBe(
		await git(tree, "rev-parse", "HEAD:src/main.ts"),
	);
});

it("names an empty file and one longer than it reads at once as git does", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	writeFileSync(join(tree, "empty"), "");
	writeFileSync(join(tree, "long.bin"), Buffer.alloc(3 * 1024 * 1024 + 7, 9));

	expect(nameOf(join(tree, "empty"))).toBe(
		await git(tree, "hash-object", "empty"),
	);
	expect(nameOf(join(tree, "long.bin"))).toBe(
		await git(tree, "hash-object", "long.bin"),
	);
	expect(blobName(join(tree, "long.bin"), ANY_LENGTH)?.bytes).toBe(
		3 * 1024 * 1024 + 7,
	);
});

it("names no file longer than its bound, and reads none of it", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	// A claim of 64 GiB that holds nothing, as a sandboxed command can lay.
	writeFileSync(join(tree, "sparse.bin"), "");
	truncateSync(join(tree, "sparse.bin"), 64 * 1024 ** 3);

	const started = Date.now();

	expect(nameOf(join(tree, "sparse.bin"))).toBeUndefined();
	expect(Date.now() - started).toBeLessThan(2_000);
	// At its bound a file is still named; a byte past it, not.
	expect(nameOf(join(tree, "src/main.ts"), 11)).toBeDefined();
	expect(nameOf(join(tree, "src/main.ts"), 10)).toBeUndefined();
});

it("believes no loose object left empty, as a disk that filled leaves one", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	const name = await git(tree, "rev-parse", "HEAD:src/main.ts");
	const object = join(objects(at), name.slice(0, 2), name.slice(2));
	rmSync(object, { force: true });
	writeFileSync(object, "");

	expect(heldBy(blobsOf(tree), join(tree, "src/main.ts"))).toBe("not held");
});

it.each([
	{
		named: "left without its pack, as a repack that stopped leaves one",
		break: (pack: string, index: string) =>
			rmSync(join(pack, index.replace(/\.idx$/, ".pack")), { force: true }),
	},
	{
		named: "cut shorter than the names it counts",
		break: (pack: string, index: string) => {
			// Git writes one read-only.
			chmodSync(join(pack, index), 0o644);
			truncateSync(join(pack, index), statSync(join(pack, index)).size - 200);
		},
	},
])("believes no pack index $named", async ({ break: broken }) => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	await git(at.repo, "repack", "-a", "-d", "-q");
	const pack = join(objects(at), "pack");
	const index = readdirSync(pack).find((name) => name.endsWith(".idx")) ?? "";
	expect(heldBy(blobsOf(tree), join(tree, "src/main.ts"))).toBe("held");

	broken(pack, index);

	expect(heldBy(blobsOf(tree), join(tree, "src/main.ts"))).toBe("not held");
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

it("says a repository with more pack indexes than it reads couldn't be read, and not that it is gone", async () => {
	const at = await benchHere();
	const tree = await cutTree(at, "snapshot-a");
	await git(at.repo, "repack", "-a", "-d", "-q");

	expect(heldBlobsOf(join(tree, ".git"), 0)).toEqual({
		unread: "it holds more pack indexes than a take reads, 0",
	});
});

// Root reads what nobody may, so the case can't be laid for it.
it.skipIf(process.getuid?.() === 0)(
	"says a repository whose objects are closed to it couldn't be read",
	async () => {
		const at = await benchHere();
		const tree = await cutTree(at, "snapshot-a");
		chmodSync(objects(at), 0o000);

		const blobs = heldBlobsOf(join(tree, ".git"));
		chmodSync(objects(at), 0o755);

		expect(blobs).toMatchObject({ unread: expect.stringMatching(/EACCES/) });
	},
);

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

	expect(nameOf(at.trees)).toBeUndefined();
	expect(nameOf(join(at.trees, "none"))).toBeUndefined();
});
