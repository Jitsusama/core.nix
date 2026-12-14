/**
 * When a review is posted is taught in several places, and they say
 * one thing.
 *
 * Joel, 14 December: "you should never be blocked on me to post
 * reviews you are confident in for stuff i told you to review"; and,
 * of one he asked to see, "it should wait on me". A session reads the
 * rule in the away tool's line, in `review_draft`'s guideline, in the
 * look tool's description and in the review guide, each written on
 * its own day. A council found them apart the day they were written:
 * one place still said a review's draft waits on the person's word,
 * and one named a phrase where the others named a line of theirs. The
 * guide and the tools' words are reached by a session, not by a run
 * of the changed tests, so the rule is held here, where every gate
 * runs it.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** A file's words on one line each run, as a session reads them. */
const said = (path: string) =>
	readFileSync(join(ROOT, path), "utf8")
		.replaceAll('\\"', '"')
		.replaceAll("\\'", "'")
		.replace(/\s+/g, " ");

/** What alone makes a review the person asked for wait. */
const WAITS =
	'asking to see it before it is posted (as "show me first" or "give me an overview before posting") makes it wait: said to you, or passed on to you word for word, with its time, by the session they said it to';

describe("a review the person asked for", () => {
	it.each([
		"extensions/review-integration/tools/draft-tool.ts",
		"extensions/mesh-workflow/tools.ts",
		"skills/review-guide/SKILL.md",
	])("waits on their own line alone, said or passed on, in %s", (path) => {
		expect(said(path)).toContain(WAITS);
	});

	it.each([
		[
			"extensions/review-integration/tools/draft-tool.ts",
			"is published as soon as you are confident in it",
		],
		[
			"skills/review-guide/SKILL.md",
			"is published as soon as you are confident in it",
		],
		[
			"extensions/away-workflow/tool-words.ts",
			"is published with review_draft once you are confident in it",
		],
	])("is published once its session is confident, in %s", (path, words) => {
		expect(said(path)).toContain(words);
	});

	it.each([
		"extensions/away-workflow/tool-words.ts",
		"extensions/away-workflow/README.md",
		"extensions/mesh-workflow/tools.ts",
		"extensions/mesh-workflow/notes/show-person.md",
		"extensions/review-integration/README.md",
		"extensions/review-integration/tools/draft-tool.ts",
		"extensions/review-integration/tools/read-tool.ts",
		"skills/review-guide/SKILL.md",
	])("is nowhere said to wait on their word to post, in %s", (path) => {
		expect(said(path)).not.toMatch(/waits on (their|your|his) word to post/);
	});

	it("is held back by no look, in the look tool's words", () => {
		expect(said("extensions/mesh-workflow/tools.ts")).toContain(
			"Never lay one to hold back a review they asked for, either: publish it with review_draft",
		);
	});

	it("is held back by no waiting row, in the wait tool's words", () => {
		expect(said("extensions/mesh-workflow/tools.ts")).toContain(
			"Not for a review's draft either: publish it with review_draft",
		);
	});
});

describe("what holds a write on another's change", () => {
	it.each([
		"extensions/review-integration/README.md",
		"skills/review-guide/SKILL.md",
	])("is not said to be a gate every write opens, in %s", (path) => {
		const words = said(path);

		expect(words).toContain("## What Holds a Write");
		expect(words).not.toContain("Every Write Asks First");
		expect(words).not.toContain("Without a UI the gate approves");
	});

	it("is a typed line for an act, and the posting rule for a remark, in the tools' words", () => {
		expect(said("extensions/review-integration/tools/read-tool.ts")).toContain(
			"review_say held only by what the posting rule can prove of whose change it is and whether the person is behind the session, and an act of review_offer on another's change only by a line the person typed for that act, or their yes",
		);
	});
});
