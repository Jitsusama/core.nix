/**
 * A carry leaving a cloud room that hands each of its trees to a
 * hand of its own (lib/internal/carry/tree-hand.ts), through real
 * git: which trees go to one, what a hand is given, and how a hand
 * that fails reads. The hand here packs in this process, as the one
 * a carry starts does in its own
 * (tests/lib/internal/carry/tree-hand.process.test.ts runs that one).
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	packedAsGiven,
	treeHands,
} from "../../../../lib/internal/carry/tree-hand.ts";
import {
	HANDS_FROM,
	type HandGiven,
	type TreeHand,
} from "../../../../lib/internal/carry/trees-packed.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
	worktreesOf,
} from "./support/machines.ts";
import { roomOf, TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A room and `count` worktrees of one checkout where the work tool cuts trees. */
async function worktreesOnRoom(count: number) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const checkout = await cloneAt(origin, join(room.home, "src", "origin"));
	const cut = await worktreesOf(checkout, join(room.home, TREES), count);
	return { room, ...cut };
}

/** A hand that packs here, and what each was given, in the order asked. */
function handsHere(packs: TreeHand = (given) => packedAsGiven(exec, given)) {
	const given: HandGiven[] = [];
	const hands: TreeHand = (one) => {
		given.push(one);
		return packs(one);
	};
	return { hands, given };
}

/** Carries `trees` away from `room` as one session's, by `hands` where given. */
function carried(
	room: Awaited<ReturnType<typeof roomOf>> | undefined,
	home: string,
	trees: readonly string[],
	hands: TreeHand | undefined,
	pinned: readonly string[] = [],
) {
	const into = join(folder(made, "scratch"), QUEST, "handover", "room");
	return carryAway({
		exec,
		into,
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: trees[0] ?? home },
		trees,
		room,
		hands,
		pinned,
	}).then((away) => ({ away, into }));
}

describe("a carry leaving a room with a hand for each tree", () => {
	it("hands each of four trees to one, given the tree and what its own packing is given", async () => {
		const { room, trees, heads } = await worktreesOnRoom(HANDS_FROM);
		const { hands, given } = handsHere();

		const { away } = await carried(room, room.home, trees, hands);

		expect(given.map((one) => one.path).sort(), "the trees handed").toEqual(
			[...trees].sort(),
		);
		const [first] = given;
		expect(
			Object.keys(first ?? {}).sort(),
			"what a hand is given, and nothing more",
		).toEqual(["home", "into", "owner", "path", "room"]);
		expect([first?.home, first?.owner, first?.room]).toEqual([
			room.home,
			SESSION,
			room,
		]);
		expect(
			away.trees.map((one) => [one.kind, one.path]),
			"each carried, in the order given",
		).toEqual(trees.map((tree) => ["carried", tree]));
		expect(away.handover.trees.map((tree) => tree.head)).toEqual(heads);
	}, 60_000);

	it("packs three itself, a hand taking longer to start than they take", async () => {
		const { room, trees } = await worktreesOnRoom(HANDS_FROM - 1);
		const { hands, given } = handsHere();

		const { away } = await carried(room, room.home, trees, hands);

		expect(given, "trees handed").toEqual([]);
		expect(away.trees.map((one) => one.kind)).toEqual(
			trees.map(() => "carried"),
		);
	}, 60_000);

	it("packs each itself off a room, and a pinned snapshot on one", async () => {
		const { room, trees } = await worktreesOnRoom(HANDS_FROM + 1);
		const off = handsHere();
		const on = handsHere();
		const [pinned, ...plain] = trees;

		await carried(undefined, room.home, trees, off.hands);
		await carried(room, room.home, trees, on.hands, [pinned ?? ""]);

		expect(off.given, "trees handed off a room").toEqual([]);
		expect(
			on.given.map((one) => one.path).sort(),
			"trees handed on a room",
		).toEqual([...plain].sort());
	}, 60_000);

	it("leaves a tree its hand refused here alone, and carries every other", async () => {
		const { room, trees } = await worktreesOnRoom(HANDS_FROM);
		const refusedTree = trees[1] ?? "";
		const { hands } = handsHere((given) =>
			given.path === refusedTree
				? Promise.resolve({
						kind: "refused",
						path: given.path,
						why: "its hand died",
					})
				: packedAsGiven(exec, given),
		);

		const { away } = await carried(room, room.home, trees, hands);

		expect(away.trees.map((one) => one.kind)).toEqual(
			trees.map((tree) => (tree === refusedTree ? "refused" : "carried")),
		);
		expect(
			away.handover.trees.map((tree) => tree.path).sort(),
			"the trees its done file names",
		).toEqual(
			away.trees
				.flatMap((one) => (one.kind === "carried" ? [one.tree.path] : []))
				.sort(),
		);
	}, 60_000);
});

/** What a hand's process ended with and said, for {@link treeHands} to read. */
function process(code: number, stdout: string, stderr = ""): Exec {
	return async () => ({ code, stdout, stderr });
}

/** What a hand is given for a tree at `path`: no folder of it is read by a hand that isn't run. */
const givenFor = (path: string): HandGiven => ({
	path,
	into: "/stage",
	home: "/home/worker",
	owner: SESSION,
	room: { trees: "/trees" },
});

describe("what a hand's process says of its tree", () => {
	const path = "/trees/app";
	const refusedFor = "So nothing of it is carried, and it stays here.";

	it("is read as said where it is a packing's line for that tree", async () => {
		const skipped = { kind: "skipped", path, why: "It is gone." };

		expect(
			await treeHands(process(0, `${JSON.stringify(skipped)}\n`))(
				givenFor(path),
			),
		).toEqual(skipped);
	});

	it("is that tree refused where the process ended badly, saying what it said last", async () => {
		const said = await treeHands(process(137, "", "killed\n"))(givenFor(path));

		expect(said).toEqual({
			kind: "refused",
			path,
			why: `The process that packed it ended 137, or was stopped: killed. ${refusedFor}`,
		});
	});

	it("is that tree refused where it says anything but a packing's line for it, never carried", async () => {
		const lines = [
			"",
			"not json",
			JSON.stringify({ kind: "carried", path, tree: { path } }),
			JSON.stringify({ kind: "carried", path }),
			JSON.stringify({ kind: "skipped", path: "/trees/other", why: "gone" }),
			JSON.stringify({ kind: "refused", path }),
		];

		for (const line of lines) {
			const said = await treeHands(process(0, line))(givenFor(path));
			expect(said, `for ${line || "nothing"}`).toEqual({
				kind: "refused",
				path,
				why: `The process that packed it said nothing a packing says. ${refusedFor}`,
			});
		}
	});
});
