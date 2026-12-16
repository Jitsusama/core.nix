/**
 * A run's pacing of its takes: what its bound counts, when it waits,
 * and what it tries none for.
 */

import { describe, expect, it } from "vitest";
import type { HeldTree } from "../../../lib/core/work/broker.ts";
import type { SweepOutcome } from "../../../lib/core/work/sweep.ts";
import {
	PACED_LOCK_LOST,
	pacedBoundKept,
	pacedUnreadKept,
	pacing,
} from "../../../lib/core/work/sweep-paced.ts";

/** A tree a run offers, by where it is. */
const tree = (path: string): HeldTree =>
	({ path, providerId: "git-worktree" }) as HeldTree;

/** A run's pacing with what it wrote and how often it waited. */
function paced(
	most: number | undefined,
	asks: { unread?: string; ours?: () => boolean } = {},
) {
	const outcome = {
		taken: [],
		kept: [],
		refused: [],
	} as unknown as SweepOutcome;
	const left = new Set<string>();
	const run = { waits: 0 };
	const pace = pacing(
		{
			betweenIdleTakes: async () => {
				run.waits += 1;
			},
			...(most === undefined ? {} : { pacedTakes: most }),
		},
		outcome,
		left,
		asks,
	);
	return { pace, outcome, left, run };
}

describe("a run's pacing", () => {
	it("tries as many as its bound, waits between those alone, and keeps the rest unwaited", async () => {
		const { pace, outcome, left, run } = paced(2);

		const tried = [
			await pace.mayTry(tree("/trees/one")),
			await pace.mayTry(tree("/trees/two")),
			await pace.mayTry(tree("/trees/three")),
			await pace.mayTry(tree("/trees/four")),
		];

		expect({
			tried,
			waits: run.waits,
			kept: outcome.kept,
			pacedLeft: outcome.pacedLeft,
			left: [...left],
		}).toEqual({
			tried: [true, true, false, false],
			waits: 1,
			kept: [
				{ path: "/trees/three", why: pacedBoundKept(2) },
				{ path: "/trees/four", why: pacedBoundKept(2) },
			],
			pacedLeft: 2,
			left: ["/trees/three", "/trees/four"],
		});
	});

	it("waits before a take its bound doesn't count, and counts none of them", async () => {
		const { pace, outcome, run } = paced(1);

		await pace.between();
		await pace.between();
		const tried = await pace.mayTry(tree("/trees/one"));
		await pace.between();

		expect({ tried, waits: run.waits, kept: outcome.kept }).toEqual({
			tried: true,
			waits: 3,
			kept: [],
		});
	});

	it("has no bound where none is given", async () => {
		const { pace, run } = paced(undefined);

		const tried: boolean[] = [];
		for (const name of ["a", "b", "c", "d", "e", "f", "g"]) {
			tried.push(await pace.mayTry(tree(`/trees/${name}`)));
		}

		expect({
			tried: tried.filter((may) => may).length,
			waits: run.waits,
		}).toEqual({ tried: 7, waits: 6 });
	});

	it("tries none where the quests' claims couldn't all be read, saying why once on the run", async () => {
		const unread = "a quest was left out of the reading of the quests";
		const { pace, outcome, left, run } = paced(5, { unread });

		const tried = await pace.mayTry(tree("/trees/one"));

		expect({
			tried,
			waits: run.waits,
			kept: outcome.kept,
			pacedLeft: outcome.pacedLeft,
			pacedUnread: outcome.pacedUnread,
			left: [...left],
		}).toEqual({
			tried: false,
			waits: 0,
			kept: [{ path: "/trees/one", why: pacedUnreadKept(unread) }],
			pacedLeft: 1,
			pacedUnread: unread,
			left: ["/trees/one"],
		});
	});

	it("tries none once another sweep holds its lock, asked before each", async () => {
		let ours = true;
		const { pace, outcome } = paced(5, { ours: () => ours });

		const before = await pace.mayTry(tree("/trees/one"));
		ours = false;
		const after = await pace.mayTry(tree("/trees/two"));

		expect({ before, after, kept: outcome.kept }).toEqual({
			before: true,
			after: false,
			kept: [{ path: "/trees/two", why: PACED_LOCK_LOST }],
		});
	});
});
