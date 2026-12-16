/**
 * What undoes a merged change, worked out from the commit the merge
 * made and how its host made it.
 *
 * Joel's notices page, 15 December: "A merge it can revert goes
 * ahead, and you're told afterwards". What he is told has to say what
 * undoes it, and a command that reverts the wrong thing is worse than
 * words, so each case holds which is said.
 */
import { describe, expect, it } from "vitest";
import { undoOf } from "../../../../lib/internal/session/landing-undo.ts";

describe("what undoes a merged change", () => {
	it("is a revert against the first parent, for a merge commit", () => {
		expect(undoOf({ commit: "a7ba8cf6a4d2", onto: "main", how: "merge" })).toBe(
			"git revert -m 1 a7ba8cf6a4d2",
		);
	});

	it("is a revert of the one commit, for a squash", () => {
		expect(undoOf({ commit: "a7ba8cf6a4d2", how: "squash" })).toBe(
			"git revert a7ba8cf6a4d2",
		);
	});

	// A rebase lands several commits and its host names the last, so
	// reverting the one named would leave the rest.
	it("is said in words for a rebase, which lands more commits than the one named", () => {
		expect(
			undoOf({ commit: "a7ba8cf6a4d2", onto: "main", how: "rebase" }),
		).toBe(
			"revert the commits it brought onto main, the last of them a7ba8cf6a4d2",
		);
		expect(undoOf({ commit: "a7ba8cf6a4d2", how: "rebase" })).toBe(
			"revert the commits it brought, the last of them a7ba8cf6a4d2",
		);
	});

	// A queue's merge, or a host that doesn't say, may be any of the
	// three: the words say what to check rather than guess.
	it("says what to check where how it landed can't be told", () => {
		expect(undoOf({ commit: "a7ba8cf6a4d2", onto: "main" })).toBe(
			"revert a7ba8cf6a4d2 on main, with -m 1 where it is a merge commit",
		);
		expect(undoOf({ commit: " a7ba8cf6a4d2 " })).toBe(
			"revert a7ba8cf6a4d2, with -m 1 where it is a merge commit",
		);
	});

	it("is nothing where its host named no commit", () => {
		expect(undoOf({ onto: "main", how: "merge" })).toBeUndefined();
		expect(undoOf({ commit: "  ", how: "squash" })).toBeUndefined();
	});
});
