/**
 * A range that changes documents alone is read by one reviewer at
 * medium thinking, not the whole roster: six lines of a README paid a
 * council of four before their change could be marked ready. The rule
 * that our own review comes first stands, so the round is still asked
 * and still counts; what it costs is cut to what prose needs.
 */

import { describe, expect, it } from "vitest";
import { forDocumentsAlone } from "../../../../extensions/review-integration/roster.ts";
import {
	documentsAlone,
	parseUnifiedDiff,
} from "../../../../lib/core/review/diff.ts";
import { askFunctions } from "./ask-source.ts";

/** A diff that adds one line to each path, renaming from `from` where given. */
function touching(...paths: (string | [from: string, to: string])[]) {
	return parseUnifiedDiff(
		paths
			.map((path) => {
				const [from, to] = typeof path === "string" ? [path, path] : path;
				return `diff --git a/${from} b/${to}\n--- a/${from}\n+++ b/${to}\n@@ -1 +1,2 @@\n one\n+two\n`;
			})
			.join(""),
	);
}

const ROSTER = {
	reviewers: [
		{ id: "first", thinkingLevel: "high" },
		{ id: "second", thinkingLevel: "high" },
	],
	judge: { id: "judge" },
};

describe("a range that changes documents alone", () => {
	it("is one whose every file is a document", () => {
		expect(
			documentsAlone(touching("README.md", "docs/notes.txt")),
			"two documents weren't read as documents alone",
		).toBe(true);
	});

	it.each([
		["a file of program beside its documents", touching("README.md", "a.ts")],
		["a program file renamed to a document", touching(["a.ts", "a.md"])],
		["no file at all", touching()],
	])("is not one that holds %s", (what, diff) => {
		expect(documentsAlone(diff), `${what} was read as documents alone`).toBe(
			false,
		);
	});

	it("is put to the roster's first reviewer alone, at medium thinking", () => {
		const { roster } = forDocumentsAlone(ROSTER, "the roster", false, true);

		expect(roster.reviewers).toEqual([
			{ id: "first", thinkingLevel: "medium" },
		]);
		expect(roster.judge).toEqual({ id: "judge" });
	});

	it("says whom it asked, why, and how to ask them all", () => {
		const { chosen } = forDocumentsAlone(ROSTER, "the roster", false, true);

		expect(chosen).toBe(
			"the roster, its first reviewer alone at medium thinking, since the range changes documents alone; name `set` or `who` to ask them all",
		);
	});

	it.each([
		["a round that named its set or who it asks", true, true],
		["a range that holds more than documents", false, false],
	])("leaves the roster whole for %s", (_what, deliberate, documents) => {
		expect(
			forDocumentsAlone(ROSTER, "the roster", deliberate, documents),
		).toEqual({ roster: ROSTER, chosen: "the roster" });
	});

	it("is cut before a council claims its reviewers' identities", () => {
		const round = askFunctions().get("councilRound") ?? "";
		const cut = round.indexOf("forDocumentsAlone(");

		expect(cut, "councilRound no longer cuts its roster").toBeGreaterThan(-1);
		expect(cut).toBeLessThan(round.indexOf("claimIdentities("));
	});
});
