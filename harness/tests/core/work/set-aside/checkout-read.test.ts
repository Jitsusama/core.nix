/**
 * The read of a tree set aside whole that runs no git: what it holds,
 * which of its files were written inside its checkout's minutes, and
 * which of those the repository it was cut from holds.
 */

import {
	mkdirSync,
	renameSync,
	rmSync,
	statSync,
	symlinkSync,
	truncateSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import {
	checkoutsOf,
	readSetAside,
} from "../../../../lib/core/work/set-aside/checkout-read.ts";
import { heldBlobsOf } from "../../../../lib/core/work/set-aside/held-blobs.ts";
import { disposeRepo, git } from "../../../support/git-fixture.ts";
import {
	aside,
	type Bench,
	bench,
	cutTree,
	HOUR_MS,
	writtenLater,
} from "./support/cut-aside.ts";

/** The two minutes from its checkout's start a file may be its writing. */
const SLACK_MS = 2 * 60 * 1000;

const made: Bench[] = [];
afterEach(() => {
	for (const at of made.splice(0)) {
		disposeRepo(at.repo);
		rmSync(at.root, { recursive: true, force: true });
	}
});

/** A bench and a tree cut from it, not yet set aside. */
async function cut(): Promise<{ at: Bench; tree: string }> {
	const at = await bench();
	made.push(at);
	return { at, tree: await cutTree(at, "snapshot-a") };
}

/** The tree at `stands` read, and its files told apart by its repository. */
async function sorted(
	stands: string,
	mostBytes?: number,
): Promise<{ mine: string[]; out: string[]; proven: boolean }> {
	const read = await readSetAside(stands, SLACK_MS);
	const blobs = heldBlobsOf(join(stands, ".git-was"));
	if (blobs !== undefined && "unread" in blobs) throw new Error(blobs.unread);
	try {
		return {
			...(await checkoutsOf(stands, read, blobs, undefined, mostBytes)),
			proven: blobs !== undefined,
		};
	} finally {
		blobs?.close();
	}
}

it("reads a tree that holds its checkout's files alone", async () => {
	const { at, tree } = await cut();
	const cutAt = statSync(join(tree, ".git")).mtimeMs;
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	// README.md, src/main.ts and the `.git` kept as `.git-was`.
	expect(read.files).toBe(3);
	expect(read.bytes).toBeGreaterThan(0);
	expect(read.checkoutMs).toBe(cutAt);
	expect(read.within).toEqual(["README.md", "src/main.ts"]);
	expect(read.outside).toEqual([]);
	expect(read.whole).toBeUndefined();
	expect(read.newestMs).toBeGreaterThanOrEqual(cutAt);
	expect(await sorted(stands)).toEqual({
		mine: ["README.md", "src/main.ts"],
		out: [],
		proven: true,
	});
});

it("names each file written past its checkout's minutes, by its path in the tree", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	writtenLater(join(tree, "src/deep/more.ts"), "and deeper\n");
	writtenLater(join(tree, "src/main.ts"), "changed since\n");
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.outside).toEqual(["notes.md", "src/deep/more.ts", "src/main.ts"]);
	expect(read.within).toEqual(["README.md"]);
	expect(read.newestMs).toBeGreaterThan(Date.now() + HOUR_MS / 2);
});

it("holds a file written inside the minutes for no checkout's where the repository doesn't hold it", async () => {
	const { at, tree } = await cut();
	// An agent's first file, thirty seconds after the cut, and its first
	// edit: neither is anything a checkout wrote.
	writtenLater(join(tree, "notes.md"), "written at once\n", 30_000);
	writtenLater(join(tree, "src/main.ts"), "edited at once\n", 30_000);
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.within).toEqual(["README.md", "notes.md", "src/main.ts"]);
	expect(await sorted(stands)).toEqual({
		mine: ["README.md"],
		out: ["notes.md", "src/main.ts"],
		proven: true,
	});
});

it("holds a file dated before its checkout began for no checkout's", async () => {
	const { at, tree } = await cut();
	writeFileSync(join(tree, "notes.md"), "days of work\n");
	const stands = aside(at, tree);
	// As `git worktree repair` leaves it: the `.git` written again, long
	// after everything in the tree.
	const repaired = new Date(Date.now() + HOUR_MS);
	utimesSync(join(stands, ".git-was"), repaired, repaired);

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.outside).toEqual(["README.md", "notes.md", "src/main.ts"]);
	expect(read.within).toEqual([]);
});

it("reads a file as written when its entry last changed, whatever date it was given", async () => {
	const { at, tree } = await cut();
	writeFileSync(join(tree, "copied.md"), "brought in with a date set\n");
	const stands = aside(at, tree);
	// The checkout's start, an hour before anything in the tree changed.
	const before = new Date(Date.now() - HOUR_MS);
	utimesSync(join(stands, ".git-was"), before, before);
	// Dated inside the checkout's minutes, as whatever wrote it may date
	// it; its entry says it came an hour after.
	const inside = new Date(before.getTime() + 60_000);
	utimesSync(join(stands, "copied.md"), inside, inside);

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.outside).toContain("copied.md");
});

it("holds a file written late for no checkout's, though the repository holds its blob", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/main.ts"), "committed later\n");
	await git(tree, "add", "-A");
	// On a detached head, which only git's entry for this tree names.
	await git(tree, "commit", "-q", "-m", "work nothing else names");
	const stands = aside(at, tree);

	expect(await sorted(stands)).toEqual({
		mine: ["README.md"],
		out: ["src/main.ts"],
		proven: true,
	});
});

it("goes by the dates alone where the repository is gone, and says it proved nothing", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written late\n");
	const stands = aside(at, tree);
	rmSync(join(at.repo, ".git"), { recursive: true });

	expect(await sorted(stands)).toEqual({
		mine: ["README.md", "src/main.ts"],
		out: ["notes.md"],
		proven: false,
	});
});

it("holds a link the repository doesn't hold for no checkout's, and follows none out of the tree", async () => {
	const { at, tree } = await cut();
	const outside = join(at.root, "outside");
	mkdirSync(outside);
	writtenLater(join(outside, "theirs.md"), "not the tree's\n");
	symlinkSync(outside, join(tree, "linked"));
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	// The link is an entry of the tree's; nothing past it is.
	expect(read.files).toBe(4);
	expect(read.within).toEqual(["README.md", "linked", "src/main.ts"]);
	expect((await sorted(stands)).out).toEqual(["linked"]);
});

it("holds a file past the bound it hashes to for no checkout's, unread", async () => {
	const { at, tree } = await cut();
	// As a sandboxed command can lay one: a claim of 64 GiB, holding nothing.
	writeFileSync(join(tree, "sparse.bin"), "");
	truncateSync(join(tree, "sparse.bin"), 64 * 1024 ** 3);
	const stands = aside(at, tree);

	const started = Date.now();
	const told = await sorted(stands);

	expect(told.out).toEqual(["sparse.bin"]);
	expect(Date.now() - started).toBeLessThan(5_000);
	// And by the bound it is given: a file of the checkout's own, past it.
	expect((await sorted(stands, 4)).out).toEqual([
		"README.md",
		"sparse.bin",
		"src/main.ts",
	]);
});

it("holds a file for no checkout's where a link stands on the way to it", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	const read = await readSetAside(stands, SLACK_MS);
	// Swapped after the read, as something still writing there could.
	const elsewhere = join(at.root, "elsewhere");
	renameSync(join(stands, "src"), elsewhere);
	symlinkSync(elsewhere, join(stands, "src"));

	const blobs = heldBlobsOf(join(stands, ".git-was"));
	if (blobs !== undefined && "unread" in blobs) throw new Error(blobs.unread);
	const told = await checkoutsOf(stands, read, blobs);
	blobs?.close();

	expect(told).toEqual({ mine: ["README.md"], out: ["src/main.ts"] });
});

it.each([
	{
		named: "that kept no `.git-was`",
		change: (stands: string) => rmSync(join(stands, ".git-was")),
		says: /holds no `\.git-was`/,
	},
	{
		named: "whose `.git-was` is a folder",
		change: (stands: string) => {
			rmSync(join(stands, ".git-was"));
			mkdirSync(join(stands, ".git-was"));
		},
		says: /a repository of its own/,
	},
	{
		named: "that still holds a `.git`",
		change: (stands: string) =>
			writeFileSync(join(stands, ".git"), "gitdir: /somewhere\n"),
		says: /still holds a `\.git`/,
	},
	{
		named: "that kept more than one `.git-was`",
		change: (stands: string) =>
			writeFileSync(join(stands, ".git-was-0a1b2c3d"), "gitdir: /other\n"),
		says: /more than one/,
	},
	{
		named: "that kept a second `.git-was` that is a folder",
		change: (stands: string) => mkdirSync(join(stands, ".git-was-0a1b2c3d")),
		says: /more than one/,
	},
	{
		named: "that holds a repository of its own deeper in",
		change: (stands: string) =>
			mkdirSync(join(stands, "src", "inner", ".git"), {
				recursive: true,
			}),
		says: /src\/inner\/\.git/,
	},
])(
	"says why a tree $named can't be read as a checkout",
	async ({ change, says }) => {
		const { at, tree } = await cut();
		const stands = aside(at, tree);
		change(stands);

		const read = await readSetAside(stands, SLACK_MS);

		expect(read.whole).toMatch(says);
		// Still counted, whatever it is.
		expect(read.files).toBeGreaterThan(0);
	},
);

it("says a repository deeper in on one line, whatever its folder is named", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	mkdirSync(join(stands, "x\npi-sweep: forged", ".git"), { recursive: true });

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.whole).toMatch(/a repository of its own at x/);
	expect(read.whole).not.toMatch(/\n/);
});

it("reads a tree whose `.git` was a link's own name as no checkout", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	renameSync(join(stands, ".git-was"), join(stands, "kept"));
	symlinkSync("kept", join(stands, ".git-was"));

	expect((await readSetAside(stands, SLACK_MS)).whole).toMatch(
		/holds no `\.git-was`/,
	);
});

it("reads the same of a tree nothing touched, and otherwise of one a file was written in", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const first = await readSetAside(stands, SLACK_MS);
	const again = await readSetAside(stands, SLACK_MS);
	writeFileSync(join(stands, "README.md"), "rewritten under the read\n");
	const after = await readSetAside(stands, SLACK_MS);

	expect(again.seen).toEqual(first.seen);
	expect(after.seen.get("README.md")).not.toBe(first.seen.get("README.md"));
});
