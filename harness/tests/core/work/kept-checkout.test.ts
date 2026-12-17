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

const WORLD = "https://github.com/Harbour/world.git";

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
		expect(remoteSpelledBy("github:Harbour/world")).toBe(WORLD);
	});

	it("spells another host's where the key opens with its name", () => {
		expect(remoteSpelledBy("git.example.org:quay/tools/world")).toBe(
			"https://git.example.org/quay/tools/world.git",
		);
	});

	it.each([
		"meteorite:quay/world",
		"local:world",
		"github:Harbour",
		"github:Harbour/world/more",
		"github:-Harbour/world",
		"github:Harbour/..",
		"github:Harbour/wor ld",
		"world",
	])("spells none for %s", (key) => {
		expect(remoteSpelledBy(key)).toBeUndefined();
	});
});

describe("the checkout a machine keeps of a repository", () => {
	it.each([
		WORLD,
		"https://github.com/Harbour/world",
		"https://github.com/Harbour/world/",
		"git@github.com:Harbour/world.git",
		"ssh://git@github.com/Harbour/world.git",
		"https://token@github.com/harbour/World.git",
	])("is the one whose origin is %s, whatever its folder's name", (url) => {
		const path = checkout("elsewhere", url);

		expect(keptCheckoutOf(WORLD, homes)).toBe(path);
	});

	it("is never a folder of the right name whose origin is another repository", () => {
		checkout("world", "https://github.com/Quay/world.git");
		checkout("github.com/Harbour/world", "https://github.com/Harbour/w.git");

		expect(keptCheckoutOf(WORLD, homes)).toBeUndefined();
	});

	it("is never one with no origin to prove it by", () => {
		checkout("world", undefined);

		expect(keptCheckoutOf(WORLD, homes)).toBeUndefined();
	});

	it("is never another host's repository of the same owner and name", () => {
		checkout("world", "https://git.example.org/Harbour/world.git");

		expect(keptCheckoutOf(WORLD, homes)).toBeUndefined();
	});

	it("is found as deep as the home says, and no deeper", () => {
		const deep = checkout("github.com/Harbour/world", WORLD);

		expect(keptCheckoutOf(WORLD, homes), "three folders down").toBe(deep);
		expect(
			keptCheckoutOf(WORLD, [{ top, depth: 2 }]),
			"past a depth of two",
		).toBeUndefined();
	});

	it("is not looked for in a hidden folder, through a link or inside a repository", () => {
		checkout(".cache/world", WORLD);
		checkout("outer/vendor/world", WORLD);
		mkdirSync(join(top, "outer", ".git"), { recursive: true });
		const outside = join(top, "..", "outside");
		mkdirSync(join(outside, "world", ".git"), { recursive: true });
		writeFileSync(
			join(outside, "world", ".git", "config"),
			`[remote "origin"]\n\turl = ${WORLD}\n`,
		);
		symlinkSync(outside, join(top, "linked"));

		expect(keptCheckoutOf(WORLD, homes)).toBeUndefined();
	});

	it("is a bare repository too, which git reads refs and history from", () => {
		const bare = join(top, "world.git");
		mkdirSync(join(bare, "objects"), { recursive: true });
		writeFileSync(join(bare, "HEAD"), "ref: refs/heads/main\n");
		writeFileSync(
			join(bare, "config"),
			`[remote "origin"]\n\turl = ${WORLD}\n`,
		);

		expect(keptCheckoutOf(WORLD, homes)).toBe(bare);
	});

	it("is the first home's where two homes each keep one", () => {
		const other = join(top, "..", "more");
		mkdirSync(join(other, "w", ".git"), { recursive: true });
		writeFileSync(
			join(other, "w", ".git", "config"),
			`[remote "origin"]\n\turl = ${WORLD}\n`,
		);
		checkout("world", WORLD);

		const found = keptCheckoutOf(WORLD, [{ top: other, depth: 1 }, ...homes]);

		expect(found).toBe(join(other, "w"));
	});

	it("is none where a home is missing", () => {
		const gone = [{ top: join(top, "gone"), depth: 4 }];

		expect(keptCheckoutOf(WORLD, gone)).toBeUndefined();
	});
});

describe("a repo named by its key alone", () => {
	it("is cut from the checkout the machine keeps of it", () => {
		const path = checkout("w", WORLD);

		const repo = withKeptCheckout({ key: "github:Harbour/world" }, () => homes);

		expect(repo).toEqual({ key: "github:Harbour/world", localPath: path });
	});

	it("keeps the checkout the ask named, asking of no home", () => {
		const named = { key: "github:Harbour/world", localPath: "/src/world" };

		expect(withKeptCheckout(named, unasked)).toBe(named);
	});

	it("is left as asked where the key spells no remote, asking of no home", () => {
		const named = { key: "meteorite:quay/world" };

		expect(withKeptCheckout(named, unasked)).toBe(named);
	});

	it("is left as asked where the machine keeps no checkout of it", () => {
		checkout("world", "https://github.com/Quay/world.git");
		const named = { key: "github:Harbour/world" };

		expect(withKeptCheckout(named, () => homes)).toBe(named);
	});

	it("is cut from the checkout of the remote the ask named", () => {
		const path = checkout("w", "git@git.example.org:quay/world.git");
		const named = {
			key: "meteorite:quay/world",
			remoteUrl: "https://git.example.org/quay/world.git",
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
			worktree("github:Harbour/world", { baseBranch: "origin/main" }),
			homes,
		);

		expect(said).toBe(
			"This machine keeps no checkout of github:Harbour/world in the folders its settings name as homes of repositories, and the work tool cuts a tree from a checkout only: it clones none unasked, since a clone can take many minutes. " +
				`Clone it once, with \`git clone ${WORLD} ${join(top, "world")}\`, then ask \`work tree\` with repo \`github:Harbour/world\`, branch \`fix/thing\`, from \`origin/main\`, purpose \`fix-the-thing\` and checkout \`${join(top, "world")}\`.`,
		);
	});

	it("clones beside a folder of the repository's name that is another's, under its owner's too", () => {
		checkout("world", "https://github.com/Quay/world.git");

		const said = unplacedRefusal(worktree("github:Harbour/world"), homes);

		expect(said).toContain(
			`\`git clone ${WORLD} ${join(top, "Harbour-world")}\`, then ask`,
		);
		expect(said).toMatch(/ and checkout `[^`]*\/Harbour-world`\.$/);
	});

	it("leaves the clone's folder to the session where the settings name no home", () => {
		const said = unplacedRefusal(worktree("github:Harbour/world"), []);

		expect(said).toMatch(
			/Clone it once, with `git clone https:\/\/github\.com\/Harbour\/world\.git FOLDER`, FOLDER being one this session can write, then ask `work tree` with repo `github:Harbour\/world`, branch `fix\/thing`, purpose `fix-the-thing` and checkout `FOLDER`\.$/,
		);
	});

	it("shows the remote the ask named without its credential", () => {
		const said = unplacedRefusal(
			{
				...worktree("meteorite:quay/world"),
				repo: {
					key: "meteorite:quay/world",
					remoteUrl: "https://secret@git.example.org/quay/world.git",
				},
			},
			homes,
		);

		expect(said).toContain(
			`\`git clone https://git.example.org/quay/world.git ${join(top, "world")}\``,
		);
		expect(said).not.toContain("secret");
	});

	it("asks for a checkout by name, for a key that spells no remote", () => {
		const said = unplacedRefusal(worktree("meteorite:quay/world"), homes);

		expect(said).toBe(
			"This machine can't tell where meteorite:quay/world is kept: its key spells no remote, as github:owner/repo does, and the ask named no checkout. " +
				"Ask `work tree` with repo `meteorite:quay/world`, branch `fix/thing`, purpose `fix-the-thing` and checkout `FOLDER`, FOLDER being a checkout of it on this machine.",
		);
	});

	it("writes a snapshot's call with its commit", () => {
		const said = unplacedRefusal(
			{
				intent: "snapshot",
				repo: { key: "meteorite:quay/world" },
				purpose: "read-it",
				commit: "abc123",
			},
			homes,
		);

		expect(said).toMatch(
			/Ask `work snapshot` with repo `meteorite:quay\/world`, commit `abc123`, purpose `read-it` and checkout `FOLDER`, FOLDER being a checkout of it on this machine\.$/,
		);
	});
});
