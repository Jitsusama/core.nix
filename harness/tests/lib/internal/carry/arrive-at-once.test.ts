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
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { arriveOn, roomOf } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** How many of a session's trees a worker machine makes together. */
const AT_ONCE = 8;

/** How long the first tree is held for the others to come, at most. */
const HELD_MS = 3000;

/** How long is waited, once enough came, for one too many. */
const ONE_MORE_MS = 250;

/** The folders `count` carried trees lie in, under the shared trees. */
function names(count: number): string[] {
	return Array.from({ length: count }, (_, index) => `t${index}`);
}

/**
 * `count` trees of `origin` under one leaving home, as World lays
 * them, each on a branch of its own with a commit no remote has,
 * carried by one session; answers the handover folder.
 */
async function carriedSeveral(origin: string, count: number): Promise<string> {
	const leaving = folder(made, "leaving");
	const trees = await Promise.all(
		names(count).map(async (name) => {
			const tree = await cloneAt(
				origin,
				join(leaving, "world", "trees", name, "src"),
			);
			await git(tree, "checkout", "-q", "-b", `topic-${name}`);
			await commit(tree, "work.txt", `made in ${name}\n`);
			return tree;
		}),
	);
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
 * Holds the first tree's `git init` until `enough` trees are at theirs
 * and a moment more has passed, or {@link HELD_MS} has; answers how
 * many were at it together by then.
 */
function heldTogether(enough: number) {
	let reached = 0;
	let together = 0;
	let open: () => void = () => {};
	const opened = new Promise<void>((resolve) => {
		open = resolve;
	});
	const before = async (args: readonly string[]): Promise<void> => {
		if (args[0] !== "init") return;
		reached += 1;
		if (reached === 1) {
			const until = Date.now() + HELD_MS;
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
		const from = await carriedSeveral(origin, AT_ONCE + 2);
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
});
