/**
 * What a sweep counts of the trees set aside whole, and which it takes
 * back: over worktrees real git cut and reclaim's own move set aside.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, expect, it } from "vitest";
import {
	type SetAsideAsk,
	sweepSetAside,
} from "../../../../lib/core/work/set-aside/taken.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { disposeRepo, git } from "../../../support/git-fixture.ts";
import {
	aside,
	type Bench,
	bench,
	cutTree,
	DAY_MS,
	writtenLater,
} from "./support/cut-aside.ts";

const made: Bench[] = [];
afterEach(() => {
	for (const at of made.splice(0)) {
		disposeRepo(at.repo);
		rmSync(at.root, { recursive: true, force: true });
	}
});

/** A bench and a tree cut from it, not yet set aside. */
async function cut(
	files?: Record<string, string>,
): Promise<{ at: Bench; tree: string }> {
	const at = await bench(files);
	made.push(at);
	return { at, tree: await cutTree(at, "snapshot-a") };
}

/** Whether anything stands at `path`, in a word a failure can say. */
function there(path: string): "there" | "gone" {
	return existsSync(path) ? "there" : "gone";
}

/** A day past the days a tree set aside stands. */
const PAST = () => Date.now() + (SWEEP_NUMBERS.setAsideDays + 1) * DAY_MS;

/** A paced sweep's ask over the bench's folders, past the days, nothing busy. */
function ask(at: Bench, over: Partial<SetAsideAsk> = {}): SetAsideAsk {
	return {
		dir: at.stranded,
		keptOut: at.keptOut,
		takes: true,
		now: PAST(),
		busyAmong: async () => new Set<string>(),
		...over,
	};
}

it("counts nothing where no tree was ever set aside", async () => {
	const { at } = await cut();

	expect(await sweepSetAside(ask(at))).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	// Counting makes no folder.
	expect(there(at.stranded)).toBe("gone");
	expect(there(at.keptOut)).toBe("gone");
});

it("counts the trees set aside, their files and their megabytes, taking none unpaced", async () => {
	const { at, tree } = await cut();
	writeFileSync(join(tree, "big.bin"), Buffer.alloc(3 * 1024 * 1024, 1));
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at, { takes: false }));

	expect(said).toEqual({
		folders: 1,
		files: 4,
		mb: 3,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	expect(there(stands)).toBe("there");
});

it("leaves a tree set aside under the days, and counts it as waiting", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const said = await sweepSetAside(
		ask(at, { now: Date.now() + (SWEEP_NUMBERS.setAsideDays - 1) * DAY_MS }),
	);

	expect(said).toMatchObject({ folders: 1, waiting: 1 });
	expect(said.took).toBeUndefined();
	expect(there(stands)).toBe("there");
});

it("takes a tree past the days that holds its checkout's files alone", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.folders).toBe(1);
	expect(said.took).toEqual([
		{
			path: stands,
			files: 3,
			mb: 0,
			why: expect.stringMatching(
				/^nothing written in it for 8 days, and it held only what/,
			),
		},
	]);
	expect(said.kept).toBeUndefined();
	expect(there(stands)).toBe("gone");
	expect(there(at.keptOut)).toBe("gone");
});

it("counts the days from the newest thing written in the tree", async () => {
	const { at, tree } = await cut();
	// Written six days on: the tree has stood two days since, not eight.
	writtenLater(join(tree, "notes.md"), "still at work\n", 6 * DAY_MS);
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said).toMatchObject({ waiting: 1 });
	expect(there(join(stands, "notes.md"))).toBe("there");
});

it("moves out what the repository doesn't hold, says each by path, then takes the rest", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	writtenLater(join(tree, "src/main.ts"), "changed and never committed\n");
	writtenLater(join(tree, "src/deep/more.ts"), "new and deeper\n");
	const stands = aside(at, tree);
	const gitWas = readFileSync(join(stands, ".git-was"), "utf8");

	const said = await sweepSetAside(ask(at));

	const out = join(at.keptOut, basename(stands));
	expect(said.took).toEqual([
		{
			path: stands,
			files: 5,
			mb: 0,
			why: expect.stringMatching(/^nothing written in it for 8 days; 3 files/),
			keptOut: {
				at: out,
				files: 3,
				paths: ["notes.md", "src/deep/more.ts", "src/main.ts"],
			},
		},
	]);
	expect(there(stands)).toBe("gone");
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe(
		"written by a reader\n",
	);
	expect(readFileSync(join(out, "src/main.ts"), "utf8")).toBe(
		"changed and never committed\n",
	);
	expect(readFileSync(join(out, "src/deep/more.ts"), "utf8")).toBe(
		"new and deeper\n",
	);
	// What names the repository they were cut from goes with them.
	expect(readFileSync(join(out, ".git-was"), "utf8")).toBe(gitWas);
	// The checkout's own file is not kept.
	expect(there(join(out, "README.md"))).toBe("gone");
});

it("takes whole a tree whose late files the repository holds", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "src/main.ts"), "committed later\n");
	await git(tree, "add", "-A");
	await git(tree, "commit", "-q", "-m", "work that was kept");
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.took).toHaveLength(1);
	expect(said.took?.[0]?.keptOut).toBeUndefined();
	expect(there(stands)).toBe("gone");
	expect(there(at.keptOut)).toBe("gone");
});

it("names only the first paths moved out of a tree that held many, and counts the rest", async () => {
	const { at, tree } = await cut();
	const most = SWEEP_NUMBERS.keptOutPathsSaid;
	for (let file = 0; file < most + 5; file++) {
		writtenLater(join(tree, `out/${String(file).padStart(3, "0")}.txt`), "x\n");
	}
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	const kept = said.took?.[0]?.keptOut;
	expect(kept?.files).toBe(most + 5);
	expect(kept?.paths).toHaveLength(most);
	expect(kept?.paths[0]).toBe("out/000.txt");
	expect(kept?.more).toBe(5);
	expect(readdirSync(join(at.keptOut, basename(stands), "out"))).toHaveLength(
		most + 5,
	);
});

it("counts what was moved out, in the run that moved it and every run after", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	aside(at, tree);

	const first = await sweepSetAside(ask(at));
	const second = await sweepSetAside(ask(at));

	// The file and the `.git-was` beside it.
	expect(first.keptOut).toEqual({ folders: 1, files: 2, mb: 0 });
	expect(second).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
		keptOut: { folders: 1, files: 2, mb: 0 },
	});
});

it("keeps a tree something works in, and one the machine can't speak for", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);

	const busy = await sweepSetAside(
		ask(at, { busyAmong: async (paths) => new Set(paths) }),
	);
	const unsaid = await sweepSetAside(
		ask(at, { busyAmong: async () => undefined }),
	);
	const unasked = await sweepSetAside({
		dir: at.stranded,
		keptOut: at.keptOut,
		takes: true,
		now: PAST(),
	});

	expect(busy.kept).toEqual([
		{ path: stands, why: expect.stringMatching(/something works in it/) },
	]);
	expect(unsaid.kept).toEqual([
		{ path: stands, why: expect.stringMatching(/can't say/) },
	]);
	expect(unasked.kept).toEqual(unsaid.kept);
	expect(there(stands)).toBe("there");
});

it("keeps whole a tree that can't be read as a checkout, and says why", async () => {
	const { at, tree } = await cut();
	mkdirSync(join(tree, "inner", ".git"), { recursive: true });
	writtenLater(join(tree, "inner", ".git", "HEAD"), "ref: refs/heads/main\n");
	const stands = aside(at, tree);

	const said = await sweepSetAside(ask(at));

	expect(said.took).toBeUndefined();
	expect(said.kept).toEqual([
		{ path: stands, why: expect.stringMatching(/inner\/\.git/) },
	]);
	expect(there(join(stands, "inner", ".git", "HEAD"))).toBe("there");
	expect(there(at.keptOut)).toBe("gone");
});

it("keeps the rest of a tree where a file couldn't be moved out, and says where the others went", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "a.md"), "first\n");
	writtenLater(join(tree, "b/c.md"), "second\n");
	const stands = aside(at, tree);
	// Something already stands where the second would go.
	const out = join(at.keptOut, basename(stands));
	mkdirSync(out, { recursive: true });
	writeFileSync(join(out, "b"), "no folder\n");

	const said = await sweepSetAside(ask(at));

	expect(said.took).toBeUndefined();
	expect(said.kept).toEqual([
		{
			path: stands,
			why: expect.stringMatching(
				/^1 of 2 files .* b\/c\.md .* so the rest stays/,
			),
		},
	]);
	expect(readFileSync(join(out, "a.md"), "utf8")).toBe("first\n");
	expect(readFileSync(join(stands, "b/c.md"), "utf8")).toBe("second\n");
	expect(there(join(stands, "README.md"))).toBe("there");
});

it("says a tree it couldn't remove is still there, with what it moved out", async () => {
	const { at, tree } = await cut();
	writtenLater(join(tree, "notes.md"), "written by a reader\n");
	const stands = aside(at, tree);

	const said = await sweepSetAside(
		ask(at, {
			remove: async () => {
				throw new Error("rm: Permission denied");
			},
		}),
	);

	expect(said.took).toBeUndefined();
	expect(said.kept).toEqual([
		{
			path: stands,
			why: expect.stringMatching(
				/couldn't be removed \(rm: Permission denied\).*1 file/,
			),
		},
	]);
	expect(there(join(at.keptOut, basename(stands), "notes.md"))).toBe("there");
});

it("takes nothing more once it is told to stand down, and says for what", async () => {
	const { at, tree } = await cut();
	const first = aside(at, tree);
	const second = aside(at, await cutTree(at, "snapshot-b"));
	let asked = 0;

	const said = await sweepSetAside(
		ask(at, {
			standsDownFor: () =>
				asked++ === 0 ? undefined : "a switch standing armed",
		}),
	);

	expect(said.took).toHaveLength(1);
	expect(said.stoodDownFor).toBe("a switch standing armed");
	expect([there(first), there(second)].sort()).toEqual(["gone", "there"]);
});

it("counts and takes only folders of their own, never a link or a file beside them", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	const outside = join(at.root, "outside");
	mkdirSync(outside);
	writeFileSync(join(outside, "theirs.md"), "not set aside\n");
	symlinkSync(outside, join(at.stranded, "a-link"));
	writeFileSync(join(at.stranded, "a-file"), "no tree\n");

	const said = await sweepSetAside(ask(at));

	expect(said.folders).toBe(1);
	expect(said.took?.map((one) => one.path)).toEqual([stands]);
	expect(there(join(outside, "theirs.md"))).toBe("there");
	expect(there(join(at.stranded, "a-file"))).toBe("there");
});

it("takes nothing where its folder of trees set aside is a link", async () => {
	const { at, tree } = await cut();
	const stands = aside(at, tree);
	// The folder itself moved elsewhere, and a link left in its place.
	const real = join(at.root, "elsewhere");
	renameSync(at.stranded, real);
	symlinkSync(real, at.stranded);
	const moved = join(real, basename(stands));

	const said = await sweepSetAside(ask(at));

	expect(said).toMatchObject({ folders: 0 });
	expect(there(moved)).toBe("there");
});

it("says a tree it couldn't read, and leaves it", async () => {
	const { at, tree } = await cut();
	mkdirSync(join(tree, "shut"));
	writeFileSync(join(tree, "shut", "in.md"), "unread\n");
	const stands = aside(at, tree);
	chmodSync(join(stands, "shut"), 0o000);
	try {
		const said = await sweepSetAside(ask(at));

		// Root reads through any mode, and then the tree simply goes.
		if (process.getuid?.() === 0) return;
		expect(said.took).toBeUndefined();
		expect(said.kept).toEqual([
			{ path: stands, why: expect.stringMatching(/couldn't be read/) },
		]);
		expect(there(stands)).toBe("there");
	} finally {
		if (existsSync(join(stands, "shut")))
			chmodSync(join(stands, "shut"), 0o755);
	}
});
