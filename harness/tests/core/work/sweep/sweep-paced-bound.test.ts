/**
 * A run that paces its takes and is given a bound, as a host's sweep is
 * on a machine no outside sweeper starts on, takes that many trees by
 * the rules only a paced run has (work put aside, a branch no remote
 * holds) and leaves the rest for the next run, which judges them
 * first; it takes none where the machine can't say whether a process
 * works in a tree, or where its quests' claims couldn't all be read;
 * and what any run takes counts against no bound.
 * Against a real repository and remote, as the other ended cases are.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { pacedUnreadKept } from "../../../../lib/core/work/sweep-paced.ts";
import {
	ENDED_EMPTIED_AT_HELD_COMMIT,
	ENDED_ON_BRANCH,
	ENDED_PUT_ASIDE,
} from "../../../../lib/core/work/sweep-why.ts";
import { git } from "../../../support/git-fixture.ts";
import { emptied, snapshotHolding } from "../support/emptied-snapshot.ts";
import {
	disposeAll,
	ENDED,
	landed,
	leftWithWork,
	settle,
	settleWork,
	setUp,
} from "../support/sweep-live.ts";

afterEach(disposeAll);

/**
 * A run that paces its takes and tries at most `most` by a paced
 * rule, two by default, counting each time it waits its pause.
 */
function bounded(most = 2) {
	const run = { waits: 0 };
	const signs = {
		betweenIdleTakes: async () => {
			run.waits += 1;
		},
		pacedTakes: most,
	};
	return { run, signs };
}

/** What a tree past the bound is kept saying. */
const PAST_THE_BOUND =
	"this run paces at most 2 takes, so the next run judges it";

describe("a paced run given a bound", () => {
	it("takes that many trees holding work, and the rest the run after", async () => {
		const { cut, sweep } = await setUp();
		const trees = [
			await leftWithWork(cut, "left-one"),
			await leftWithWork(cut, "left-two"),
			await leftWithWork(cut, "left-three"),
		];

		const { run, signs } = bounded();

		const first = await sweep([], undefined, signs);

		expect(first.taken.map((one) => one.why)).toEqual([
			ENDED_PUT_ASIDE,
			ENDED_PUT_ASIDE,
		]);
		expect(first.kept.map((one) => one.why)).toEqual([PAST_THE_BOUND]);
		expect(first.pacedLeft, "trees left past the bound").toBe(1);
		expect(run.waits, "pauses: between its two tries, none past them").toBe(1);
		expect(trees.filter((tree) => existsSync(tree)).length).toBe(1);

		const second = await sweep([], undefined, signs);

		expect(second.taken.map((one) => one.why)).toEqual([ENDED_PUT_ASIDE]);
		expect(second.pacedLeft).toBeUndefined();
		expect(trees.filter((tree) => existsSync(tree))).toEqual([]);
	});

	it("holds trees on branches no remote holds to the same bound", async () => {
		const { cut, sweep } = await setUp();
		const unpushed: string[] = [];
		for (const branch of ["only-one", "only-two", "only-three"]) {
			const tree = await landed(cut, branch);
			await git(tree, "commit", "-q", "--allow-empty", "-m", "only here");
			await settle(tree);
			unpushed.push(tree);
		}

		const outcome = await sweep([], undefined, bounded().signs);

		expect(
			outcome.taken.filter((one) => one.why === ENDED_ON_BRANCH).length,
			"trees on a branch no remote holds, taken",
		).toBe(2);
		expect(outcome.kept.map((one) => one.why)).toEqual([PAST_THE_BOUND]);
		expect(outcome.pacedLeft).toBe(1);
		expect(unpushed.filter((tree) => existsSync(tree)).length).toBe(1);
	});

	it("counts one try for a tree on a branch no remote holds whose ignored file goes aside first", async () => {
		const { cut, sweep } = await setUp();
		const trees: string[] = [];
		for (const branch of ["kept-one", "kept-two"]) {
			const tree = await cut(branch, ["-b", branch, "@", "main"]);
			writeFileSync(join(tree, ".gitignore"), ".env\n");
			await git(tree, "add", ".gitignore");
			await git(tree, "commit", "-q", "-m", "ignore .env");
			writeFileSync(join(tree, ".env"), "only here\n");
			await settleWork(tree, ".env");
			trees.push(tree);
		}
		const { run, signs } = bounded(1);

		const outcome = await sweep([], undefined, signs);

		// Offered as on a branch no remote holds, then put aside for its
		// file: one take, so one try, and the second tree is past the bound.
		expect({
			whys: outcome.taken.map((one) => one.why),
			kept: outcome.kept.map((one) => one.why),
			waits: run.waits,
			stand: trees.filter((tree) => existsSync(tree)).length,
		}).toEqual({
			whys: [ENDED_PUT_ASIDE],
			kept: ["this run paces at most 1 takes, so the next run judges it"],
			waits: 0,
			stand: 1,
		});
	});

	it("takes none where the machine can't say which processes hold a tree, and counts each it tried", async () => {
		const { cut, sweep } = await setUp();
		const trees = [
			await leftWithWork(cut, "left-one"),
			await leftWithWork(cut, "left-two"),
			await leftWithWork(cut, "left-three"),
		];

		// As a host's reading is on a machine whose listing of open files
		// failed: the bound is of trees tried, so a run's work stays bounded.
		let asked = 0;
		const blind = await sweep([], undefined, {
			...bounded().signs,
			busyAmong: async () => {
				asked += 1;
				return undefined;
			},
		});

		expect(asked, "times the machine was asked once it couldn't say").toBe(1);
		expect(blind.taken).toEqual([]);
		expect(blind.kept.map((one) => one.why).sort()).toEqual([
			"the machine can't say which processes hold it",
			"the machine can't say which processes hold it",
			PAST_THE_BOUND,
		]);
		expect(trees.filter((tree) => existsSync(tree)).length).toBe(3);

		// The tree the bound cut off is judged before the two it tried:
		// a run that kept trying the same trees would never reach the rest.
		const untried = blind.kept.find((one) => one.why === PAST_THE_BOUND)?.path;
		const next = await sweep([], undefined, bounded(1).signs);

		expect(next.taken.map((one) => one.path)).toEqual([untried]);
	});

	it("takes every snapshot holding only deleted files, which any run takes, and waits between them", async () => {
		const setup = await setUp();
		const snapshots = [
			await snapshotHolding(setup, "emptied-one", ENDED),
			await snapshotHolding(setup, "emptied-two", ENDED),
			await snapshotHolding(setup, "emptied-three", ENDED),
		];
		for (const { tree } of snapshots) emptied(tree);
		const { run, signs } = bounded();

		const outcome = await setup.sweep([], undefined, signs);

		expect({
			whys: outcome.taken.map((one) => one.why),
			pacedLeft: outcome.pacedLeft,
			waits: run.waits,
		}).toEqual({
			whys: [
				ENDED_EMPTIED_AT_HELD_COMMIT,
				ENDED_EMPTIED_AT_HELD_COMMIT,
				ENDED_EMPTIED_AT_HELD_COMMIT,
			],
			pacedLeft: undefined,
			waits: 2,
		});
	});

	it("tries none where the quests' claims couldn't all be read, since a quest left out claims no tree", async () => {
		const { cut, sweep } = await setUp();
		const worked = await leftWithWork(cut, "left-one");
		const unpushed = await landed(cut, "only-one");
		await git(unpushed, "commit", "-q", "--allow-empty", "-m", "only here");
		await settle(unpushed);
		const unread = "a quest was left out of the reading of the quests";

		const outcome = await sweep(
			{ held: [], untilSpent: [], unread },
			undefined,
			bounded().signs,
		);

		expect({
			taken: outcome.taken,
			whys: outcome.kept.map((one) => one.why),
			pacedLeft: outcome.pacedLeft,
			pacedUnread: outcome.pacedUnread,
			stand: [worked, unpushed].filter((tree) => existsSync(tree)).length,
		}).toEqual({
			taken: [],
			whys: [pacedUnreadKept(unread), pacedUnreadKept(unread)],
			pacedLeft: 2,
			pacedUnread: unread,
			stand: 2,
		});
	});
});
