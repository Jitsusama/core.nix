/**
 * A leaving carry's trees packed several at a time
 * (lib/internal/carry/trees-packed.ts): which go together, the order
 * their answers keep, and where a carry asked to stop at a refusal
 * stops. Then through real git: two trees of a room's shared trees
 * are packed while each other is, and read so for what a session is
 * told stays (lib/internal/carry/stays-unsaid.ts), and the same two
 * off a room one after the other.
 */

import { realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { whatStaysUnsaid } from "../../../../lib/internal/carry/stays-unsaid.ts";
import {
	PACKED_AT_ONCE,
	packedInOrder,
	packsTogether,
} from "../../../../lib/internal/carry/trees-packed.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAhead,
	exec,
	folder,
	removeAll,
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
function packing(names: readonly string[], together: boolean, endsAt?: string) {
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

	it("go together only in a room's shared trees, however the path is spelled", async () => {
		const room = await roomOf(made, await bareOrigin(made));
		const led = join(room.trees, "app", "src");
		const linked = fromHome(room, led);
		const elsewhere = join(room.home, "app");
		const onRoom = [led, linked, elsewhere].filter((path) =>
			packsTogether(path, room),
		);
		expect(onRoom).toEqual([led, linked]);
		const offRoom = [led, linked, elsewhere].filter((path) =>
			packsTogether(path, undefined),
		);
		expect(offRoom).toEqual([]);
	});
});

/** The tree a git's words name with `-C`, at its real path. */
function treeOf(args: readonly string[]): string | undefined {
	const at = args.indexOf("-C");
	const named = at === -1 ? undefined : args[at + 1];
	if (named === undefined) return undefined;
	try {
		return realpathSync(named);
	} catch {
		return named;
	}
}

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
		const tree = treeOf(args);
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
