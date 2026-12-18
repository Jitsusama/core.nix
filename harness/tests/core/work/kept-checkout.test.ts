/**
 * Finding the checkout a machine keeps of the repository a key names,
 * in the folders its settings name as homes of repositories, and what
 * is said where none is kept.
 *
 * On 17 December five sessions on one cloud machine each asked for a
 * tree by a key alone, `github:owner/repo`, and each was told nothing
 * was known of where it lived, with a checkout of it one folder down
 * and its remote spelled by the key.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keptCheckoutOf,
	type RepositoryHome,
	remoteSpelledBy,
	unplacedRefusal,
	withKeptCheckout,
} from "../../../lib/core/work/kept-checkout.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";

const TIDE = "https://github.com/Harbour/tide.git";

let top = "";
let homes: RepositoryHome[] = [];

beforeEach(() => {
	top = join(realpathSync(mkdtempSync(join(tmpdir(), "kept-"))), "src");
	mkdirSync(top);
	homes = [{ top, depth: 4 }];
});
afterEach(() => rmSync(join(top, ".."), { recursive: true, force: true }));

/** A working checkout at `folder` below the home, its origin at `url`. */
function checkout(folder: string, url: string | undefined): string {
	const path = join(top, folder);
	mkdirSync(join(path, ".git"), { recursive: true });
	const origin = url === undefined ? "" : `[remote "origin"]\n\turl = ${url}\n`;
	writeFileSync(
		join(path, ".git", "config"),
		`[core]\n\tbare = false\n${origin}[branch "main"]\n\tremote = origin\n`,
	);
	return path;
}

/** Homes that fail the test where anything asks for them. */
function unasked(): readonly RepositoryHome[] {
	throw new Error("the homes were asked for");
}

describe("the remote a repo key spells", () => {
	it("spells GitHub's from its owner and name", () => {
		expect(remoteSpelledBy("github:Harbour/tide")).toBe(TIDE);
	});

	it("spells another host's where the key opens with its name", () => {
		expect(remoteSpelledBy("git.example.org:quay/tools/tide")).toBe(
			"https://git.example.org/quay/tools/tide.git",
		);
	});

	it.each([
		"ferry:quay/tide",
		"local:tide",
		"github:Harbour",
		"github:Harbour/tide/more",
		"github:-Harbour/tide",
		"github:Harbour/..",
		"github:Harbour/wor ld",
		"tide",
	])("spells none for %s", (key) => {
		expect(remoteSpelledBy(key)).toBeUndefined();
	});
});

describe("the checkout a machine keeps of a repository", () => {
	it.each([
		TIDE,
		"https://github.com/Harbour/tide",
		"https://github.com/Harbour/tide/",
		"git@github.com:Harbour/tide.git",
		"ssh://git@github.com/Harbour/tide.git",
		"https://token@github.com/harbour/Tide.git",
	])("is the one whose origin is %s, whatever its folder's name", (url) => {
		const path = checkout("elsewhere", url);

		expect(keptCheckoutOf(TIDE, homes)).toBe(path);
	});

	it("is never a folder of the right name whose origin is another repository", () => {
		checkout("tide", "https://github.com/Quay/tide.git");
		checkout("github.com/Harbour/tide", "https://github.com/Harbour/w.git");

		expect(keptCheckoutOf(TIDE, homes)).toBeUndefined();
	});

	it("is never one with no origin to prove it by", () => {
		checkout("tide", undefined);

		expect(keptCheckoutOf(TIDE, homes)).toBeUndefined();
	});

	it("is never another host's repository of the same owner and name", () => {
		checkout("tide", "https://git.example.org/Harbour/tide.git");

		expect(keptCheckoutOf(TIDE, homes)).toBeUndefined();
	});

	it("is found as deep as the home says, and no deeper", () => {
		const deep = checkout("github.com/Harbour/tide", TIDE);

		expect(keptCheckoutOf(TIDE, homes), "three folders down").toBe(deep);
		expect(
			keptCheckoutOf(TIDE, [{ top, depth: 2 }]),
			"past a depth of two",
		).toBeUndefined();
	});

	it("is not looked for in a hidden folder, through a link or inside a repository", () => {
		checkout(".cache/tide", TIDE);
		checkout("outer/vendor/tide", TIDE);
		mkdirSync(join(top, "outer", ".git"), { recursive: true });
		const outside = join(top, "..", "outside");
		mkdirSync(join(outside, "tide", ".git"), { recursive: true });
		writeFileSync(
			join(outside, "tide", ".git", "config"),
			`[remote "origin"]\n\turl = ${TIDE}\n`,
		);
		symlinkSync(outside, join(top, "linked"));

		expect(keptCheckoutOf(TIDE, homes)).toBeUndefined();
	});

	it("is a bare repository too, which git reads refs and history from", () => {
		const bare = join(top, "tide.git");
		mkdirSync(join(bare, "objects"), { recursive: true });
		writeFileSync(join(bare, "HEAD"), "ref: refs/heads/main\n");
		writeFileSync(join(bare, "config"), `[remote "origin"]\n\turl = ${TIDE}\n`);

		expect(keptCheckoutOf(TIDE, homes)).toBe(bare);
	});

	it("is the first home's where two homes each keep one", () => {
		const other = join(top, "..", "more");
		mkdirSync(join(other, "w", ".git"), { recursive: true });
		writeFileSync(
			join(other, "w", ".git", "config"),
			`[remote "origin"]\n\turl = ${TIDE}\n`,
		);
		checkout("tide", TIDE);

		const found = keptCheckoutOf(TIDE, [{ top: other, depth: 1 }, ...homes]);

		expect(found).toBe(join(other, "w"));
	});

	it("is none where a home is missing", () => {
		const gone = [{ top: join(top, "gone"), depth: 4 }];

		expect(keptCheckoutOf(TIDE, gone)).toBeUndefined();
	});
});

describe("a repo named by its key alone", () => {
	it("is cut from the checkout the machine keeps of it", () => {
		const path = checkout("w", TIDE);

		const repo = withKeptCheckout({ key: "github:Harbour/tide" }, () => homes);

		expect(repo).toEqual({ key: "github:Harbour/tide", localPath: path });
	});

	it("keeps the checkout the ask named, asking of no home", () => {
		const named = { key: "github:Harbour/tide", localPath: "/src/tide" };

		expect(withKeptCheckout(named, unasked)).toBe(named);
	});

	it("is left as asked where the key spells no remote, asking of no home", () => {
		const named = { key: "ferry:quay/tide" };

		expect(withKeptCheckout(named, unasked)).toBe(named);
	});

	it("is left as asked where the machine keeps no checkout of it", () => {
		checkout("tide", "https://github.com/Quay/tide.git");
		const named = { key: "github:Harbour/tide" };

		expect(withKeptCheckout(named, () => homes)).toBe(named);
	});

	it("is cut from the checkout of the remote the ask named", () => {
		const path = checkout("w", "git@git.example.org:quay/tide.git");
		const named = {
			key: "ferry:quay/tide",
			remoteUrl: "https://git.example.org/quay/tide.git",
		};

		expect(withKeptCheckout(named, () => homes)).toEqual({
			...named,
			localPath: path,
		});
	});
});

describe("what is said where no tree can be cut", () => {
	const worktree = (key: string, more = {}): TreeRequest => ({
		intent: "worktree",
		repo: { key },
		purpose: "fix-the-thing",
		branch: "fix/thing",
		...more,
	});

	it("names the clone and the one call that works, for a key that spells a remote", () => {
		const said = unplacedRefusal(
			worktree("github:Harbour/tide", { baseBranch: "origin/main" }),
			homes,
		);

		expect(said).toBe(
			"This machine keeps no checkout of github:Harbour/tide in the folders its settings name as homes of repositories, and the work tool cuts a tree from a checkout only: it clones none unasked, since a clone can take many minutes. " +
				`Clone it once, with \`git clone ${TIDE} ${join(top, "tide")}\`, then ask \`work tree\` with repo \`github:Harbour/tide\`, branch \`fix/thing\`, from \`origin/main\`, purpose \`fix-the-thing\` and checkout \`${join(top, "tide")}\`.`,
		);
	});

	it("clones beside a folder of the repository's name that is another's, under its owner's too", () => {
		checkout("tide", "https://github.com/Quay/tide.git");

		const said = unplacedRefusal(worktree("github:Harbour/tide"), homes);

		expect(said).toContain(
			`\`git clone ${TIDE} ${join(top, "Harbour-tide")}\`, then ask`,
		);
		expect(said).toMatch(/ and checkout `[^`]*\/Harbour-tide`\.$/);
	});

	it("leaves the clone's folder to the session where the settings name no home", () => {
		const said = unplacedRefusal(worktree("github:Harbour/tide"), []);

		expect(said).toMatch(
			/Clone it once, with `git clone https:\/\/github\.com\/Harbour\/tide\.git FOLDER`, FOLDER being one this session can write, then ask `work tree` with repo `github:Harbour\/tide`, branch `fix\/thing`, purpose `fix-the-thing` and checkout `FOLDER`\.$/,
		);
	});

	it("shows the remote the ask named without its credential", () => {
		const said = unplacedRefusal(
			{
				...worktree("ferry:quay/tide"),
				repo: {
					key: "ferry:quay/tide",
					remoteUrl: "https://secret@git.example.org/quay/tide.git",
				},
			},
			homes,
		);

		expect(said).toContain(
			`\`git clone https://git.example.org/quay/tide.git ${join(top, "tide")}\``,
		);
		expect(said).not.toContain("secret");
	});

	// A session told only «a checkout of it on this machine» named a
	// large repository's bare store, and the tree cut from it was one
	// its commit was then refused in.
	it("asks for a checkout in a home of repositories, for a key that spells no remote", () => {
		const said = unplacedRefusal(worktree("ferry:quay/tide"), homes);

		expect(said).toBe(
			"This machine can't tell where ferry:quay/tide is kept: its key spells no remote, as github:owner/repo does, and the ask named no checkout. " +
				`Ask \`work tree\` with repo \`ferry:quay/tide\`, branch \`fix/thing\`, purpose \`fix-the-thing\` and checkout \`FOLDER\`, FOLDER being a checkout of it under ${top}, which this machine's settings name as a home of repositories. ` +
				"From a checkout kept anywhere else the work tool cuts a tree only where pi's git would run in it, and says which before anything is checked out.",
		);
	});

	it("names each home that stands, and none that doesn't", () => {
		const other = join(top, "..", "other");
		mkdirSync(other);
		const gone = join(top, "..", "gone");

		const said = unplacedRefusal(worktree("ferry:quay/tide"), [
			...homes,
			{ top: gone, depth: 1 },
			{ top: other, depth: 1 },
		]);

		expect(said).toContain(
			`FOLDER being a checkout of it under ${top} or ${other}, which this machine's settings name as homes of repositories. From a checkout`,
		);
	});

	it("asks for any checkout where no home of repositories stands", () => {
		const said = unplacedRefusal(worktree("ferry:quay/tide"), []);

		expect(said).toMatch(
			/and checkout `FOLDER`, FOLDER being a checkout of it on this machine, whose settings name no home of repositories that stands: the work tool cuts a tree from it only where pi's git would run in that tree, and says which before anything is checked out\.$/,
		);
	});

	it("writes a snapshot's call with its commit", () => {
		const said = unplacedRefusal(
			{
				intent: "snapshot",
				repo: { key: "ferry:quay/tide" },
				purpose: "read-it",
				commit: "abc123",
			},
			homes,
		);

		expect(said).toMatch(
			/Ask `work snapshot` with repo `ferry:quay\/tide`, commit `abc123`, purpose `read-it` and checkout `FOLDER`, FOLDER being a checkout of it under /,
		);
	});
});
