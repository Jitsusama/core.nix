/**
 * Choosing which snapshots a live session pinned and left to judge, and
 * when to stop, against git's answers made up rather than a real
 * repository, so each case runs in milliseconds.
 */

import { describe, expect, it } from "vitest";
import type { HeldTree } from "../../../../lib/core/work/broker.ts";
import {
	eachIdleSnapshot,
	IDLE_HELD_MS,
	IDLE_TAKES_PER_SWEEP,
	type IdleChoice,
	idleSnapshots,
	namesNoHolder,
} from "../../../../lib/core/work/sweep-idle.ts";
import { GIT_REFUSED } from "../../../../lib/internal/sandbox/tree-git.ts";
import { RUNNING } from "../support/sweep-live.ts";

/** Past the idle window by a minute. */
const IDLE = IDLE_HELD_MS + 60_000;

/** An hour, in milliseconds. */
const HOUR = 60 * 60 * 1000;

/**
 * What git was asked by `args`, past the options before its command:
 * the tree, the settings and the locks it is told to leave. That each
 * read goes with the file monitor off is the live cases' to prove.
 */
function wordsTo(args: readonly string[]): string {
	let at = 0;
	while (args[at]?.startsWith("-")) {
		at += args[at] === "-C" || args[at] === "-c" ? 2 : 1;
	}
	return args.slice(at).join(" ");
}

/**
 * What git is made to answer of a snapshot clean at `commit`, by what
 * it is asked past its options, as {@link wordsTo} reads them.
 */
const cleanAt = (commit: string): Record<string, string> => ({
	"rev-parse HEAD": commit,
	"reflog --format=%H HEAD": commit,
	"rev-parse --absolute-git-dir": "/nowhere/.git",
	"status --porcelain=v1 --untracked-files=all": "",
});

/**
 * `count` snapshots at paths nothing stands at, each idle an hour longer
 * than the next and clean by what git is made to answer, with a choice
 * that records where git was asked, so choosing is seen without a disk.
 */
function idleFakes(count: number) {
	const commit = "a".repeat(40);
	const now = Date.now();
	const trees: HeldTree[] = Array.from({ length: count }, (_, at) => ({
		identity: { key: `snapshot-fake-${at}-${commit}`, shareable: true },
		path: `/nowhere/fake-${at}`,
		providerId: "git-worktree",
		owners: [RUNNING],
		usedAt: now - IDLE - at * HOUR,
	}));
	const answers = cleanAt(commit);
	const judgedIn = new Set<string>();
	const asked = new Map(trees.map((tree) => [tree.path, tree.usedAt]));
	const choice: IdleChoice = {
		exec: async (_command, args) => {
			const where = args[1];
			if (where !== undefined) judgedIn.add(where);
			return {
				code: 0,
				stdout: answers[wordsTo(args)] ?? "unasked",
				stderr: "",
			};
		},
		claims: [],
		now,
		askedAt: (path) => asked.get(path),
		busyAmong: async () => new Set(),
	};
	const oldestFirst = trees.map((tree) => tree.path).reverse();
	return { trees, choice, judgedIn, oldestFirst };
}

describe("a record naming no holder", () => {
	it("is one with no list of holders, an empty one, or one nothing in which is a holder", () => {
		const tree: HeldTree = {
			identity: { key: "snapshot-fake", shareable: true },
			path: "/nowhere/fake",
			providerId: "git-worktree",
		};
		// The memory counts as holders only entries that identify a
		// process, so one holding none of those is held for good by it.
		const malformed = JSON.parse('[{"pid":"4002"}]');

		expect({
			noList: namesNoHolder(tree),
			emptyList: namesNoHolder({ ...tree, owners: [] }),
			noneAHolder: namesNoHolder({ ...tree, owners: malformed }),
			aHolder: namesNoHolder({ ...tree, owners: [RUNNING] }),
		}).toEqual({
			noList: true,
			emptyList: true,
			noneAHolder: true,
			aHolder: false,
		});
	});
});

describe("choosing the snapshots to take", () => {
	it("chooses at most a sweep's takes, oldest first, none of them busy, though the busy are older", async () => {
		const commit = "a".repeat(40);
		const now = Date.now();
		// Paths nothing stands at, so only the asks date them: the busy
		// ones oldest, so a cap read before busy would hold only them.
		const snapshot = (name: string, ago: number): HeldTree => ({
			identity: { key: `snapshot-${name}-${commit}`, shareable: true },
			path: `/nowhere/${name}`,
			providerId: "git-worktree",
			owners: [RUNNING],
			usedAt: now - ago,
		});
		const count = IDLE_TAKES_PER_SWEEP + 1;
		const busy = Array.from({ length: count }, (_, at) =>
			snapshot(`busy-${at}`, IDLE + (count + at) * HOUR),
		);
		const free = Array.from({ length: count }, (_, at) =>
			snapshot(`free-${at}`, IDLE + at * HOUR),
		);
		const asked = new Map(
			[...busy, ...free].map((tree) => [tree.path, tree.usedAt]),
		);
		const answers = cleanAt(commit);

		const chosen = await idleSnapshots([...busy, ...free], {
			exec: async (_command, args) => ({
				code: 0,
				stdout: answers[wordsTo(args)] ?? "unasked",
				stderr: "",
			}),
			claims: [],
			now,
			askedAt: (path) => asked.get(path),
			busyAmong: async () => new Set(busy.map((tree) => tree.path)),
		});

		expect(
			chosen.map((one) => one.tree.path),
			"not the oldest free snapshots, up to a sweep's takes",
		).toEqual(
			free
				.slice(count - IDLE_TAKES_PER_SWEEP)
				.reverse()
				.map((tree) => tree.path),
		);
	});

	it("chooses past a host's share when its runner says, oldest first, saying how many its count left", async () => {
		const many = idleFakes(IDLE_TAKES_PER_SWEEP + 2);
		const left: number[] = [];

		const chosen = await idleSnapshots(many.trees, {
			...many.choice,
			most: IDLE_TAKES_PER_SWEEP + 1,
			left: (count) => left.push(count),
		});

		expect(chosen.map((one) => one.tree.path)).toEqual(
			many.oldestFirst.slice(0, IDLE_TAKES_PER_SWEEP + 1),
		);
		expect(left, "the one its count left").toEqual([1]);
	});

	it("judges no more once the run's moment passes during a take, below its floor", async () => {
		// A take may carry the run past its moment with no pause between, so
		// the moment is asked before each judgement, whatever the floor.
		const many = idleFakes(IDLE_TAKES_PER_SWEEP + 2);
		const left: number[] = [];
		let past = false;
		const chosen: string[] = [];

		for await (const one of eachIdleSnapshot(many.trees, {
			...many.choice,
			most: 200,
			spent: () => false,
			stopped: () => past,
			left: (count) => left.push(count),
		})) {
			chosen.push(one.tree.path);
			past = true;
		}

		expect(chosen, "the one taken before the moment").toEqual(
			many.oldestFirst.slice(0, 1),
		);
		expect([...many.judgedIn], "git asked only in that one").toEqual(
			many.oldestFirst.slice(0, 1),
		);
		expect(left, "every other, left for the next run").toEqual([
			IDLE_TAKES_PER_SWEEP + 1,
		]);
	});

	it("says nothing is left when its count stops it with only busy ones after", async () => {
		const many = idleFakes(4);
		const left: number[] = [];

		await idleSnapshots(many.trees, {
			...many.choice,
			most: 3,
			busyAmong: async () => new Set(many.oldestFirst.slice(-1)),
			left: (count) => left.push(count),
		});

		expect(left).toEqual([]);
	});

	it("stops judging when its time runs out partway past a host's share, leaving those seen busy out of what it left", async () => {
		const many = idleFakes(IDLE_TAKES_PER_SWEEP + 10);
		const busy = new Set(many.oldestFirst.slice(-2));
		const left: number[] = [];
		let asked = 0;

		const chosen = await idleSnapshots(many.trees, {
			...many.choice,
			most: 200,
			busyAmong: async () => busy,
			// Asked first once the share is given: spent at the fourth asking.
			spent: () => asked++ >= 3,
			left: (count) => left.push(count),
		});

		const judged = many.oldestFirst.slice(0, IDLE_TAKES_PER_SWEEP + 3);
		expect(chosen.map((one) => one.tree.path)).toEqual(judged);
		expect([...many.judgedIn], "git asked only in those chosen").toEqual(
			judged,
		);
		expect(left, "the seven after them, less the two seen busy").toEqual([5]);
	});

	it("judges no more past a host's share once its time is spent, saying how many it left", async () => {
		const many = idleFakes(IDLE_TAKES_PER_SWEEP + 2);
		const left: number[] = [];

		const chosen = await idleSnapshots(many.trees, {
			...many.choice,
			most: 200,
			spent: () => true,
			left: (count) => left.push(count),
		});

		const share = many.oldestFirst.slice(0, IDLE_TAKES_PER_SWEEP);
		expect(chosen.map((one) => one.tree.path)).toEqual(share);
		expect([...many.judgedIn], "git asked only in its share").toEqual(share);
		expect(left).toEqual([2]);
	});

	it("judges each only once the one before has been dealt with", async () => {
		const many = idleFakes(3);
		const judgedAtEach: number[] = [];

		for await (const _idle of eachIdleSnapshot(many.trees, many.choice)) {
			judgedAtEach.push(many.judgedIn.size);
		}

		expect(judgedAtEach).toEqual([1, 2, 3]);
	});

	it("tells which it passed over because pi's git was refused there, with the refusal's words, and no other", async () => {
		// A git that ran and failed, or answered another commit, is a tree
		// judged and kept; one pi wouldn't run judged nothing.
		const many = idleFakes(3);
		const [shut, failed, clean] = many.oldestFirst;
		const refused: { path: string; said: string }[] = [];

		const chosen = await idleSnapshots(many.trees, {
			...many.choice,
			exec: async (command, args) => {
				if (args[1] === shut) {
					return { code: GIT_REFUSED, stdout: "", stderr: "pi won't" };
				}
				if (args[1] === failed) return { code: 128, stdout: "", stderr: "" };
				return many.choice.exec(command, args);
			},
			refused: (tree, said) => refused.push({ path: tree.path, said }),
		});

		expect(chosen.map((one) => one.tree.path)).toEqual([clean]);
		expect(refused).toEqual([{ path: shut, said: "pi won't" }]);
	});

	it("keeps one whose record can't date its last ask, however old its own date", async () => {
		// A record filed under another name, or unreadable, says nothing
		// of when it was last asked for, so it reads as used now.
		const commit = "a".repeat(40);
		const now = Date.now();
		const snapshot = (name: string): HeldTree => ({
			identity: { key: `snapshot-${name}-${commit}`, shareable: true },
			path: `/nowhere/${name}`,
			providerId: "git-worktree",
			owners: [RUNNING],
			usedAt: now - IDLE - 10 * HOUR,
		});
		const dated = snapshot("dated");
		const undated = snapshot("undated");
		const answers = cleanAt(commit);

		const chosen = await idleSnapshots([undated, dated], {
			exec: async (_command, args) => ({
				code: 0,
				stdout: answers[wordsTo(args)] ?? "unasked",
				stderr: "",
			}),
			claims: [],
			now,
			askedAt: (path) => (path === dated.path ? dated.usedAt : undefined),
			busyAmong: async () => new Set(),
		});

		expect(
			chosen.map((one) => one.tree.path),
			"an undated snapshot was chosen, or the dated one beside it wasn't",
		).toEqual([dated.path]);
	});
});
