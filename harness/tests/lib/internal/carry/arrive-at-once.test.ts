/**
 * A session's trees arriving in a worker machine's shared trees
 * several at a time, through real git: each is a repository of its own
 * that borrows the machine's store, so one need not wait for the one
 * before it. A git call each tree makes once is held up to count how
 * many are being made together.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import { ownInRoom } from "../../../../lib/internal/carry/arrive-tree.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { ANOTHERS, plantMark } from "./support/marks.ts";
import { arriveOn, roomOf, type TestRoom, TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** How many of a session's trees a worker machine makes together. */
const AT_ONCE = 8;

/**
 * How long the first tree is held for the others to come, at most: far
 * past what eight take on a busy machine, and waited out only where
 * they never come.
 */
const HELD_MS = 20_000;

/** How long the first fetch into the store is held for a second to be asked. */
const SECOND_FETCH_MS = 1000;

/** How long is waited, once enough came, for one too many. */
const ONE_MORE_MS = 250;

/** The folders `count` carried trees lie in, under the shared trees. */
function names(count: number): string[] {
	return Array.from({ length: count }, (_, index) => `t${index}`);
}

/** Where the tree called `name` lies in the shared trees under `home`. */
const inShared = (home: string, name: string) =>
	join(home, "wharf", "trees", name, "src");

/**
 * A tree of `origin` for each name of `called`, under one leaving
 * home where `lying` says, in its shared trees unless told, each on a
 * branch of its own with a commit no remote has, carried by one
 * session; answers the handover folder.
 */
async function carriedSeveral(
	origin: string,
	called: string[],
	lying = inShared,
): Promise<string> {
	const leaving = folder(made, "leaving");
	return carried(
		leaving,
		await Promise.all(
			called.map((name) => cloneAhead(origin, lying(leaving, name), name)),
		),
	);
}

/**
 * Carries `trees` from the home `leaving` as one session's; answers
 * the handover folder.
 */
async function carried(leaving: string, trees: string[]): Promise<string> {
	const [first] = trees;
	if (first === undefined) throw new Error("no tree was made");
	const from = join(folder(made, "scratch"), QUEST, "handover", "desk");
	await carryAway({
		exec,
		into: from,
		home: leaving,
		quest: QUEST,
		session: { id: SESSION, cwd: first },
		trees,
	});
	return from;
}

/**
 * Holds the first tree's `git init`, or the git call `at` names, until
 * `enough` trees are at theirs and a moment more has passed, or `held`
 * milliseconds have; answers how many were at it together by then.
 */
function heldTogether(enough: number, at = "init", held = HELD_MS) {
	let reached = 0;
	let together = 0;
	let open: () => void = () => {};
	const opened = new Promise<void>((resolve) => {
		open = resolve;
	});
	const before = async (args: readonly string[]): Promise<void> => {
		if (!args.includes(at)) return;
		reached += 1;
		if (reached === 1) {
			const until = Date.now() + held;
			while (reached < enough && Date.now() < until) await later(5);
			if (reached >= enough) await later(ONE_MORE_MS);
			together = reached;
			open();
		}
		await opened;
	};
	return { before, together: () => together };
}

describe("a session's trees arriving in a worker machine's shared trees", () => {
	it("are made eight at a time, and no more", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const from = await carriedSeveral(origin, names(AT_ONCE + 2));
		const held = heldTogether(AT_ONCE);

		const arrived = await arriveOn(made, room, from, {
			before: held.before,
		});

		expect(held.together(), "trees being made together").toBe(AT_ONCE);
		expect(arrived.whole, "everything came").toBe(true);
		expect(
			names(AT_ONCE + 2).filter(
				(name) => !existsSync(join(room.trees, name, "src", "work.txt")),
			),
			"trees that didn't come",
		).toEqual([]);
	}, 60_000);

	it("have their lines said in the order the done file names them", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		const from = await carriedSeveral(origin, names(4));
		const [first, ...rest] = names(4);
		// The tree named first is made last: the first git call that names
		// its branch waits until the other three stand at their places.
		let stood: boolean | undefined;
		const before = async (args: readonly string[]): Promise<void> => {
			if (
				stood !== undefined ||
				!args.some((arg) => arg.includes(`topic-${first}`))
			)
				return;
			stood = false;
			const until = Date.now() + HELD_MS;
			const stand = () =>
				rest.every((name) => existsSync(join(room.trees, name, "src")));
			while (!stand() && Date.now() < until) await later(5);
			stood = stand();
		};

		const arrived = await arriveOn(made, room, from, { before });

		expect(stood, "the others stood before the first went on").toBe(true);
		expect(
			arrived.said.flatMap((line) =>
				line.kind === "tree" ? [`${line.did} ${line.path}`] : [],
			),
		).toEqual(
			names(4).map(
				(name) => `cloned ${join(room.home, "wharf", "trees", name, "src")}`,
			),
		);
	}, 60_000);
});

describe("a session's trees that are no repositories of their own", () => {
	it("are made one at a time outside its shared trees, as on any machine", async () => {
		const origin = await bareOrigin(made);
		const room = await roomOf(made, origin);
		// Each on a branch of its own, so nothing but where they lie
		// keeps the two from being made together.
		const from = await carriedSeveral(origin, ["one", "two"], (home, name) =>
			join(home, TREES, name),
		);
		const held = heldTogether(2, "clone", 300);

		const arrived = await arriveOn(made, room, from, {
			before: held.before,
			reaches: "origin",
		});

		expect(arrived.whole, "everything came").toBe(true);
		expect(held.together(), "trees being made together").toBe(1);
	}, 60_000);
});

/**
 * A machine and, under a home leaving for it, two clones of its
 * origin: the first on `topic` with a commit pushed there since the
 * machine's store was made, the second made after the push.
 */
async function twoPastTheStore() {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const leaving = folder(made, "leaving");
	const one = await cloneAt(origin, inShared(leaving, "one"));
	await git(one, "checkout", "-q", "-b", "topic");
	await commit(one, "work.txt", "pushed\n");
	await git(one, "push", "-q", "-u", "origin", "topic");
	const two = await cloneAt(origin, inShared(leaving, "two"));
	return { room, leaving, one, two };
}

/**
 * Arrives on `room`, holding the first fetch into its store until a
 * second is asked for or a moment has passed, as a tree going beside
 * the first would ask; answers whether everything came and how many
 * fetches into the store were asked for.
 */
async function arrivedFetching(room: TestRoom, from: string) {
	let fetches = 0;
	const before = async (args: readonly string[]): Promise<void> => {
		if (!args.includes("fetch") || !args.includes(`--git-dir=${room.store}`))
			return;
		fetches += 1;
		if (fetches > 1) return;
		const until = Date.now() + SECOND_FETCH_MS;
		while (fetches < 2 && Date.now() < until) await later(5);
	};
	const arrived = await arriveOn(made, room, from, {
		before,
		reaches: "origin",
	});
	return { whole: arrived.whole, fetches };
}

describe("two trees on one branch of one origin, arriving on a worker machine", () => {
	it("have the machine's store fetch that branch once, the second waiting for the first", async () => {
		const { room, leaving, one, two } = await twoPastTheStore();
		await git(two, "checkout", "-q", "topic");
		const from = await carried(leaving, [one, two]);

		const arrived = await arrivedFetching(room, from);

		expect(arrived, "everything came, by one fetch into the store").toEqual({
			whole: true,
			fetches: 1,
		});
	}, 60_000);
});

describe("two trees on branches of their own that stand on one branch of origin", () => {
	it("have the machine's store fetch that branch once, the second finding it brought", async () => {
		const { room, leaving, one, two } = await twoPastTheStore();
		await git(one, "checkout", "-q", "-b", "topic-one");
		await commit(one, "one.txt", "made in one\n");
		await git(two, "checkout", "-q", "-b", "topic-two", "origin/topic");
		await commit(two, "two.txt", "made in two\n");
		const from = await carried(leaving, [one, two]);

		const arrived = await arrivedFetching(room, from);

		expect(arrived, "everything came, by one fetch into the store").toEqual({
			whole: true,
			fetches: 1,
		});
	}, 60_000);
});

describe("whether a tree arrives as a repository of its own", () => {
	it("is so for one placed in a worker machine's shared trees, and for no other", async () => {
		const room = await roomOf(made, await bareOrigin(made));
		const here = { home: room.home, trees: join(room.home, TREES), room };
		const shared = { path: join(room.home, "wharf", "trees", "app", "src") };
		const cut = { path: join(room.home, TREES, "app") };

		expect(
			[
				ownInRoom(shared, here),
				ownInRoom(cut, here),
				ownInRoom(shared, { ...here, room: undefined }),
			],
			"in the shared trees, in the work tool's, and on a machine with none",
		).toEqual([true, false, false]);
	});

	it("is so in a folder marked as its hypha's only for a carry of that hypha", async () => {
		const room = await roomOf(made, await bareOrigin(made));
		const here = { home: room.home, trees: join(room.home, TREES), room };
		const shared = { path: join(room.home, "wharf", "trees", "app", "src") };
		plantMark(join(room.trees, "app"), `${QUEST.toLowerCase()}\n`);
		const scratch = folder(made, "scratch");

		expect(
			[
				ownInRoom(shared, here, join(scratch, QUEST, "handover", "kestrel")),
				ownInRoom(shared, here, join(scratch, ANOTHERS, "handover", "kestrel")),
				ownInRoom(shared, here),
			],
			"for its hypha's carry, for another's, and for a carry of none",
		).toEqual([true, false, false]);
	});
});
