/**
 * A run that paces its takes and is given a bound, as a host's sweep is
 * on a machine no outside sweeper starts on, takes that many trees by
 * the rules only a paced run has (work put aside, a branch no remote
 * holds) and leaves the rest for the next run, saying so; and it takes
 * none where the machine can't say whether a process works in a tree.
 * Against a real repository and remote, as the other ended cases are.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	ENDED_ON_BRANCH,
	ENDED_PUT_ASIDE,
} from "../../../../lib/core/work/sweep-why.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	disposeAll,
	landed,
	settle,
	settleWork,
	setUp,
} from "../support/sweep-live.ts";

afterEach(disposeAll);

/** A run that paces its takes and takes at most two by a paced rule. */
const bounded = { betweenIdleTakes: async () => {}, pacedTakes: 2 };

/** What a tree past the bound is kept saying. */
const PAST_THE_BOUND =
	"this run paces at most 2 takes, so the next run judges it";

/** A pushed, settled ended tree with a change nobody committed. */
async function leftWithWork(
	cut: Parameters<typeof landed>[0],
	branch: string,
): Promise<string> {
	const tree = await landed(cut, branch);
	writeFileSync(join(tree, "README.md"), "changed and never committed\n");
	await settleWork(tree, "README.md");
	return tree;
}

describe("a paced run given a bound", () => {
	it("takes that many trees holding work, and the rest the run after", async () => {
		const { cut, sweep } = await setUp();
		const trees = [
			await leftWithWork(cut, "left-one"),
			await leftWithWork(cut, "left-two"),
			await leftWithWork(cut, "left-three"),
		];

		const first = await sweep([], undefined, bounded);

		expect(first.taken.map((one) => one.why)).toEqual([
			ENDED_PUT_ASIDE,
			ENDED_PUT_ASIDE,
		]);
		expect(first.kept.map((one) => one.why)).toEqual([PAST_THE_BOUND]);
		expect(first.pacedLeft, "trees left past the bound").toBe(1);
		expect(trees.filter((tree) => existsSync(tree)).length).toBe(1);

		const second = await sweep([], undefined, bounded);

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

		const outcome = await sweep([], undefined, bounded);

		expect(
			outcome.taken.filter((one) => one.why === ENDED_ON_BRANCH).length,
			"trees on a branch no remote holds, taken",
		).toBe(2);
		expect(outcome.kept.map((one) => one.why)).toEqual([PAST_THE_BOUND]);
		expect(outcome.pacedLeft).toBe(1);
		expect(unpushed.filter((tree) => existsSync(tree)).length).toBe(1);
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
		const blind = await sweep([], undefined, {
			...bounded,
			busyAmong: async () => undefined,
		});

		expect(blind.taken).toEqual([]);
		expect(blind.kept.map((one) => one.why).sort()).toEqual([
			"the machine can't say which processes hold it",
			"the machine can't say which processes hold it",
			PAST_THE_BOUND,
		]);
		expect(trees.filter((tree) => existsSync(tree)).length).toBe(3);
	});
});
