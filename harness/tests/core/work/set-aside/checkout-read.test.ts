/**
 * The read of a tree set aside whole that runs no git: what it holds,
 * which of its files were written after its checkout, and which of
 * those the repository it was cut from doesn't hold.
 */

import {
	mkdirSync,
	renameSync,
	rmSync,
	statSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";
import {
	notCheckouts,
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

/** The two minutes past its checkout a file still counts as its writing. */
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

/** The files of `later` in `tree` the repository it names doesn't hold. */
async function unheld(
	tree: string,
	later: readonly string[],
): Promise<string[]> {
	const blobs = heldBlobsOf(join(tree, ".git-was"));
	try {
		return await notCheckouts(tree, later, blobs);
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
	expect(read.later).toEqual([]);
	expect(read.whole).toBeUndefined();
	expect(read.newestMs).toBeGreaterThanOrEqual(cutAt);
});

it("names each file written past its checkout's minutes, by its path in the tree", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	writtenLater(join(tree, "src/deep/more.ts"), "and deeper\n");
	writtenLater(join(tree, "src/main.ts"), "changed since\n");
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	expect([...read.later].sort()).toEqual([
		"notes.md",
		"src/deep/more.ts",
		"src/main.ts",
	]);
	expect(read.newestMs).toBeGreaterThan(Date.now() + HOUR_MS / 2);
});

it("counts a file as its checkout's while it was written within the minutes", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "slow.md"), "a slow checkout's last file\n", 60_000);
	const stands = aside(at, tree);

	expect((await readSetAside(stands, SLACK_MS)).later).toEqual([]);
});

it("reads a file dated before its checkout as written when its entry last changed", async () => {
	const { at, tree } = await cut();
	// As a copy that keeps dates leaves one: years old by its date, though
	// it came to the tree an hour after the checkout.
	const old = new Date(Date.now() - 400 * 24 * HOUR_MS);
	writeFileSync(join(tree, "copied.md"), "brought in with its date kept\n");
	utimesSync(join(tree, "copied.md"), old, old);
	const stands = aside(at, tree);
	// The checkout's start, an hour before anything in the tree changed.
	const before = new Date(Date.now() - HOUR_MS);
	utimesSync(join(stands, ".git-was"), before, before);

	const read = await readSetAside(stands, SLACK_MS);

	expect(read.later).toContain("copied.md");
	expect(await unheld(stands, read.later)).toEqual(["copied.md"]);
});

it("holds a file written late for a checkout's where the repository holds its blob", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/main.ts"), "committed later\n");
	await git(tree, "add", "-A");
	await git(tree, "commit", "-q", "-m", "work that was kept");
	writtenLater(join(tree, "notes.md"), "never committed\n");
	symlinkSync("src/main.ts", join(tree, "a-link"));
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	expect([...read.later].sort()).toEqual(["notes.md", "src/main.ts"]);
	expect(await unheld(stands, read.later)).toEqual(["notes.md"]);
});

it("holds no late file for a checkout's where the repository is gone", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/main.ts"), "a checkout\n");
	const stands = aside(at, tree);
	rmSync(join(at.repo, ".git"), { recursive: true });

	const read = await readSetAside(stands, SLACK_MS);

	expect(await unheld(stands, read.later)).toEqual(["src/main.ts"]);
});

it("holds what is neither a file nor a link for no checkout's", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	expect(await unheld(stands, ["src", "gone.md"])).toEqual(["src", "gone.md"]);
});

it("follows no link out of the tree", async () => {
	const { at, tree } = await cut();
	const outside = join(at.root, "outside");
	mkdirSync(outside);
	writtenLater(join(outside, "theirs.md"), "not the tree's\n");
	symlinkSync(outside, join(tree, "linked"));
	const stands = aside(at, tree);

	const read = await readSetAside(stands, SLACK_MS);

	// The link is an entry of the tree's; nothing past it is.
	expect(read.files).toBe(4);
	expect(read.later).toEqual([]);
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

it("reads a tree whose `.git` was a link's own name as no checkout", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	renameSync(join(stands, ".git-was"), join(stands, "kept"));
	symlinkSync("kept", join(stands, ".git-was"));

	expect((await readSetAside(stands, SLACK_MS)).whole).toMatch(
		/holds no `\.git-was`/,
	);
});
