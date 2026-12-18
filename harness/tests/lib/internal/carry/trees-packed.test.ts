/**
 * A leaving carry's trees packed several at a time
 * (lib/internal/carry/trees-packed.ts): which go together, the order
 * their answers keep, and where a carry asked to stop at a refusal
 * stops. Then through real git: two trees of a room's shared trees
 * are packed while each other is, and read so for what a session is
 * told stays (lib/internal/carry/stays-unsaid.ts), and the same two
 * off a room one after the other.
 */

import { mkdirSync, truncateSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { whatStaysUnsaid } from "../../../../lib/internal/carry/stays-unsaid.ts";
import {
	PACKED_AT_ONCE,
	packedAtOnce,
	packedInOrder,
} from "../../../../lib/internal/carry/trees-packed.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAhead,
	exec,
	folder,
	removeAll,
	treeNamed,
} from "./support/machines.ts";
import { fromHome, roomOf } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Resolves once everything the last end set off has run. */
function settled(): Promise<void> {
	return new Promise((resolve) => setImmediate(resolve));
}

/**
 * Packings of `names`, each ended or failed by the test: which began,
 * in the order they did, how far the whole has got, and what it
 * answers once every one has ended. The one `endsAt` names ends the
 * carry.
 */
function packing(
	names: readonly string[],
	together: boolean,
	endsAt?: string,
	most?: number,
) {
	const began: string[] = [];
	const held = new Map<string, { end(): void; fail(): void }>();
	const done = packedInOrder(
		names,
		() => together,
		(name) => {
			began.push(name);
			return new Promise<string>((resolve, reject) => {
				held.set(name, {
					end: () => resolve(name),
					fail: () => reject(new Error(`${name} threw`)),
				});
			});
		},
		(name) => name === endsAt,
		most,
	);
	const state = { is: "going" };
	done.then(
		() => {
			state.is = "answered";
		},
		() => {
			state.is = "threw";
		},
	);
	const end = async (name: string) => {
		held.get(name)?.end();
		await settled();
	};
	const fail = async (name: string) => {
		held.get(name)?.fail();
		await settled();
	};
	return { began, done, end, fail, state };
}

describe("a leaving carry's trees, packed", () => {
	it("go together where they may, and answer in the order given", async () => {
		const { began, done, end } = packing(["a", "b", "c"], true);
		await settled();
		expect(began).toEqual(["a", "b", "c"]);
		await end("c");
		await end("a");
		await end("b");
		expect(await done).toEqual(["a", "b", "c"]);
	});

	it("go one after another where they may not", async () => {
		const { began, done, end } = packing(["a", "b"], false);
		await settled();
		expect(began).toEqual(["a"]);
		await end("a");
		expect(began).toEqual(["a", "b"]);
		await end("b");
		expect(await done).toEqual(["a", "b"]);
	});

	it("are no more than eight at a time", async () => {
		const names = Array.from({ length: 10 }, (_, index) => `t${index}`);
		const { began, done, end } = packing(names, true);
		await settled();
		expect(began).toEqual(names.slice(0, PACKED_AT_ONCE));
		for (const name of names) await end(name);
		expect(await done).toEqual(names);
	});

	it("are as many at a time as their carry says, where it says", async () => {
		const names = Array.from({ length: 14 }, (_, index) => `t${index}`);
		const { began, done, end } = packing(names, true, undefined, 12);
		await settled();
		expect(began).toEqual(names.slice(0, 12));
		for (const name of names) await end(name);
		expect(await done).toEqual(names);
	});

	it("end at the first that ends the carry, once every one going has ended", async () => {
		const { began, done, end, state } = packing(["a", "b", "c"], true, "a");
		await settled();
		await end("b");
		await end("a");
		// One still going may write beside what the carry is about to clear.
		expect(state.is).toBe("going");
		await end("c");
		expect(began).toEqual(["a", "b", "c"]);
		expect(await done).toEqual(["a"]);
	});

	it("start none once any has ended the carry, heard yet or not", async () => {
		const names = Array.from({ length: 10 }, (_, index) => `t${index}`);
		const { began, done, end } = packing(names, true, "t2");
		await settled();
		// The third ends it while the first two, given before it, still go.
		await end("t2");
		for (const name of names) await end(name);
		expect(await done).toEqual(["t0", "t1", "t2"]);
		expect(began).toEqual(names.slice(0, PACKED_AT_ONCE));
	});

	it("start none after the one that ends the carry, one after another", async () => {
		const { began, done, end } = packing(["a", "b"], false, "a");
		await settled();
		await end("a");
		expect(await done).toEqual(["a"]);
		expect(began).toEqual(["a"]);
	});

	it("leave out a throw from a tree given after the one that ends the carry", async () => {
		const { done, end, fail } = packing(["a", "b", "c"], true, "a");
		await settled();
		await fail("b");
		await end("a");
		await fail("c");
		expect(await done).toEqual(["a"]);
	});

	it("throw as the first tree to throw did, once every one going has ended", async () => {
		const { done, end, fail, state } = packing(["a", "b", "c"], true, "c");
		await settled();
		await end("c");
		await fail("b");
		expect(state.is).toBe("going");
		await end("a");
		await expect(done).rejects.toThrow("b threw");
	});
});

/** A megabyte, in bytes. */
const MB = 1024 * 1024;

/**
 * `count` folders that each read as a tree whose index is `bytes`
 * long: a file of that length that takes no room on the disk. One
 * of `linked` is a worktree, its index in the folder its `.git` file
 * names.
 */
function treesWithIndex(count: number, bytes: number, linked = false) {
	const under = folder(made, "indexed");
	return Array.from({ length: count }, (_, at) => {
		const tree = join(under, `tree-${at}`);
		const git = linked
			? join(under, "worktrees", `tree-${at}`)
			: join(tree, ".git");
		mkdirSync(tree, { recursive: true });
		mkdirSync(git, { recursive: true });
		if (linked) writeFileSync(join(tree, ".git"), `gitdir: ${git}\n`);
		writeFileSync(join(git, "index"), "");
		truncateSync(join(git, "index"), bytes);
		return tree;
	});
}

describe("how many of a carry's trees are packed together", () => {
	// Twenty of 2.7 MB left a room of 48 cores on 18 December, in line.
	it("is half the machine's cores where each tree's index is small, a worktree's too", () => {
		const trees = [
			...treesWithIndex(10, 3 * MB),
			...treesWithIndex(10, 3 * MB, true),
		];

		expect(packedAtOnce(trees, 48)).toBe(24);
		expect(packedAtOnce(trees, 96)).toBe(48);
	});

	it("is never fewer than eight, on a machine of few cores", () => {
		const trees = treesWithIndex(2, 3 * MB);

		expect(packedAtOnce(trees, 4)).toBe(PACKED_AT_ONCE);
	});

	it("is eight where one tree's index is whole, and as many as hold what eight whole ones do between", () => {
		const small = treesWithIndex(20, 3 * MB);
		const [whole] = treesWithIndex(1, 660 * MB, true);
		const [half] = treesWithIndex(1, 330 * MB);

		expect(packedAtOnce([...small, whole ?? ""], 48)).toBe(PACKED_AT_ONCE);
		expect(packedAtOnce([...small, half ?? ""], 48)).toBe(16);
	});

	it("is eight where a standing tree's index can't be read, which counts as a whole one", () => {
		const unread = join(folder(made, "unread"), "tree");
		mkdirSync(unread, { recursive: true });
		const trees = [...treesWithIndex(3, 3 * MB), unread];

		expect(packedAtOnce(trees, 48)).toBe(PACKED_AT_ONCE);
	});

	// A carry skips a tree that is gone and copies nothing of it.
	it("counts nothing for a tree that is gone", () => {
		const trees = [
			...treesWithIndex(3, 3 * MB),
			join(folder(made, "gone"), "tree"),
		];

		expect(packedAtOnce(trees, 48)).toBe(24);
	});

	// Each git of such a tree reads the shared index whole beside its own.
	it("counts the index a tree shares where its own is split", () => {
		const [split] = treesWithIndex(1, 3 * MB);
		const shared = join(split ?? "", ".git", `sharedindex.${"0".repeat(40)}`);
		writeFileSync(shared, "");
		truncateSync(shared, 327 * MB);

		expect(packedAtOnce([split ?? ""], 48)).toBe(16);
	});
});

/**
 * Two trees of one origin in a room's shared trees, each ahead of it
 * and holding a file git ignores, and an exec that notes which tree
 * each git names and holds the first tree's first git until one
 * naming the second is asked, or until `patience` milliseconds pass;
 * with none it holds nothing.
 */
async function twoTrees(patience: number) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const first = await cloneAhead(origin, join(room.trees, "a", "src"), "a");
	const second = await cloneAhead(origin, join(room.trees, "b", "src"), "b");
	for (const tree of [first, second]) {
		writeFileSync(join(tree, ".git", "info", "exclude"), "*.log\n");
		writeFileSync(join(tree, "kept.log"), "a build's output\n");
	}
	const named: string[] = [];
	let secondAsked: () => void = () => {};
	const asked = new Promise<void>((resolve) => {
		secondAsked = resolve;
	});
	let held = false;
	const through: Exec = async (command, args) => {
		const tree = treeNamed(args);
		if (tree !== undefined) named.push(tree === first ? "a" : "b");
		if (tree === second) secondAsked();
		if (tree === first && !held) {
			held = true;
			await Promise.race([
				asked,
				new Promise((resolve) => setTimeout(resolve, patience)),
			]);
		}
		return exec(command, args);
	};
	return { through, named, first, second, room };
}

/** The two trees carried away through `two`'s exec, from its room or from none. */
async function carried(
	two: Awaited<ReturnType<typeof twoTrees>>,
	onRoom: boolean,
) {
	const { through, first, second, room } = two;
	return carryAway({
		exec: through,
		into: join(folder(made, "scratch"), QUEST, "handover", "room"),
		home: room.home,
		quest: QUEST,
		session: { id: SESSION, cwd: first },
		trees: [first, second],
		...(onRoom ? { room } : {}),
	});
}

/** What a session is told the two trees leave, read through `two`'s exec. */
async function stays(
	two: Awaited<ReturnType<typeof twoTrees>>,
	onRoom: boolean,
) {
	const { through, first, second, room } = two;
	const said = await whatStaysUnsaid({
		exec: through,
		trees: [first, second],
		...(onRoom ? { room } : {}),
		to: "skiff",
		here: "a-room",
		folder: first,
		loose: async () => 0,
	});
	return (said ?? "").split("\n").filter((line) => line.includes("kept.log"));
}

describe("two trees carried away through real git", () => {
	it("are packed while each other is, from a room's shared trees", async () => {
		const two = await twoTrees(2_000);
		const away = await carried(two, true);
		expect(away.trees.map((one) => [one.kind, one.path])).toEqual([
			["carried", fromHome(two.room, two.first)],
			["carried", fromHome(two.room, two.second)],
		]);
		// The second's git was asked while the first's first was held.
		expect(two.named.slice(0, 2)).toEqual(["a", "b"]);
	});

	it("are packed one after the other off a room", async () => {
		const two = await twoTrees(0);
		const away = await carried(two, false);
		expect(away.trees.map((one) => one.kind)).toEqual(["carried", "carried"]);
		expect(two.named.indexOf("b")).toBeGreaterThan(two.named.lastIndexOf("a"));
	});

	it("are read for what stays while each other is, from a room's shared trees", async () => {
		const two = await twoTrees(2_000);
		expect(await stays(two, true)).toEqual([
			`- ${two.first}: 1 path git ignores: "kept.log"`,
			`- ${two.second}: 1 path git ignores: "kept.log"`,
		]);
		expect(two.named.slice(0, 2)).toEqual(["a", "b"]);
	});

	it("are read for what stays one after the other off a room", async () => {
		const two = await twoTrees(0);
		expect(await stays(two, false)).toHaveLength(2);
		expect(two.named.indexOf("b")).toBeGreaterThan(two.named.lastIndexOf("a"));
	});
});
