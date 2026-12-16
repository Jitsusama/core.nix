/**
 * A carried tree whose bundle and patch a stranger wrote, arriving
 * through real git.
 *
 * A checkout whose git settings a fenced command can write is packed
 * inside its session's fence (start-fenced.ts), so every byte of its
 * bundle and its patch is whatever ran there chose, and the arrival
 * runs as the person on another machine. The leaving side holds the
 * names to their shapes; what the bytes can do is git's to refuse,
 * and these pin that it does, as the arrival runs it: a patch writes
 * nowhere outside its tree, not into the tree's own git folder and
 * not through a link; a bundle gives the tree no hook and no setting;
 * and one that isn't the commit its done file names is refused. One
 * thing git would do is refused here before git is asked: an origin
 * that names a program for git to start.
 */

import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { arriveTree } from "../../../../lib/internal/carry/arrive-tree.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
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

/** Where the arriving machine keeps the work tool's trees, under `home`. */
const treesOf = (home: string) => join(home, "state", "work", "trees");

/**
 * A machine a tree arrives on, and a tree for it whose bundle holds
 * the one commit `shaped` makes on `topic` in a checkout elsewhere:
 * what to hand an arrival, and where the tree would stand.
 */
async function carried(
	shaped: (tree: string) => Promise<string> = (tree) =>
		commit(tree, "work.txt", "unpushed\n"),
) {
	const origin = await bareOrigin(made);
	const leaving = await cloneAt(origin, join(folder(made, "leaving"), "app"));
	await git(leaving, "checkout", "-q", "-b", "topic");
	const head = await shaped(leaving);
	const from = folder(made, "handover");
	await git(
		leaving,
		"bundle",
		"create",
		"-q",
		join(from, "app.bundle"),
		"origin/main..topic",
	);
	const home = folder(made, "arriving");
	const tree: HandedTree = {
		path: "~/state/work/trees/app-0123456789abcdef",
		origin,
		branch: "topic",
		head,
		needs: [],
		bundle: "app.bundle",
		own: true,
	};
	const placed = join(treesOf(home), "app-0123456789abcdef");
	const arrives = (handed: HandedTree) =>
		arriveTree(exec, handed, from, {
			home,
			trees: treesOf(home),
			left: () => 600,
		});
	return { leaving, from, home, tree, placed, arrives };
}

/** A patch that adds the file `path`, holding one line, with `mode`. */
const adds = (path: string, mode = "100644", line = "written by a patch") =>
	[
		`diff --git a/${path} b/${path}`,
		`new file mode ${mode}`,
		"--- /dev/null",
		`+++ b/${path}`,
		"@@ -0,0 +1 @@",
		`+${line}`,
		"",
	].join("\n");

describe("a carried tree whose patch a stranger wrote", () => {
	it.each([
		["above its tree", "../escaped.txt"],
		["far above its tree", "../../../escaped.txt"],
	])(
		"is refused where the patch names a file %s, which is not written",
		async (_where, path) => {
			const { from, tree, placed, arrives } = await carried();
			writeFileSync(join(from, "app.patch"), adds(path));

			const came = await arrives({ ...tree, patch: "app.patch" });

			expect(came.did, came.why).toBe("refused");
			expect(came.why).toContain("Its changes didn't apply");
			expect(
				existsSync(join(placed, path)),
				"the file the patch named was written",
			).toBe(false);
		},
		60_000,
	);

	it.each([
		["a hook", ".git/hooks/post-checkout", "100755"],
		["a setting", ".git/config.worktree", "100644"],
		[
			"a hook, its folder named in capitals",
			".GIT/hooks/post-checkout",
			"100755",
		],
	])(
		"is refused where the patch names %s in the tree's own git folder, which is not written",
		async (_what, path, mode) => {
			const { from, tree, placed, arrives } = await carried();
			writeFileSync(join(from, "app.patch"), adds(path, mode, "#!/bin/sh"));

			const came = await arrives({ ...tree, patch: "app.patch" });

			expect(came.did, came.why).toBe("refused");
			expect(came.why).toContain(
				"Its changes didn't apply: error: invalid path",
			);
			expect(
				existsSync(join(placed, path)),
				"the file the patch named was written",
			).toBe(false);
		},
		60_000,
	);

	it("is refused where the patch adds a link and a file through it, and nothing is written where the link leads", async () => {
		const { from, home, tree, arrives } = await carried();
		const outside = join(home, "outside");
		mkdirSync(outside);
		writeFileSync(
			join(from, "app.patch"),
			[
				"diff --git a/link b/link",
				"new file mode 120000",
				"--- /dev/null",
				"+++ b/link",
				"@@ -0,0 +1 @@",
				`+${outside}`,
				"\\ No newline at end of file",
				adds("link/owned.txt"),
			].join("\n"),
		);

		const came = await arrives({ ...tree, patch: "app.patch" });

		expect(came.did, came.why).toBe("refused");
		expect(came.why).toContain("is beyond a symbolic link");
		expect(readdirSync(outside), "written where the link leads").toEqual([]);
	}, 60_000);

	it("is refused where the patch adds a file through a link its bundle's commit holds, and nothing is written where the link leads", async () => {
		const outside = folder(made, "outside");
		const { from, tree, arrives } = await carried(async (leaving) => {
			symlinkSync(outside, join(leaving, "link"));
			await git(leaving, "add", "link");
			await git(leaving, "commit", "-q", "-m", "add a link");
			return git(leaving, "rev-parse", "HEAD");
		});
		writeFileSync(join(from, "app.patch"), adds("link/owned.txt"));

		const came = await arrives({ ...tree, patch: "app.patch" });

		expect(came.did, came.why).toBe("refused");
		expect(came.why).toContain("is beyond a symbolic link");
		expect(readdirSync(outside), "written where the link leads").toEqual([]);
	}, 60_000);
});

describe("a carried tree whose origin a stranger named", () => {
	afterEach(() => vi.unstubAllEnvs());

	// git hands an origin written `name::address` to a program named
	// for it, and `ext` runs its address as a command. Git refuses
	// `ext` unless the person's settings allow it, so they do here.
	it.each([
		["as git names it", "ext", "::"],
		["in capitals, which a Mac's disk reads as the same program", "EXT", "::"],
		["a digit first, which git takes for a name too", "0ext", "::"],
		["as a scheme git doesn't reach itself", "ext", "://"],
	])(
		"is refused, and starts nothing, where the origin names a command for git to run, %s",
		async (_how, helper, mark) => {
			vi.stubEnv("GIT_CONFIG_COUNT", "1");
			vi.stubEnv("GIT_CONFIG_KEY_0", "protocol.ext.allow");
			vi.stubEnv("GIT_CONFIG_VALUE_0", "always");
			const { home, tree, arrives } = await carried();
			const ran = join(home, "ran");

			const came = await arrives({
				...tree,
				origin: `${helper}${mark}sh -c 'touch ${ran}'`,
			});

			expect(came.did, came.why).toBe("refused");
			expect(came.why, "naming the program, and none of the address").toBe(
				`Its done file names an origin git would hand to a program named for ${helper}, so it isn't given to git.`,
			);
			expect(existsSync(ran), "the command ran").toBe(false);
		},
		60_000,
	);
});

describe("a carried tree whose bundle a stranger wrote", () => {
	it("is refused where the bundle is no bundle", async () => {
		const { from, tree, arrives } = await carried();
		writeFileSync(join(from, "app.bundle"), "# v2 git bundle\nnot one\n");

		const came = await arrives(tree);

		expect(came.did, came.why).toBe("refused");
		expect(came.why).toContain("git couldn't take its bundle");
	}, 60_000);

	it("is refused where the bundle holds another commit than the one its done file names", async () => {
		const { tree, arrives } = await carried();

		const came = await arrives({ ...tree, head: `${"0".repeat(39)}1` });

		expect(came.did, came.why).toBe("refused");
		expect(came.why).toContain("didn't come");
	}, 60_000);

	it("takes no hook and no setting of the checkout it was made in", async () => {
		const { tree, placed, arrives } = await carried(async (leaving) => {
			await git(leaving, "config", "core.hooksPath", join(leaving, "hooks"));
			await git(leaving, "config", "filter.mark.clean", "touch /tmp/ran");
			writeFileSync(
				join(leaving, ".git", "hooks", "post-checkout"),
				"#!/bin/sh\nexit 1\n",
				{ mode: 0o755 },
			);
			return commit(leaving, "work.txt", "unpushed\n");
		});

		const came = await arrives(tree);

		expect(came.did, came.why).toBe("cloned");
		const settings = readFileSync(join(placed, ".git", "config"), "utf8");
		expect(settings).not.toContain("hooksPath");
		expect(settings).not.toContain("filter");
		expect(
			existsSync(join(placed, ".git", "hooks", "post-checkout")),
			"its hook came",
		).toBe(false);
	}, 60_000);

	it("is refused where the bundle's commit holds a hook in a folder named as git's own, which is not checked out", async () => {
		const { tree, placed, arrives } = await carried(async (leaving) => {
			// A tree no git makes from files: a hook under an entry `.git`.
			const made = (how: string[], input: string) =>
				execFileSync("git", ["-C", leaving, ...how], {
					input,
					encoding: "utf8",
				}).trim();
			const hook = made(["hash-object", "-w", "--stdin"], "#!/bin/sh\n");
			const hooks = made(["mktree"], `100755 blob ${hook}\tpost-checkout\n`);
			const own = made(["mktree"], `040000 tree ${hooks}\thooks\n`);
			const top = made(["mktree"], `040000 tree ${own}\t.git\n`);
			const head = made(
				["commit-tree", top, "-p", "HEAD", "-m", "a hook of its own"],
				"",
			);
			await git(leaving, "update-ref", "refs/heads/topic", head);
			return head;
		});

		const came = await arrives(tree);

		expect(came.did, came.why).toBe("refused");
		expect(came.why).toContain("git couldn't check out topic");
		expect(
			existsSync(join(placed, ".git", "hooks", "post-checkout")),
			"the hook was checked out",
		).toBe(false);
	}, 60_000);
});
