/**
 * Which folders a sweep makes again for an aged park, and what their
 * file says: one found gone among the work tool's own trees with no
 * entry to say what took it, none where a tree was cut since or a link
 * stands on the way, and the words for each way a tree's work is held.
 *
 * Over real cut trees (support/sweep-live.ts), removed as a release
 * removes one, since what is asked is what stands at a tree's place
 * once it has gone.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { SweptTree } from "../../../lib/core/work/sweep.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	goneWords,
	leaveFolders,
	leftTrees,
	stoodAt,
	takeAwayLeft,
	takenWords,
} from "../../../lib/core/work/tree-taken.ts";
import {
	readTakenNote,
	TREE_TAKEN,
	writeTakenNote,
} from "../../../lib/core/work/tree-taken-file.ts";
import { git } from "../../support/git-fixture.ts";
import { disposeAll, setUp } from "./support/sweep-live.ts";

let aside: string;

beforeEach(() => {
	aside = mkdtempSync(join(tmpdir(), "tree-taken-made-"));
});

afterEach(() => {
	disposeAll();
	rmSync(aside, { recursive: true, force: true });
});

/** The session parked in every case. */
const PARKED = "01a2-parked";

/** When each folder is made. */
const NOW = Date.parse("2026-12-16T10:00:00.000Z");

/** The lines of `words` too long for a session's window. */
const tooLong = (words: readonly string[]) =>
	words.filter((line) => line.length >= SWEEP_NUMBERS.takenLineChars);

/**
 * A tree the work tool cut at a branch, a park's folder inside it, and
 * the tree then removed as a release or a reclaim removes one: with no
 * entry of a sweep's to say so.
 */
async function goneUnsaid(name = "worktree-released") {
	const live = await setUp();
	const tree = await live.cut(name, ["-b", name, "@", "main"]);
	const stoodIn = join(tree, "docs");
	mkdirSync(stoodIn);
	const stood = stoodAt(stoodIn);
	await git(live.main, "worktree", "remove", "--force", tree);
	return { ...live, tree, stoodIn, stood, rows: join(live.state, "rows.json") };
}

describe("a park's folder found gone among the work tool's trees", () => {
	it("is made again though no entry says what took its tree, and says so", async () => {
		const { state, tree, stoodIn, rows } = await goneUnsaid();
		const log = join(state, "sweep.log");

		const left = leaveFolders([], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
			within: [state],
			log,
		});

		expect(left, "the folder made again").toEqual({
			made: [{ folder: stoodIn, tree, sessions: [PARKED] }],
			unmade: [],
		});
		expect(readdirSync(stoodIn), "what it holds").toEqual([TREE_TAKEN]);
		const words = readTakenNote(stoodIn)?.words ?? [];
		const said = words.join(" ");
		expect(said, "which tree").toContain(`The tree was at ${tree}.`);
		expect(said, "that nothing says what took it").toContain(
			"Nothing here recorded what took it",
		);
		expect(said, "where to look").toContain(log);
		expect(said, "how to cut it again").toContain(
			"ask the work tool for a tree at the branch it stood on",
		);
		expect(tooLong(words), "lines too long to read").toEqual([]);
		expect(leftTrees(rows), "the row that tends it").toEqual([tree]);
	});

	it("is not made where the folder lay outside them, or under no name of a tree's", async () => {
		const { state, rows } = await goneUnsaid();
		const elsewhere = join(aside, "worktree-of-mine", "docs");
		const unnamed = join(state, "cut", "docs");

		const left = leaveFolders(
			[],
			[
				{ session: PARKED, stoodIn: elsewhere },
				{ session: "01a2-other", stoodIn: unnamed },
			],
			{ now: NOW, rows, within: [state] },
		);

		expect(left, "folders made where no tree is known to have stood").toEqual({
			made: [],
			unmade: [],
		});
		expect(existsSync(join(aside, "worktree-of-mine")), "outside them").toBe(
			false,
		);
		expect(existsSync(unnamed), "under the records' folder").toBe(false);
	});

	it("is not made with no folder of the work tool's trees given", async () => {
		const { stoodIn, rows } = await goneUnsaid();

		const left = leaveFolders([], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
		});

		expect(left).toEqual({ made: [], unmade: [] });
		expect(existsSync(stoodIn), "the folder").toBe(false);
	});
});

describe("a folder is made again only where it is the sweep's to make", () => {
	/** The entry a sweep writes of a tree it took at `path`. */
	const took = (path: string): SweptTree => ({
		path,
		branch: "worktree-released",
		why: "its session ended and its work is on its branch",
	});

	it("leaves a folder that still stands as it is", async () => {
		const { state, tree, stoodIn, rows } = await goneUnsaid();
		mkdirSync(stoodIn, { recursive: true });
		writeFileSync(join(stoodIn, "notes.txt"), "mine\n");

		const left = leaveFolders([took(tree)], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
			within: [state],
		});

		expect(left, "made over a folder that stands").toEqual({
			made: [],
			unmade: [],
		});
		expect(readdirSync(stoodIn), "what the folder holds").toEqual([
			"notes.txt",
		]);
		expect(leftTrees(rows), "a row for it").toEqual([]);
	});

	it("makes none inside a tree cut there since", async () => {
		const { main, state, tree, stoodIn, rows } = await goneUnsaid();
		await git(main, "worktree", "add", "-q", tree, "worktree-released");

		const left = leaveFolders([took(tree)], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
			within: [state],
		});

		expect(left, "made inside a standing tree").toEqual({
			made: [],
			unmade: [],
		});
		expect(existsSync(stoodIn), "a folder put into the tree").toBe(false);
		expect(leftTrees(rows), "a row for it").toEqual([]);
	});

	it("makes none behind a link standing where the tree was, and says which it couldn't", async () => {
		const { state, tree, stoodIn, rows } = await goneUnsaid();
		const target = join(aside, "somebody's");
		mkdirSync(target);
		symlinkSync(target, tree);

		const left = leaveFolders([took(tree)], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
			within: [state],
		});

		expect(left, "with a link on the way").toEqual({
			made: [],
			unmade: [stoodIn],
		});
		expect(readdirSync(target), "what landed behind the link").toEqual([]);
		expect(leftTrees(rows), "a row for it").toEqual([]);
	});

	it("makes none where the folder the tree lay in is gone", async () => {
		const gone = join(aside, "trees", "worktree-released");

		const left = leaveFolders(
			[took(gone)],
			[{ session: PARKED, stoodIn: join(gone, "docs") }],
			{ now: NOW, rows: join(aside, "rows.json") },
		);

		expect(left).toEqual({ made: [], unmade: [join(gone, "docs")] });
		expect(existsSync(join(aside, "trees")), "a trees folder made").toBe(false);
	});

	it("keeps its row at the folder a hand's file stops the taking away at", async () => {
		const { state, tree, stoodIn, rows } = await goneUnsaid();
		leaveFolders([took(tree)], [{ session: PARKED, stoodIn }], {
			now: NOW,
			rows,
			within: [state],
		});
		writeFileSync(join(tree, "notes.txt"), "mine\n");
		const quiet = {
			waits: () => false,
			parkedIn: () => false,
			stoodIn: async () => new Set<string>(),
		};

		const first = await takeAwayLeft(rows, quiet);
		const second = await takeAwayLeft(rows, quiet);

		expect(first, "with a hand's file above the park's folder").toEqual({
			stand: 1,
			went: [],
		});
		expect(readdirSync(tree), "what stands at the tree's place").toEqual([
			"notes.txt",
		]);
		expect(second, "tended again, its own folder gone").toEqual(first);
		expect(leftTrees(rows), "the row that keeps the hand's file").toEqual([
			tree,
		]);
	});

	it("makes one folder for every park that stood in it", async () => {
		const { state, tree, stoodIn, rows } = await goneUnsaid();

		const left = leaveFolders(
			[took(tree)],
			[
				{ session: PARKED, stoodIn },
				{ session: "01a2-second", stoodIn },
			],
			{ now: NOW, rows, within: [state] },
		);

		expect(left.made).toEqual([
			{ folder: stoodIn, tree, sessions: [PARKED, "01a2-second"] },
		]);
		expect(readTakenNote(stoodIn)?.sessions).toEqual([PARKED, "01a2-second"]);
	});
});

describe("the rows of the folders made again", () => {
	it("count only a row whose folder lies in its tree, whatever else the file holds", () => {
		const rows = join(aside, "rows.json");
		const at = "2026-12-16T10:00:00.000Z";
		writeFileSync(
			rows,
			JSON.stringify({
				"/trees/worktree-a/docs": { tree: "/trees/worktree-a", at },
				"/home/someone": { tree: "/trees/worktree-b", at },
				"/trees/worktree-c": { tree: "worktree-c", at },
				"/trees/worktree-d": { tree: 5, at },
				"/trees/worktree-e": { tree: "/trees/worktree-e" },
				"/trees/worktree-f": "a string",
				"/trees/worktree-g": null,
			}),
		);

		expect(leftTrees(rows), "the trees its rows name").toEqual([
			"/trees/worktree-a",
		]);
	});

	it.each([
		{ holding: "half a row", text: '{"/trees/worktree-a": {"tree": "/tr' },
		{ holding: "a list", text: "[1, 2]" },
		{ holding: "a word", text: '"rows"' },
	])("are none where the file holds $holding", ({ text }) => {
		const rows = join(aside, "rows.json");
		writeFileSync(rows, text);

		expect(leftTrees(rows)).toEqual([]);
	});
});

describe("where a tree stood", () => {
	it("is the branch its own checkout's HEAD names, and the folder that checkout is in", async () => {
		const { cut } = await setUp();
		const tree = await cut("worktree-stood", ["-b", "stood", "@", "main"]);
		mkdirSync(join(tree, "docs", "deep"), { recursive: true });

		expect(stoodAt(join(tree, "docs", "deep"))).toEqual({
			top: tree,
			branch: "stood",
		});
	});

	it("is its commit where it stood on no branch", async () => {
		const { cut } = await setUp();
		const tree = await cut("snapshot-stood", ["--detach", "@", "main"]);

		expect(stoodAt(tree)).toEqual({
			top: tree,
			commit: expect.stringMatching(/^[0-9a-f]{40}$/),
		});
	});

	it("is nothing where the HEAD names a branch no ref could be", () => {
		const folder = join(aside, "odd");
		mkdirSync(join(folder, ".git"), { recursive: true });
		writeFileSync(
			join(folder, ".git", "HEAD"),
			"ref: refs/heads/work\u001b[31m and run this\n",
		);

		expect(stoodAt(folder)).toBe(undefined);
	});

	it("says nothing of a tree from a checkout that only encloses it", async () => {
		// The park's folder was gone when it was first heard of, so the
		// HEAD read was that of a checkout above the tree's place.
		const { main, state, tree, stoodIn, rows } = await goneUnsaid();
		const enclosing = stoodAt(main);

		leaveFolders(
			[{ path: tree, why: "its session ended and its work is on its branch" }],
			[
				{
					session: PARKED,
					stoodIn,
					...(enclosing ? { stood: enclosing } : {}),
				},
			],
			{ now: NOW, rows, within: [state] },
		);

		const said = (readTakenNote(stoodIn)?.words ?? []).join(" ");
		expect(enclosing, "the enclosing checkout's own HEAD").toEqual({
			top: main,
			branch: "main",
		});
		expect(said, "what is said of where the tree stood").toContain(
			"Its HEAD wasn't read before it went.",
		);
		expect(said, "the enclosing checkout's branch").not.toContain(
			"the branch main",
		);
	});
});

describe("what a session woken where its tree was taken is told", () => {
	const tree = "/home/someone/.local/share/pi/work/trees/worktree-repo-topic";
	const why = "its session ended and its work is on its branch";
	const top = { below: false, own: true };
	const commit = "0123456789abcdef0123456789abcdef01234567";
	const told = (
		taken: Omit<SweptTree, "path" | "why">,
		stood = {},
		lies = top,
	) => takenWords({ path: tree, why, ...taken }, stood, NOW, lies);

	it.each([
		{
			held: "on a branch a remote holds",
			words: told({ branch: "topic", remote: "origin/topic" }),
			says: [
				"It stood on the branch topic, which stays in the checkout it was cut from.",
				"The remote holds its commit as origin/topic.",
				"To cut it again, ask the work tool for a tree at topic.",
			],
		},
		{
			held: "on a branch no remote holds",
			words: told({ branch: "topic", unpushed: true }),
			says: [
				"No remote holds its commit.",
				"To cut it again, ask the work tool for a tree at topic.",
			],
		},
		{
			held: "on trunk, its branch gone with it",
			words: told({ branch: "topic", branchGone: true, landed: 12 }),
			says: [
				"It stood on the branch topic, which went too, since origin's trunk holds every commit of it.",
				"The pull request #12 merged at its head.",
				"To cut it again, ask the work tool for a tree at a new branch from origin's trunk.",
			],
		},
		{
			held: "at a snapshot's commit",
			words: told({ commit }),
			says: [
				`It stood on no branch, at the commit ${commit}.`,
				`To cut it again, ask the work tool for a snapshot at ${commit}.`,
			],
		},
		{
			held: "under a ref its work was put aside to",
			words: told({
				branch: "topic",
				aside: "refs/pi/aside/topic",
				asideIn: "/home/someone/src/repo",
			}),
			says: [
				"The work only it held is put aside whole under the ref refs/pi/aside/topic.",
				"That ref is in the repository at /home/someone/src/repo.",
				"To cut it again as it stood, run the git commands that ref's commit message gives.",
			],
		},
		{
			held: "on the branch its HEAD named, where the entry names none",
			words: told({}, { branch: "topic" }),
			says: ["To cut it again, ask the work tool for a tree at topic."],
		},
		{
			held: "nowhere its entry or its HEAD names",
			words: told({}),
			says: [
				"Its HEAD wasn't read before it went.",
				"To cut it again, ask the work tool for a tree at a new branch from origin's trunk.",
			],
		},
	])("says where its work is, held $held", ({ words, says }) => {
		const said = words.join(" ");

		for (const line of says) expect(said).toContain(line);
		expect(said, "what took it").toContain(
			"The work tool's sweep took the tree this session stood in, on 2026-12-16T10:00:00.000Z.",
		);
		expect(said, "why it could go").toContain(`Why the tree could go: ${why}.`);
		expect(tooLong(words), "lines too long to read").toEqual([]);
	});

	it.each([
		{
			where: "at the top of a tree the work tool cuts",
			lies: top,
			says: "The work tool clears this folder before it cuts there",
		},
		{
			where: "below the top of one",
			lies: { below: true, own: true },
			says: "the work tool refuses one while a session stands in it",
		},
		{
			where: "in a tree something else cut",
			lies: { below: false, own: false },
			says: "Whatever cuts a tree there may refuse while this folder stands",
		},
	])("says what a cut there does with the folder, $where", ({ lies, says }) => {
		const words = told({ branch: "topic" }, {}, lies);

		expect(words.join(" ")).toContain(says);
		expect(words.join(" "), "a tool that cuts no such tree").not.toContain(
			"quest",
		);
		expect(tooLong(words), "lines too long to read").toEqual([]);
	});

	it("breaks a path no line holds rather than run past a line's length", () => {
		const deep = `/home/${"a-very-long-folder-name/".repeat(20)}tree`;

		const taken = takenWords({ path: deep, why }, {}, NOW, top);
		const gone = goneWords(deep, NOW, true, `${deep}/sweep.log`);

		expect(tooLong(taken), "of a tree a sweep took").toEqual([]);
		expect(tooLong(gone), "of a tree found gone").toEqual([]);
		expect(taken.join(""), "the path, whole across its lines").toContain(
			deep.replaceAll(" ", ""),
		);
	});
});

it("tells no more of a file than a sweep writes, whatever wrote it", () => {
	const folder = join(aside, "written-by-another");
	mkdirSync(folder);
	writeTakenNote(folder, {
		at: "2026-12-16T10:00:00.000Z",
		tree: folder,
		sessions: [PARKED],
		words: Array.from({ length: 60 }, () => "x".repeat(600)),
	});

	const words = readTakenNote(folder)?.words ?? [];

	expect(words.length, "the lines read").toBe(SWEEP_NUMBERS.takenLinesMost);
	expect(tooLong(words), "lines longer than a sweep writes").toEqual([]);
});
