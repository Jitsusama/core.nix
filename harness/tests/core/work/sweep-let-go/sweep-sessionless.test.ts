/**
 * A snapshot only hyphae with no living session claim goes by the idle
 * rules, out of a real repository.
 *
 * A hypha lists every snapshot a session of its cut, and its claim kept
 * each from the idle rules for as long as the hypha stayed unsealed,
 * whether or not any session still worked on it: on 16 December one
 * benched hypha's list named 75 that stood on a Mac. So a holder
 * names, beside the trees it holds until spent, those whose hyphae have
 * had no living session for a week, and a snapshot among them is judged
 * as one nobody claims: taken once it is clean at its pin and unused,
 * kept by every rule that keeps any other.
 */

import {
	existsSync,
	mkdirSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { HeldTree } from "../../../../lib/core/work/broker.ts";
import type {
	SweepClaims,
	SweepOutcome,
} from "../../../../lib/core/work/sweep.ts";
import { sweepEndedTrees } from "../../../../lib/core/work/sweep.ts";
import { IDLE_HELD_MS } from "../../../../lib/core/work/sweep-idle.ts";
import {
	staysForIgnored,
	stillLetGo,
} from "../../../../lib/core/work/sweep-let-go.ts";
import { sweepLine } from "../../../../lib/core/work/sweep-line.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	HOUR,
	IDLE as IDLE_DAY,
	leaveAlone,
	OPEN_SESSION,
	pushedAndLeft,
	type Setup,
	sweepWhileOpen,
	untouchedFor,
} from "../support/idle-worktree.ts";
import {
	disposeAll,
	elsewhere,
	exec,
	machine,
	machineWithUs,
	pinnedWhereNoRefHolds,
	RUNNING,
	settleWork,
	setUp,
} from "../support/sweep-live.ts";

afterEach(disposeAll);

/** Past a snapshot's idle window by a minute. */
const IDLE = IDLE_HELD_MS + 60_000;

/** What the line of a snapshot taken by this rule ends with. */
const SESSIONLESS =
	", and the hyphae that list it have had no living session for 7 days";

/**
 * A snapshot at a commit no ref holds, as a pull request's head fetched
 * by its sha is, held by a session still open and left alone `ago`.
 */
async function leftAlone(
	setup: Setup,
	name: string,
	ago: number = IDLE,
): Promise<{ tree: string; commit: string }> {
	const tree = join(setup.state, name);
	const commit = await pinnedWhereNoRefHolds(setup.main, setup.memory, tree, [
		RUNNING,
	]);
	await leaveAlone(setup, tree, ago);
	return { tree, commit };
}

/** What a holder answers that claims `trees` and lets `pinned` of them go. */
function claiming(
	trees: readonly string[],
	pinned: readonly string[],
): SweepClaims {
	return { held: [], untilSpent: trees, idleMayTakePinned: pinned };
}

describe("a snapshot only hyphae with no living session claim", () => {
	it("goes once it is clean and unused, the line saying why and its pin whole", async () => {
		const setup = await setUp();
		const { tree, commit } = await leftAlone(setup, "left");

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming([tree], [tree]),
		});

		expect(outcome.taken).toEqual([
			{
				path: tree,
				sessions: [OPEN_SESSION],
				commit,
				why: `unused for 4 h while its session stayed open${SESSIONLESS}`,
			},
		]);
		expect(commit, "the pin is said whole").toHaveLength(40);
		expect(existsSync(tree), `${tree} stands`).toBe(false);
		expect(outcome.idleClaimed, "a claim kept none").toBeUndefined();
	});

	it("stays while a hypha with a living session claims it too, and is counted on the line", async () => {
		const setup = await setUp();
		const { tree } = await leftAlone(setup, "wanted");
		const free = await leftAlone(setup, "free", IDLE + HOUR);

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming([tree, free.tree], [free.tree]),
		});

		expect(outcome.taken.map((one) => one.path)).toEqual([free.tree]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
		expect(outcome.idleClaimed).toBe(1);
		expect(sweepLine(outcome, { end: "ran", ms: 1000 })).toContain(
			"left 1 idle snapshot a claim keeps",
		);
	});

	it("stays with a file git doesn't know, a change, or a commit made there and left", async () => {
		const setup = await setUp();
		const untracked = await leftAlone(setup, "untracked");
		writeFileSync(join(untracked.tree, "notes.txt"), "found only here\n");
		const changed = await leftAlone(setup, "changed");
		writeFileSync(join(changed.tree, ".gitignore"), "another line\n");
		const committed = await leftAlone(setup, "committed");
		await git(
			committed.tree,
			"commit",
			"-q",
			"--allow-empty",
			"-m",
			"made here",
		);
		await git(committed.tree, "checkout", "-q", committed.commit);
		const trees = [untracked.tree, changed.tree, committed.tree];
		for (const tree of trees) await untouchedFor(tree, IDLE);

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming(trees, trees),
		});

		expect(outcome.taken).toEqual([]);
		for (const tree of trees) {
			expect(existsSync(tree), `${tree} went`).toBe(true);
		}
	});

	it("stays with a file git ignores or an edit marked hidden from the status, and goes with only what a build makes again", async () => {
		const setup = await setUp();
		writeFileSync(join(setup.main, ".git", "info", "exclude"), "*.env\n");
		const secret = await leftAlone(setup, "secret");
		writeFileSync(join(secret.tree, "local.env"), "found only here\n");
		const hidden = await leftAlone(setup, "hidden");
		await git(hidden.tree, "update-index", "--skip-worktree", ".gitignore");
		writeFileSync(join(hidden.tree, ".gitignore"), "an edit git passes over\n");
		const built = await leftAlone(setup, "built");
		mkdirSync(join(built.tree, "target"));
		writeFileSync(join(built.tree, "target", "out.o"), "made again\n");
		const trees = [secret.tree, hidden.tree, built.tree];
		for (const tree of trees) await untouchedFor(tree, IDLE);

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming(trees, trees),
		});

		expect(outcome.taken.map((one) => one.path)).toEqual([built.tree]);
		expect(existsSync(join(secret.tree, "local.env")), "the file").toBe(true);
		expect(existsSync(hidden.tree), `${hidden.tree} went`).toBe(true);
	});

	it("stays where git won't say what it ignores or hides, and is asked nothing where its claim stands", async () => {
		const tree = { path: "/trees/let-go" } as HeldTree;
		const asked: string[] = [];
		const stays = (fails: string, letGo = true) =>
			staysForIgnored(
				async (_command, args) => {
					asked.push(args.join(" "));
					const failed = args.includes(fails);
					return { code: failed ? 128 : 0, stdout: "", stderr: "" };
				},
				() => (letGo ? ", let go" : ""),
			)(tree);

		expect(await stays("status"), "a status that fails").toBe(true);
		expect(await stays("ls-files"), "a listing that fails").toBe(true);
		expect(await stays("neither"), "one git reads clean").toBe(false);
		const before = asked.length;
		expect(await stays("status", false), "one its claim keeps").toBe(false);
		expect(asked, "and git is not asked").toHaveLength(before);
	});

	it("stays where its holders couldn't read every claim", async () => {
		const setup = await setUp();
		const { tree } = await leftAlone(setup, "half-read");

		const outcome = await sweepWhileOpen(setup, {
			claims: {
				...claiming([tree], [tree]),
				unread: "a store of hyphae is unread by this session",
			},
		});

		expect(outcome.taken).toEqual([]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
	});

	it("stays where asking its holders again fails, and the run says so", async () => {
		const setup = await setUp();
		const { tree } = await leftAlone(setup, "unanswered");
		let asks = 0;

		const outcome = await sweepWhileOpen(setup, {
			claims: () => {
				asks += 1;
				if (asks > 1) throw new Error("the bus is down");
				return claiming([tree], [tree]);
			},
		});

		expect(outcome.taken).toEqual([]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
		expect(outcome.idleLetGoNone).toBe(
			"asking the holders again failed: the bus is down",
		);
	});

	it("stays while it was used within the idle window, or a process works in it", async () => {
		const setup = await setUp();
		const used = await leftAlone(setup, "used", IDLE_HELD_MS - HOUR);
		const stoodIn = await leftAlone(setup, "stood-in");

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming([used.tree, stoodIn.tree], [used.tree, stoodIn.tree]),
			busyAmong: async () => new Set([stoodIn.tree]),
		});

		expect(outcome.taken).toEqual([]);
		expect(existsSync(used.tree), `${used.tree} went`).toBe(true);
		expect(existsSync(stoodIn.tree), `${stoodIn.tree} went`).toBe(true);
	});

	it("stays once its holders, asked again before the idle phase, let it go no more", async () => {
		const setup = await setUp();
		const { tree } = await leftAlone(setup, "taken-up");
		let asks = 0;

		const outcome = await sweepWhileOpen(setup, {
			// A session came to the hypha between the run's start and its
			// idle phase.
			claims: () => {
				asks += 1;
				return claiming([tree], asks === 1 ? [tree] : []);
			},
		});

		expect(asks, "the holders were asked again").toBe(2);
		expect(outcome.taken).toEqual([]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
		expect(outcome.idleLetGoNone).toBe(
			"asked again, the holders let none of them go",
		);
	});

	it("keeps its claim whole once its session ended: its work is not put aside", async () => {
		const setup = await setUp();
		const tree = join(setup.state, "ended");
		await pinnedWhereNoRefHolds(setup.main, setup.memory, tree);
		writeFileSync(join(tree, "notes.txt"), "found only here\n");
		await settleWork(tree, "notes.txt");

		const outcome = await sweepEndedTrees({
			exec,
			memory: setup.memory,
			claims: {
				...claiming([tree], [tree]),
				claimedBy: new Map([[tree, ["QEST-20261101-AAAAAA"]]]),
			},
			lockPath: setup.lockPath,
			facts: machine,
			liveSessions: async () => new Set<string>(),
			// Only a runner that paces its removals puts work aside.
			betweenIdleTakes: async () => {},
		});

		expect(outcome.taken).toEqual([]);
		expect(existsSync(join(tree, "notes.txt")), "its file").toBe(true);
		expect(outcome.kept.map((one) => one.path)).toEqual([tree]);
	});

	it("lets no worktree on a branch go, which only what its holder lets idle rules take does", async () => {
		const setup = await setUp();
		const { tree } = await pushedAndLeft(setup, "feature", IDLE_DAY);

		const outcome = await sweepWhileOpen(setup, {
			claims: claiming([tree], [tree]),
		});

		expect(outcome.taken).toEqual([]);
		expect(existsSync(tree), `${tree} went`).toBe(true);
	});
});

describe("what holders still let go, asked again as the idle phase begins", () => {
	const first = {
		trees: new Set(["/trees/worktree"]),
		pinned: new Set(["/trees/snapshot"]),
	};

	/** What the run says once the holders answer `again`. */
	async function saidOnce(again: SweepClaims): Promise<string | undefined> {
		const outcome = { taken: [], refused: [] } as unknown as SweepOutcome;
		await stillLetGo(
			async () => again,
			async () => again,
			["/trees/worktree", "/trees/snapshot"],
			first,
			outcome,
		);
		return outcome.idleLetGoNone;
	}

	it("is said for each kind that came to none, though the other still stands", async () => {
		const both = { held: [], untilSpent: [] };
		const worktree = { idleMayTake: ["/trees/worktree"] };
		const snapshot = { idleMayTakePinned: ["/trees/snapshot"] };

		expect(await saidOnce({ ...both, ...worktree, ...snapshot })).toBe(
			undefined,
		);
		expect(await saidOnce({ ...both, ...snapshot })).toBe(
			"asked again, the holders let no worktree go",
		);
		expect(await saidOnce({ ...both, ...worktree })).toBe(
			"asked again, the holders let no snapshot go",
		);
		expect(await saidOnce(both)).toBe(
			"asked again, the holders let none of them go",
		);
	});
});

describe("a provider's snapshot only hyphae with no living session claim", () => {
	const DAY = 24 * HOUR;
	const COMMIT = "a".repeat(40);

	/**
	 * A snapshot another provider cut that a session still running holds,
	 * last asked for two days back, its folder ten.
	 */
	function held(setup: Setup, name: string): string {
		const key = `snapshot-world-${name}-${COMMIT}`;
		const path = setup.elsewhereTree(key, {
			shareable: true,
			owners: [RUNNING],
		});
		const record = setup.memory.recall().find((one) => one.path === path);
		if (record === undefined) throw new Error("no record of the snapshot");
		setup.memory.remember({ ...record, sessions: ["its-session"] });
		const long = new Date(Date.now() - 10 * DAY);
		for (const one of [join(path, "src", "file"), join(path, "src"), path]) {
			utimesSync(one, long, long);
		}
		const asked = new Date(Date.now() - 2 * DAY);
		const file = join(dirname(setup.lockPath), "cut", `${key}.json`);
		utimesSync(file, asked, asked);
		return path;
	}

	it("goes through its provider, saying why, while one a living hypha claims stays and is counted", async () => {
		const setup = await setUp();
		const free = held(setup, "free");
		const wanted = held(setup, "wanted");
		const released: string[] = [];

		const outcome = await sweepEndedTrees({
			exec,
			memory: setup.memory,
			claims: claiming([free, wanted], [free]),
			lockPath: setup.lockPath,
			facts: machineWithUs,
			busyAmong: async () => new Set(),
			providers: () => [
				elsewhere(undefined, async (tree) => {
					released.push(tree.path);
					rmSync(tree.path, { recursive: true, force: true });
				}),
			],
		});

		expect(released).toEqual([free]);
		expect(outcome.taken).toEqual([
			{
				path: free,
				sessions: ["its-session"],
				commit: COMMIT,
				why: `unasked for 48 h while its session stayed open${SESSIONLESS}`,
			},
		]);
		expect(existsSync(wanted), `${wanted} went`).toBe(true);
		expect(outcome.idleClaimed).toBe(1);
	});
});
