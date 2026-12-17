import { describe, expect, it } from "vitest";
import { chooseTree, treeInPlay } from "../../../lib/core/work/inplay.ts";

describe("treeInPlay", () => {
	it("uses the only worktree that is the session's own", () => {
		const answer = treeInPlay(undefined, ["worktree-fix-410"]);

		expect("key" in answer && answer.key).toBe("worktree-fix-410");
	});

	it("never second-guesses a name, even one that matches nothing", () => {
		// A typo reported beats a typo redirected to whatever else is open, and
		// the actions this feeds include committing and force-pushing.
		const answer = treeInPlay("typo", ["worktree-fix-410"]);

		expect("key" in answer && answer.key).toBe("typo");
	});

	it("asks when several are its own, rather than picking the newest", () => {
		// The change version resolves this by recency, because attaching a change
		// states an intent. Asking for two trees states nothing.
		const answer = treeInPlay(undefined, ["one", "two"]);

		expect("candidates" in answer && answer.candidates).toEqual(["one", "two"]);
	});

	it("asks when none is its own", () => {
		expect(treeInPlay(undefined, [])).toHaveProperty("candidates");
	});
});

describe("chooseTree", () => {
	it("says how to name a tree and how to get one when none is its own", () => {
		const said = chooseTree([]);

		expect(said).toContain("by its key or its path");
		expect(said).toContain("work tree");
	});

	it("names the session's own, so the choice is among what it asked for", () => {
		const said = chooseTree(["one", "two"]);

		expect(said).toContain("one, two");
		expect(said).toContain("This session asked for 2 worktrees");
	});
});
