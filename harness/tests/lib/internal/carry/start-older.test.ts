/**
 * The files never added in the checkout a session was started in,
 * weighed against when the session began, through real git and a
 * real disk: which go with its carry, which stay as the person's,
 * what is said of those, and that the patch leaves them out.
 */

import {
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { patchChanges } from "../../../../lib/internal/carry/changes.ts";
import {
	type StartPlaces,
	startFolderRead,
} from "../../../../lib/internal/carry/start-folder.ts";
import {
	saidOfStart,
	startTakenBy,
} from "../../../../lib/internal/carry/start-taken.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

/** The folders a case makes, each removed once it ends. */
const made: string[] = [];
afterEach(() => removeAll(made));

/** A checkout on a branch under a home's `src`, where the fence keeps its settings, and the places it is judged against. */
async function started(largest?: number) {
	const home = folder(made, "home");
	const trees = join(home, "state", "work", "trees");
	const tree = await cloneAt(await bareOrigin(made), join(home, "src", "app"));
	await git(tree, "checkout", "-q", "-b", "topic");
	const places: StartPlaces = {
		home,
		trees,
		...(largest === undefined ? {} : { largest }),
	};
	return { tree, places, home };
}

/**
 * A moment after every file made so far and before any made after
 * it. It waits on either side: a file's change time is stamped from
 * the kernel's coarse clock, a tick behind the clock this reads, so
 * a file made in the same few milliseconds could fall on either side.
 */
async function moment(): Promise<number> {
	// A real pause is the point: the kernel stamps a file's times from
	// its own clock, which no timer a test drives moves.
	const tick = () => new Promise((done) => setTimeout(done, 25));
	await tick();
	const now = Date.now();
	await tick();
	return now;
}

/** Writes each of `names` in `tree`, making the folder it lies in. */
function write(tree: string, ...names: string[]): void {
	for (const name of names) {
		mkdirSync(join(tree, name, ".."), { recursive: true });
		writeFileSync(join(tree, name), `${name}\n`);
	}
}

describe("a file never added, weighed against when its session began", () => {
	it("goes where it was made or changed since, and stays, named, where it is older", async () => {
		const { tree, places } = await started();
		write(tree, "old.txt", "notes/kept.txt", "rewritten.txt");
		const began = await moment();
		write(tree, "new.txt", "rewritten.txt");

		expect(
			await startFolderRead(exec, tree, { ...places, began }),
			"told the start",
		).toEqual({
			kind: "brought",
			folder: tree,
			linked: 0,
			inside: [],
			added: 2,
			older: { count: 2, names: ["notes/kept.txt", "old.txt"], since: began },
		});
		expect(
			await startFolderRead(exec, tree, places),
			"asked of a folder and no session",
		).toEqual({
			kind: "brought",
			folder: tree,
			linked: 0,
			inside: [],
			added: 4,
		});
	});

	it("goes where only its write time was set back, as a copy made with its times has it", async () => {
		const { tree, places } = await started();
		const began = await moment();
		write(tree, "copied.txt");
		utimesSync(join(tree, "copied.txt"), new Date(0), new Date(0));

		expect(
			await startFolderRead(exec, tree, { ...places, began }),
		).toMatchObject({ kind: "brought", added: 1 });
	});

	it("sends none where nothing says when the session began", async () => {
		const { tree, places } = await started();
		write(tree, "one.txt", "two.txt", "README.md");

		expect(
			await startFolderRead(exec, tree, { ...places, began: "unknown" }),
		).toMatchObject({
			kind: "brought",
			added: 0,
			older: { count: 2, names: ["one.txt", "two.txt"], since: "unknown" },
		});
	});

	it("sets no older file against what the share carries in one file", async () => {
		const { tree, places } = await started(64);
		writeFileSync(join(tree, "dump.bin"), "x".repeat(4096));
		const began = await moment();
		write(tree, "new.txt");

		expect(
			await startFolderRead(exec, tree, { ...places, began }),
		).toMatchObject({ kind: "brought", added: 1, older: { count: 1 } });
	});

	it("leaves a checkout that holds nothing but older files, and says whose they are", async () => {
		const { tree, places } = await started();
		write(tree, "old.txt");
		const began = await moment();

		const read = await startFolderRead(exec, tree, { ...places, began });

		expect(read).toMatchObject({
			kind: "clean",
			left: { folder: tree, count: 1, names: ["old.txt"], since: began },
		});
		expect(read).toHaveProperty(
			"why",
			expect.stringContaining(
				"its 1 file never added lay there before its session began",
			),
		);
	});

	it("refuses a checkout with more older files than a patch leaves out by name, and says why they stay", async () => {
		const { tree, places } = await started();
		write(tree, ...Array.from({ length: 20_001 }, (_, at) => `old/${at}.txt`));
		const began = await moment();

		expect(await startFolderRead(exec, tree, { ...places, began })).toEqual({
			kind: "refused",
			why: "It holds 20001 files never added that lay there before its session began, more than the 20000 a carry leaves out by name: have git ignore them, or move them out, first.",
		});
		expect(
			await startFolderRead(exec, tree, { ...places, began: "unknown" }),
			"where nothing says when the session began",
		).toEqual({
			kind: "refused",
			why: "It holds 20001 files never added that can't be weighed, since nothing says when its session began, more than the 20000 a carry leaves out by name: have git ignore them, or move them out, first.",
		});
	});

	// Linux keeps a name's bytes as they are given; a Mac's disk takes
	// none that is no text, so there is no such file to make there.
	it.skipIf(process.platform === "darwin")(
		"refuses a checkout holding a file whose name is no text, which it can neither weigh nor leave out",
		async () => {
			const { tree, places } = await started();
			writeFileSync(
				Buffer.concat([Buffer.from(`${tree}/f`), Buffer.from([0xff])]),
				"no text\n",
			);

			for (const began of [0, "unknown"] as const) {
				expect(
					await startFolderRead(exec, tree, { ...places, began }),
					String(began),
				).toEqual({
					kind: "refused",
					why: 'It holds a file never added whose name is no text, read here as "f\uFFFD", which a carry can neither weigh against its session\'s start nor leave out by name: name it anew, or move it out, first.',
				});
			}
		},
	);
});

// A move leaves a file's own times alone: weighed by them, what the
// session moved would stay, and it would arrive with the deletions.
describe("a file never added that the commit checked out holds", () => {
	/** A checkout whose branch holds `dir/a.txt` and `dir/b.txt`, committed before `began`. */
	async function holding() {
		const { tree, places } = await started();
		mkdirSync(join(tree, "dir"));
		await commit(tree, "dir/a.txt", "one\n");
		await commit(tree, "dir/b.txt", "two\n");
		return { tree, places, began: await moment() };
	}

	it("goes where its folder was renamed by hand, so the move arrives whole", async () => {
		const { tree, places } = await holding();
		write(tree, "old.txt");
		const began = await moment();
		renameSync(join(tree, "dir"), join(tree, "moved"));

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began },
			exec,
		);

		expect(start).toMatchObject({
			added: 2,
			inside: ["old.txt"],
			older: { count: 1, names: ["old.txt"] },
		});
		const into = folder(made, "staging");
		const patch = await patchChanges(exec, tree, into, "t", ["old.txt"]);
		if (patch.kind !== "patched") throw new Error("nothing was patched");
		const text = readFileSync(join(into, patch.patch), "utf8");
		expect(text, "the files under their new path").toContain("moved/a.txt");
		expect(text).toContain("moved/b.txt");
		expect(text, "and not the person's").not.toContain("old.txt");
	});

	it("goes where it was taken out of git's index, so no carry deletes it where it lands", async () => {
		const { tree, places, began } = await holding();
		await git(tree, "rm", "-q", "--cached", "dir/a.txt");

		expect(
			await startFolderRead(exec, tree, { ...places, began }),
		).toMatchObject({ kind: "brought", added: 1 });
		expect(
			await startFolderRead(exec, tree, { ...places, began }),
		).not.toHaveProperty("older");
	});

	it("goes where nothing says when the session began: the commits a carry takes hold it already", async () => {
		const { tree, places } = await holding();
		write(tree, "old.txt");
		renameSync(join(tree, "dir", "a.txt"), join(tree, "a-moved.txt"));

		expect(
			await startFolderRead(exec, tree, { ...places, began: "unknown" }),
		).toMatchObject({
			kind: "brought",
			added: 1,
			older: { count: 1, names: ["old.txt"], since: "unknown" },
		});
	});

	it("stays where it is older and its content is none the checkout lost, whatever it is named", async () => {
		const { tree, places } = await holding();
		rmSync(join(tree, "dir"), { recursive: true });
		write(tree, "kept/a.txt");

		expect(
			await startFolderRead(exec, tree, {
				...places,
				began: Date.now() + 3_600_000,
			}),
		).toMatchObject({
			kind: "brought",
			added: 0,
			older: { count: 1, names: ["kept/a.txt"] },
		});
	});
});

describe("the checkout a session was started in, taken by its carry", () => {
	it("leaves the older files out of its patch, and tells the session how many stayed and which", async () => {
		const { tree, places, home } = await started();
		write(tree, "old.txt", "notes/old two.txt");
		const began = await moment();
		write(tree, "new.txt");

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began },
			exec,
		);

		expect(start).toMatchObject({
			folder: tree,
			inside: ["notes/old two.txt", "old.txt"],
			added: 1,
			older: { count: 2 },
		});
		if (start === undefined) throw new Error("the checkout wasn't taken");
		const said = saidOfStart(start, home);
		expect(said).toContain("its changes, 1 file never added among them,");
		expect(said).toContain(
			'stays as it is. Of its files never added, 2 files lay there before this session began and are unchanged since, so they stayed in the checkout and went with no carry. Their names, as the checkout gives them and nothing checked: "notes/old two.txt", "old.txt". Ask for one where it is needed.',
		);
	});

	it("tells a session whose checkout holds only older files that they stayed, and takes nothing", async () => {
		const { tree, places, home } = await started();
		write(tree, "old.txt");
		const began = await moment();

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began },
			exec,
		);

		if (start === undefined) throw new Error("nothing is said of it");
		expect(start, "it stays, and nothing of it goes").toHaveProperty("stays");
		expect(saidOfStart(start, home)).toContain(
			'It holds no commit of its own and no change to a file git tracks for a carry to take. Of its files never added, 1 file lay there before this session began and is unchanged since, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: "old.txt".',
		);
	});

	it("tells a session whose start nothing says that none of its files never added went, and claims nothing of who made them", async () => {
		const { tree, places, home } = await started();
		write(tree, "made-by-whom.txt");

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began: "unknown" },
			exec,
		);

		if (start === undefined) throw new Error("nothing is said of it");
		const said = saidOfStart(start, home);
		expect(said).toContain(
			"It holds no commit of its own and no change to a file git tracks for a carry to take. Nothing says when this session began, so its 1 file never added didn't go: it stayed in the checkout.",
		);
		expect(said).not.toMatch(/this session made|before this session began/);
	});

	it("names ten of those that stayed, and counts the rest", async () => {
		const { tree, places, home } = await started();
		write(tree, ...Array.from({ length: 12 }, (_, at) => `old-${at + 10}.txt`));
		const began = await moment();
		write(tree, "new.txt");

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began },
			exec,
		);

		if (start === undefined) throw new Error("the checkout wasn't taken");
		expect(saidOfStart(start, home)).toContain(
			'"old-18.txt", "old-19.txt", and 2 more. Ask for one',
		);
	});
});

describe("a patch of a tree's changes, told what to leave out", () => {
	/** The patch of `tree` less `leftOut`, as text; nothing where it is clean. */
	async function patched(tree: string, leftOut: readonly string[]) {
		const into = folder(made, "staging");
		const patch = await patchChanges(exec, tree, into, "t", leftOut);
		return patch.kind === "patched"
			? readFileSync(join(into, patch.patch), "utf8")
			: patch;
	}

	it("leaves out a file by its name as it is, whatever the name holds", async () => {
		const { tree } = await started();
		const odd = [":colon.txt", "two words.txt", "a\nb.txt", "sub/[x]*.txt"];
		// Each of these a name above would take with it, read as a pattern
		// or as git's own marks rather than as itself.
		const beside = ["sub/xyz.txt", "colon.txt", "two", "a", "sub/x"];
		write(tree, "new.txt", "sub/new.txt", ...beside, ...odd);

		const patch = await patched(tree, odd);

		for (const name of ["new.txt", "sub/new.txt", ...beside]) {
			expect(patch, name).toContain(`diff --git a/${name} b/${name}\n`);
		}
		for (const name of [":colon", "two words", "b.txt", "[x]"]) {
			expect(patch, name).not.toContain(name);
		}
	});

	it("leaves out more names than a command line holds", async () => {
		const { tree } = await started();
		// Past what a command line takes in all, two mebibytes on Linux
		// and one on a Mac: 3,200 names of some seven hundred characters
		// each, which is within what either lets a path be.
		const deep = Array.from({ length: 3 }, () => "d".repeat(230)).join("/");
		const old = Array.from({ length: 3200 }, (_, at) => `${deep}/${at}.txt`);
		write(tree, "new.txt", ...old);

		const patch = await patched(tree, old);

		expect(patch).toContain("b/new.txt");
		expect(patch).not.toContain("ddd");
	});
});
