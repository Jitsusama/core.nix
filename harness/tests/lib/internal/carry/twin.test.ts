/**
 * Finding a repository here with a carried tree's origin, through real
 * git: beside where the tree goes, in World's trees/<name>/src layout,
 * and never one that lacks what it left out.
 */

import { execFile } from "node:child_process";
import { mkdirSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import {
	cloneMadeAt,
	cloningAt,
	guardedCheckoutOf,
	twinOf,
} from "../../../../lib/internal/carry/twin.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const run = promisify(execFile);

const made: string[] = [];
afterEach(() => removeAll(made));

/** The folder at `path`, made if it isn't there, as last changed `days` ago. */
function changedAgo(path: string, days: number): string {
	mkdirSync(path, { recursive: true });
	const at = new Date(Date.now() - days * 24 * 60 * 60 * 1000);
	utimesSync(path, at, at);
	return path;
}

/** A hundred folders in `trees`, more than are looked at, named `tree-<of>-<n>`. */
function crowd(trees: string, of: string, days: number): void {
	for (let n = 100; n < 200; n++) {
		changedAgo(join(trees, `tree-${of}-${n}`), days);
	}
}

describe("the name an arrival clones a tree under", () => {
	it("says when the clone was begun, and nothing of any other name", () => {
		expect(cloneMadeAt("src.cloning-4242-1765000000000")).toBe(1765000000000);
		expect(
			cloneMadeAt(cloningAt("src", 1765000000001)),
			"as an arrival names one",
		).toBe(1765000000001);
		expect(cloneMadeAt("src.cloning-4242"), "half an ending").toBeUndefined();
		expect(
			cloneMadeAt("src.cloning-mine"),
			"a name of its own",
		).toBeUndefined();
		expect(
			cloneMadeAt(".cloning-4242-1765000000000"),
			"no tree's name before it",
		).toBeUndefined();
		expect(
			cloneMadeAt("src.cloning-4242-1765000000000-kept"),
			"more after it",
		).toBeUndefined();
	});
});

describe("a carried tree's twin", () => {
	it("is a sibling tree's repository in World's trees/<name>/src layout", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		const sibling = await cloneAt(origin, join(home, "trees", "root", "src"));

		expect(
			await twinOf(exec, join(home, "trees", "carried", "src"), origin),
		).toBe(join(sibling, ".git"));
	});

	it("is a repository whose name holds .cloning- without being an arrival's clone", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		const own = await cloneAt(origin, join(home, "src", "notes.cloning-old"));
		await cloneAt(origin, join(home, "src", "app.cloning-1-2"));

		expect(await twinOf(exec, join(home, "src", "app"), origin)).toBe(
			join(own, ".git"),
		);
	});

	it("is the tree made a moment before, past more folders than are looked at by name", async () => {
		const origin = await bareOrigin(made);
		const trees = join(folder(made, "home"), "trees");
		// Another repository's, each before the sibling by name and older.
		crowd(trees, "app", 2);
		const sibling = await cloneAt(origin, join(trees, "tree-notes-first"));

		expect(await twinOf(exec, join(trees, "tree-notes-second"), origin)).toBe(
			join(sibling, ".git"),
		);
	});

	it("is the sibling changed last where several are its twin", async () => {
		const origin = await bareOrigin(made);
		const trees = join(folder(made, "home"), "trees");
		changedAgo(await cloneAt(origin, join(trees, "tree-notes-a")), 2);
		const last = await cloneAt(origin, join(trees, "tree-notes-b"));
		changedAgo(await cloneAt(origin, join(trees, "tree-notes-c")), 1);

		expect(await twinOf(exec, join(trees, "tree-notes-d"), origin)).toBe(
			join(last, ".git"),
		);
	});

	it("is still an old sibling among the first by name, past more folders changed since", async () => {
		const origin = await bareOrigin(made);
		const trees = join(folder(made, "home"), "trees");
		const old = await cloneAt(origin, join(trees, "snapshot-notes"));
		changedAgo(old, 2);
		// As a room's worktrees stand after its snapshots by name.
		crowd(trees, "app", 1);

		expect(await twinOf(exec, join(trees, "tree-notes"), origin)).toBe(
			join(old, ".git"),
		);
	});

	it("is none where every repository beside it has another origin", async () => {
		const origin = await bareOrigin(made);
		const other = await bareOrigin(made);
		const home = folder(made, "home");
		await cloneAt(other, join(home, "src", "other"));

		expect(await twinOf(exec, join(home, "src", "app"), origin)).toBe(
			undefined,
		);
	});

	it("is never a shallow repository, which lacks the history it cut", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		mkdirSync(join(home, "src"));
		await run("git", [
			"clone",
			"-q",
			"--depth",
			"1",
			`file://${origin}`,
			join(home, "src", "shallow"),
		]);

		expect(
			await twinOf(exec, join(home, "src", "app"), `file://${origin}`),
		).toBe(undefined);
	});

	it("is never a repository borrowing its objects from another", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		mkdirSync(join(home, "src"));
		await run("git", [
			"clone",
			"-q",
			"--shared",
			origin,
			join(home, "src", "borrowing"),
		]);

		expect(await twinOf(exec, join(home, "src", "app"), origin)).toBe(
			undefined,
		);
	});
});

describe("a checkout the fence guards for a carried tree", () => {
	/** Where the work tool cuts trees, under `home`, and a tree there. */
	const cutIn = (home: string) =>
		join(home, ".local", "state", "pi", "work", "trees", "app-topic");

	it.each([
		["git@example.com:owner/app.git", ["example.com", "owner", "app"]],
		["https://example.com/owner/app", ["example.com", "owner", "app"]],
		["ssh://git@example.com/owner/app.git", ["owner", "app"]],
		["/srv/git/app.git", ["app"]],
	])("is the checkout under ~/src that %s names", async (url, at) => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		const checkout = await cloneAt(origin, join(home, "src", ...at));
		await git(checkout, "remote", "set-url", "origin", url);

		expect(await guardedCheckoutOf(exec, cutIn(home), url, home)).toBe(
			join(checkout, ".git"),
		);
	});

	it("is never a repository the fence doesn't guard, though it is a twin", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "home");
		const tree = cutIn(home);
		const sibling = await cloneAt(origin, join(tree, "..", "app-other"));

		expect(await twinOf(exec, tree, origin)).toBe(join(sibling, ".git"));
		expect(await guardedCheckoutOf(exec, tree, origin, home)).toBe(undefined);
	});

	it("is none where ~/src holds no checkout of its origin", async () => {
		const origin = await bareOrigin(made);
		const other = await bareOrigin(made);
		const home = folder(made, "home");
		await cloneAt(other, join(home, "src", "origin"));

		expect(await guardedCheckoutOf(exec, cutIn(home), origin, home)).toBe(
			undefined,
		);
	});
});
