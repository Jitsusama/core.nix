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
import { nameFor } from "../../../../lib/internal/carry/handed-name.ts";
import type { StartPlaced } from "../../../../lib/internal/carry/start-placed.ts";
import {
	packedAsGiven,
	treeHands,
} from "../../../../lib/internal/carry/tree-hand.ts";
import {
	HANDS_FROM,
	type HandGiven,
	type TreeHand,
} from "../../../../lib/internal/carry/trees-packed.ts";
import { useUnlikeSaid } from "../../../support/unlike-said.ts";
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

/** Carries `trees` away from `room` as one session's, by `hands` where given, `start` the checkout it was started in. */
function carried(
	room: Awaited<ReturnType<typeof roomOf>> | undefined,
	home: string,
	trees: readonly string[],
	hands: TreeHand | undefined,
	pinned: readonly string[] = [],
	start?: StartPlaced,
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
		start,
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

	it("packs three itself, a hand taking longer to start than they take, a fourth no hand takes counting for none", async () => {
		const { room, trees } = await worktreesOnRoom(HANDS_FROM);
		const three = handsHere();
		const pinnedToo = handsHere();
		const [pinned, ...plain] = trees;

		const { away } = await carried(room, room.home, plain, three.hands);
		await carried(room, room.home, trees, pinnedToo.hands, [pinned ?? ""]);

		expect(three.given, "trees handed of three").toEqual([]);
		expect(away.trees.map((one) => one.kind)).toEqual(
			plain.map(() => "carried"),
		);
		expect(pinnedToo.given, "trees handed of three and one pinned").toEqual([]);
	}, 60_000);

	it("packs each itself off a room, and on one a pinned snapshot and the checkout its session was started in", async () => {
		const { room, trees } = await worktreesOnRoom(HANDS_FROM + 2);
		const off = handsHere();
		const on = handsHere();
		const [pinned, started, ...plain] = trees;

		await carried(undefined, room.home, trees, off.hands);
		await carried(room, room.home, trees, on.hands, [pinned ?? ""], {
			folder: started ?? "",
			place: join(room.home, TREES, "started"),
		});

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
	}, 60_000);
});

/** What a hand's process ended with and said, for {@link treeHands} to read. */
function endedWith(code: number, stdout: string, stderr = ""): Exec {
	return async () => ({ code, stdout, stderr });
}

const HOME = "/home/worker";

/** What a hand is given for a tree at `path`: no folder of it is read by a hand that isn't run. */
const givenFor = (path: string): HandGiven => ({
	path,
	into: "/stage",
	home: HOME,
	owner: SESSION,
	room: { trees: "/trees" },
});

describe("what a hand's process says of its tree", () => {
	const path = `${HOME}/trees/app`;
	const refusedFor = "So nothing of it is carried, and it stays here.";
	const name = nameFor(path, SESSION);
	/** The tree as this carry names it, with its bundle and its patch. */
	const tree = {
		path: "~/trees/app",
		origin: "https://example.com/app.git",
		branch: "topic",
		head: "a".repeat(40),
		bundle: `${name}.bundle`,
		patch: `${name}.patch`,
		needs: [],
	};
	const carriedLine = `${JSON.stringify({ kind: "carried", path, tree })}\n`;
	const unlikeSaid = useUnlikeSaid();

	it("is read as said where it is a packing's line for that tree", async () => {
		const skipped = { kind: "skipped", path, why: "It is gone." };

		expect(
			await treeHands(endedWith(0, `${JSON.stringify(skipped)}\n`))(
				givenFor(path),
			),
		).toEqual(skipped);
		expect(await treeHands(endedWith(0, carriedLine))(givenFor(path))).toEqual({
			kind: "carried",
			path,
			tree,
		});
		expect(unlikeSaid(), "refusals told to the node").toEqual([]);
	});

	it("is that tree refused where the process ended badly, whatever it said, saying what it said last on one line", async () => {
		const said = await treeHands(
			endedWith(137, carriedLine, "first\nkilled\n"),
		)(givenFor(path));

		expect(said).toEqual({
			kind: "refused",
			path,
			why: `The process that packed it ended 137, or was stopped: first killed. ${refusedFor}`,
		});
	});

	it("is that tree refused, and nothing thrown, where its process can't be started", async () => {
		const unstarted: Exec = () => Promise.reject(new Error("spawn EAGAIN"));

		expect(await treeHands(unstarted)(givenFor(path))).toEqual({
			kind: "refused",
			path,
			why: `The process that packs it wasn't started: Error: spawn EAGAIN. ${refusedFor}`,
		});
	});

	it("is that tree refused where it says anything but a packing's line for it as this carry names it, never carried", async () => {
		const other = nameFor(path, "another-session");
		const carriedAs = (named: object) =>
			JSON.stringify({ kind: "carried", path, tree: { ...tree, ...named } });
		const lines = [
			"",
			"not json",
			JSON.stringify({ kind: "carried", path, tree: { path } }),
			JSON.stringify({ kind: "carried", path }),
			JSON.stringify({ kind: "skipped", path: "/trees/other", why: "gone" }),
			JSON.stringify({ kind: "refused", path }),
			carriedAs({ path: "~/trees/other" }),
			carriedAs({ bundle: `${other}.bundle` }),
			carriedAs({ patch: `${other}.patch` }),
			carriedAs({
				others: { bundle: `${other}.branches.bundle`, branches: [] },
			}),
		];

		for (const line of lines) {
			const said = await treeHands(endedWith(0, line))(givenFor(path));
			expect(said, `for ${line || "nothing"}`).toEqual({
				kind: "refused",
				path,
				why: `The process that packed it said nothing a packing says. ${refusedFor}`,
			});
		}
	});

	it("tells the room's node of a tree its hand refused for the tree's settings, and of no other refusal", async () => {
		const refused = { kind: "refused", path, why: "It names a program." };
		const line = (more: object) =>
			`${JSON.stringify({ ...refused, ...more })}\n`;

		const plain = await treeHands(endedWith(0, line({})))(givenFor(path));
		const before = [...unlikeSaid()];
		const forRoom = await treeHands(endedWith(0, line({ forRoom: true })))(
			givenFor(path),
		);

		expect([plain, forRoom], "each as said, less the mark").toEqual([
			refused,
			refused,
		]);
		expect(before, "told of a refusal that was not the room's").toEqual([]);
		expect(unlikeSaid(), "told of the room's").toEqual(["harness:carry-git"]);
	});
});
