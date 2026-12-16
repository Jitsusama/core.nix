/**
 * A tree only an aged park stood in goes, and the park's folder is made
 * again with one file, so a wake still starts there and is told.
 *
 * Over a real repository and real cut trees, as the sweep's live tests
 * are (support/sweep-live.ts): the park is a presence the mesh shows
 * parked, read through the same `sessionFolders` the sweep asks, with
 * its marker made up.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sessionFolders } from "../../../lib/core/work/busy-among.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import { STOPPED_REMOVAL_MS } from "../../../lib/core/work/sweep-orphan.ts";
import { ENDED_ON_BRANCH } from "../../../lib/core/work/sweep-why.ts";
import {
	type AgedPark,
	type LeftAsks,
	leaveFolders,
	leftTrees,
	takeAwayLeft,
} from "../../../lib/core/work/tree-taken.ts";
import {
	clearLeft,
	leftAt,
	readTakenNote,
	strikeReader,
	TREE_TAKEN,
} from "../../../lib/core/work/tree-taken-file.ts";
import { WORK_NAMES } from "../../../lib/core/work/work-names.ts";
import { git } from "../../support/git-fixture.ts";
import { presence } from "../../support/worker-node.ts";
import { disposeAll, landed, settle, setUp } from "./support/sweep-live.ts";

let home: string;

beforeEach(() => {
	// The session records and rosters `sessionFolders` reads beside the
	// mesh: none, in a state folder of this test's own.
	home = mkdtempSync(join(tmpdir(), "tree-taken-"));
	vi.stubEnv("XDG_STATE_HOME", join(home, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(home, "data"));
});

afterEach(() => {
	disposeAll();
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

const DAY_MS = 24 * 60 * 60 * 1000;

/** The session parked in every case. */
const PARKED = "01a2-parked";

/**
 * The sweep's sign of the folders sessions stand in, on a machine whose
 * mesh shows one session parked `daysAgo` in `folder`, and the aged
 * parks it heard of as it was asked.
 */
function meshShowing(folder: string, daysAgo: number, sealed = false) {
	const aged: AgedPark[] = [];
	return {
		aged,
		signs: {
			sessionFolders: () =>
				sessionFolders(
					async () => [{ ...presence(PARKED), state: "parked", cwd: folder }],
					{
						marker: () => ({
							parkedAt: new Date(Date.now() - daysAgo * DAY_MS).toISOString(),
							quest: "QEST-20261201-AAAAAA",
						}),
						sealed: () => sealed,
						passed: (session, why, stoodIn) => {
							if (why === "aged" && stoodIn !== undefined) {
								aged.push({ session, stoodIn });
							}
						},
					},
				),
		},
	};
}

describe("a tree only an aged park stood in", () => {
	it("goes, its work on its branch, and the park's folder is made again with one file saying so", async () => {
		const { state, cut, sweep } = await setUp();
		const tree = await landed(cut, "parked-work");
		await settle(tree);
		// The session stood in a folder inside the tree, as one working in
		// a package of a repository does.
		const stoodIn = join(tree, "docs");
		mkdirSync(stoodIn);
		const mesh = meshShowing(stoodIn, SWEEP_NUMBERS.parkedFolderDays + 1);

		const outcome = await sweep([], undefined, mesh.signs);

		expect(outcome.taken, "the tree an aged park alone stood in").toEqual([
			{
				path: tree,
				branch: "parked-work",
				remote: "origin/parked-work",
				why: ENDED_ON_BRANCH,
			},
		]);
		expect(existsSync(tree), "the tree before its folder is made again").toBe(
			false,
		);

		const rows = join(state, "tree-taken.json");
		const left = leaveFolders(outcome.taken, mesh.aged, {
			now: Date.now(),
			rows,
		});

		expect(left, "the folders it made again").toEqual({
			made: [{ folder: stoodIn, tree, sessions: [PARKED] }],
			unmade: [],
		});
		expect(readdirSync(tree), "the tree's place holds the way alone").toEqual([
			"docs",
		]);
		expect(readdirSync(stoodIn), "the folder holds its one file").toEqual([
			TREE_TAKEN,
		]);
		const note = readTakenNote(stoodIn);
		expect(note?.sessions, "whom the file is for").toEqual([PARKED]);
		const words = (note?.words ?? []).join("\n");
		expect(words, "what took the tree").toContain(tree);
		expect(words, "what took the tree").toContain("sweep");
		expect(words, "where its work is").toContain("parked-work");
		expect(words, "where its work is").toContain("origin/parked-work");
		expect(words, "how to cut it again").toMatch(/cut it again/i);
		expect(
			(note?.words ?? []).filter(
				(line) => line.length >= SWEEP_NUMBERS.takenLineChars,
			),
			"lines too long to read in a session's window",
		).toEqual([]);
		expect(leftTrees(rows), "the trees whose place a folder stands in").toEqual(
			[tree],
		);
	});

	it("stays while the park is inside its week", async () => {
		const { cut, sweep } = await setUp();
		const tree = await landed(cut, "parked-lately");
		await settle(tree);
		const mesh = meshShowing(tree, SWEEP_NUMBERS.parkedFolderDays - 1);

		const outcome = await sweep([], undefined, mesh.signs);

		expect(outcome.taken, "a tree a park of six days stood in").toEqual([]);
		expect(existsSync(join(tree, ".git")), "the tree as it stood").toBe(true);
		expect(mesh.aged, "a park inside its week said aged").toEqual([]);
	});

	it("goes with no folder left where the park's quest is finished", async () => {
		const { state, cut, sweep } = await setUp();
		const tree = await landed(cut, "parked-and-sealed");
		await settle(tree);
		const mesh = meshShowing(tree, 1, true);

		const outcome = await sweep([], undefined, mesh.signs);
		const left = leaveFolders(outcome.taken, mesh.aged, {
			now: Date.now(),
			rows: join(state, "tree-taken.json"),
		});

		expect(
			outcome.taken.map((one) => one.path),
			"the tree taken",
		).toEqual([tree]);
		expect(left, "a folder left for a finished quest's park").toEqual({
			made: [],
			unmade: [],
		});
		expect(existsSync(tree), "anything at the tree's place").toBe(false);
	});
});

it("writes one name in a tree's place, the list's one row of that kind", () => {
	expect(
		Object.entries(WORK_NAMES)
			.filter(([, row]) => row.in === "tree")
			.map(([name]) => name),
		"the names the list says are written in a tree's place",
	).toEqual([TREE_TAKEN]);
});

describe("the folder made again where a tree stood", () => {
	/** A tree taken from under an aged park, its folder made again. */
	async function leftWhereParked(name = "worktree-parked") {
		const live = await setUp();
		const tree = await landed(live.cut, name);
		await settle(tree);
		const mesh = meshShowing(tree, SWEEP_NUMBERS.parkedFolderDays + 1);
		const outcome = await live.sweep([], undefined, mesh.signs);
		const rows = join(live.state, "tree-taken.json");
		leaveFolders(outcome.taken, mesh.aged, { now: Date.now(), rows });
		return { ...live, tree, rows };
	}

	/** Put `folder` and what it holds two days back, as one left alone. */
	function leftAlone(folder: string): void {
		const then = new Date(Date.now() - 2 * STOPPED_REMOVAL_MS);
		for (const one of [join(folder, TREE_TAKEN), folder]) {
			utimesSync(one, then, then);
		}
	}

	it("is not finished as a removal that stopped part way while it is the sweep's own", async () => {
		// It is named as a cut tree and holds no `.git`, as a removal that
		// stopped leaves one, and a day untouched that pass would take it.
		const { state, tree, rows, sweep } = await leftWhereParked();
		leftAlone(tree);
		const paced = {
			treesDir: state,
			betweenIdleTakes: async () => {},
			busyAmong: async () => new Set<string>(),
		};

		const kept = await sweep([], undefined, {
			...paced,
			leftForParks: () => leftTrees(rows),
		});

		expect(
			kept.taken.map((one) => one.path),
			"taken while its row stands",
		).toEqual([]);
		expect(readdirSync(tree), "the folder and its file").toEqual([TREE_TAKEN]);

		// The same folder with no row is what that pass is for.
		const unowned = await sweep([], undefined, paced);

		expect(unowned.taken, "taken once nothing says it is the sweep's").toEqual([
			{ path: tree, why: "its removal stopped part way" },
		]);
	});

	/** A machine on which no park waits and nothing stands in any tree. */
	const quiet: LeftAsks = {
		waits: () => false,
		parkedIn: () => false,
		stoodIn: async () => new Set<string>(),
	};

	it("stands while a session parked there has yet to read its file, and goes once it has", async () => {
		const { tree, rows } = await leftWhereParked();
		const parkStands = { ...quiet, waits: () => true };

		expect(
			await takeAwayLeft(rows, parkStands),
			"with its park standing",
		).toEqual({ stand: 1, went: [] });

		// The session starts there and reads the file: its name is struck.
		expect(strikeReader(tree, PARKED)?.sessions, "whom it was for").toEqual([
			PARKED,
		]);
		expect(strikeReader(tree, PARKED), "read a second time").toBe(undefined);
		expect(
			await takeAwayLeft(rows, {
				...parkStands,
				stoodIn: async (trees) => new Set(trees),
			}),
			"while the session it woke stands in it",
		).toEqual({ stand: 1, went: [] });
		expect(
			await takeAwayLeft(rows, {
				...parkStands,
				stoodIn: async () => undefined,
			}),
			"on a machine that can't say who stands in it",
		).toEqual({ stand: 1, went: [] });
		expect(
			await takeAwayLeft(rows, parkStands),
			"once nothing stands in it",
		).toEqual({ stand: 0, went: [tree] });
		expect(existsSync(tree), "the folder").toBe(false);
		expect(leftTrees(rows), "its row").toEqual([]);
	});

	it("stands while the session it told is parked there again", async () => {
		// Told and parked again, its name is struck and it stands in no
		// process's folder, yet its next wake starts here all the same.
		const { tree, rows } = await leftWhereParked();
		strikeReader(tree, PARKED);
		const asked: string[][] = [];

		const tended = await takeAwayLeft(rows, {
			...quiet,
			parkedIn: (one) => one === tree,
			stoodIn: async (trees) => {
				asked.push([...trees]);
				return new Set<string>();
			},
		});

		expect(tended, "with a park standing in it again").toEqual({
			stand: 1,
			went: [],
		});
		expect(existsSync(tree), "the folder its wake starts in").toBe(true);
		expect(asked, "the machine asked who stands in a parked folder").toEqual(
			[],
		);
	});

	it("goes unread once its park has ended or its session's log is gone", async () => {
		const { tree, rows } = await leftWhereParked();

		expect(
			await takeAwayLeft(rows, quiet),
			"with no park left to wake there",
		).toEqual({ stand: 0, went: [tree] });
		expect(existsSync(tree), "the folder").toBe(false);
	});

	it("keeps what a hand put beside its file, and its row, so no later pass takes it", async () => {
		const { state, tree, rows, sweep } = await leftWhereParked();
		writeFileSync(join(tree, "notes.txt"), "mine\n");
		const madeAt = leftTrees(rows);

		expect(
			await takeAwayLeft(rows, quiet),
			"a folder holding somebody's file",
		).toEqual({ stand: 1, went: [] });
		expect(readdirSync(tree), "what stands there").toEqual(["notes.txt"]);
		expect(leftTrees(rows), "its row").toEqual(madeAt);

		// A day untouched, the pass that finishes stopped removals would
		// take a folder so named with no `.git`: the row keeps it.
		const then = new Date(Date.now() - 2 * STOPPED_REMOVAL_MS);
		for (const one of [join(tree, "notes.txt"), tree]) {
			utimesSync(one, then, then);
		}
		const later = await sweep([], undefined, {
			treesDir: state,
			betweenIdleTakes: async () => {},
			busyAmong: async () => new Set<string>(),
			leftForParks: () => leftTrees(rows),
		});

		expect(later.taken, "taken by a later run").toEqual([]);
		expect(readdirSync(tree), "the hand's file").toEqual(["notes.txt"]);
		expect(
			await takeAwayLeft(rows, quiet),
			"tended again, as every run tends it",
		).toEqual({ stand: 1, went: [] });
	});

	it("is cleared for a cut at the same path, which git then makes", async () => {
		const { main, tree } = await leftWhereParked();
		const left = leftAt(tree);

		expect(left, "what the sweep left there").toEqual({
			files: [join(tree, TREE_TAKEN)],
			folders: [],
		});
		expect(left && clearLeft(left), "whether it cleared").toBe(true);
		await git(main, "worktree", "add", "-q", tree, "worktree-parked");

		expect(existsSync(join(tree, ".git")), "the tree cut again").toBe(true);
		expect(existsSync(join(tree, TREE_TAKEN)), "the file").toBe(false);
	});

	it("is not the sweep's to clear where a hand's file stands in it", async () => {
		const { tree } = await leftWhereParked();
		mkdirSync(join(tree, "src"));
		writeFileSync(join(tree, "src", "draft.md"), "mine\n");

		expect(leftAt(tree), "a folder holding somebody's file").toBe(undefined);
		expect(readdirSync(tree).sort(), "what stands there").toEqual([
			TREE_TAKEN,
			"src",
		]);
	});

	it("lets its row go, touching nothing, once a tree is cut there again", async () => {
		const { main, tree, rows } = await leftWhereParked();
		const left = leftAt(tree);
		if (left !== undefined) clearLeft(left);
		await git(main, "worktree", "add", "-q", tree, "worktree-parked");

		expect(await takeAwayLeft(rows, quiet), "with a tree in its place").toEqual(
			{ stand: 0, went: [] },
		);
		expect(existsSync(join(tree, ".git")), "the tree cut there").toBe(true);
		expect(leftTrees(rows), "its row").toEqual([]);
	});
});
