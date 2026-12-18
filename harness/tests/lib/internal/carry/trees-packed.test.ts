/**
 * A leaving carry's trees packed several at a time
 * (lib/internal/carry/trees-packed.ts): which go together, the order
 * their answers keep, and where a carry asked to stop at a refusal
 * stops. Then through real git: two trees of a room's shared trees
 * are packed while each other is, and the same two off a room one
 * after the other.
 */

import { realpathSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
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
 * Packings of `names`, each ended by the test: which began, in the
 * order they did, and what the whole answers once every one has ended.
 */
function packing(
	names: readonly string[],
	together: boolean,
	stopsAt?: string,
) {
	const began: string[] = [];
	const ends = new Map<string, () => void>();
	const done = packedInOrder(
		names,
		() => together,
		(name) => {
			began.push(name);
			return new Promise<string>((resolve) => {
				ends.set(name, () => resolve(name));
			});
		},
		(name) => name !== stopsAt,
	);
	const end = async (name: string) => {
		ends.get(name)?.();
		await settled();
	};
	return { began, done, end };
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
		expect(began).toHaveLength(8);
		for (const name of names) await end(name);
		expect(await done).toEqual(names);
	});

	it("end at the first that says to stop, leaving out one already going", async () => {
		const { began, done, end } = packing(["a", "b", "c"], true, "a");
		await settled();
		await end("b");
		await end("a");
		await end("c");
		expect(began).toEqual(["a", "b", "c"]);
		expect(await done).toEqual(["a"]);
	});

	it("start none after the one that says to stop", async () => {
		const { began, done, end } = packing(["a", "b"], false, "a");
		await settled();
		await end("a");
		expect(await done).toEqual(["a"]);
		expect(began).toEqual(["a"]);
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
 * Two trees of one origin in a room's shared trees, each ahead of it,
 * carried away from the room or from a machine that is none, through
 * an exec that notes which tree each git names and holds the first
 * tree's first git until one naming the second is asked, or until
 * `patience` milliseconds pass.
 */
async function twoTrees(onRoom: boolean, patience: number) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const first = await cloneAhead(origin, join(room.trees, "a", "src"), "a");
	const second = await cloneAhead(origin, join(room.trees, "b", "src"), "b");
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
	const away = await carryAway({
		exec: through,
		into: join(folder(made, "scratch"), QUEST, "handover", "room"),
		home: room.home,
		quest: QUEST,
		session: { id: SESSION, cwd: first },
		trees: [first, second],
		...(onRoom ? { room } : {}),
	});
	return { away, named, first, second, room };
}

describe("two trees carried away through real git", () => {
	it("are packed while each other is, from a room's shared trees", async () => {
		const { away, named, first, second, room } = await twoTrees(true, 10_000);
		expect(away.trees.map((one) => [one.kind, one.path])).toEqual([
			["carried", fromHome(room, first)],
			["carried", fromHome(room, second)],
		]);
		// The second's git was asked while the first's first was held.
		expect(named.indexOf("b")).toBeLessThan(named.lastIndexOf("a"));
		expect(named.slice(0, 2)).toEqual(["a", "b"]);
	});

	it("are packed one after the other off a room", async () => {
		const { away, named } = await twoTrees(false, 200);
		expect(away.trees.map((one) => one.kind)).toEqual(["carried", "carried"]);
		expect(named.indexOf("b")).toBeGreaterThan(named.lastIndexOf("a"));
	});
});
