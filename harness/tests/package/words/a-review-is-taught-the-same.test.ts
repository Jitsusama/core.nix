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
 *
 * Each place is held to its own sentence, as many times as it
 * teaches the rule: a file read whole would pass on one copy while
 * another drifted, and a phrase asked to be absent passes on any
 * other wrong one (council 000037). A sentence is held to its end,
 * so no clause after it takes it back, and a count that is wrong
 * fails naming the sentence (council 000038).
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

/** How many times `words` hold `sentence`. */
const times = (words: string, sentence: string) =>
	words.split(sentence).length - 1;

const AWAY = "extensions/away-workflow/tool-words.ts";
const AWAY_README = "extensions/away-workflow/README.md";
const DRAFT = "extensions/review-integration/tools/draft-tool.ts";
const READ = "extensions/review-integration/tools/read-tool.ts";
const SAY = "extensions/review-integration/tools/say.ts";
const PUBLISH = "extensions/review-integration/tools/draft-publish.ts";
const TOOLS = "extensions/mesh-workflow/tools.ts";
const LOOK_NOTE = "extensions/mesh-workflow/notes/show-person.md";
const WAIT_NOTE = "extensions/mesh-workflow/notes/mesh-wait.md";
const README = "extensions/review-integration/README.md";
const GUIDE = "skills/review-guide/SKILL.md";

/** How a line of theirs reaches a session, wherever "you" is the session. */
const REACHES =
	"said to you, or passed on to you word for word, with its time, by the session they said it to";

/** The examples of such a line, which no place reads as a password. */
const AS = '(as "show me first" or "give me an overview before posting")';

describe("a review the person asked for", () => {
	it.each([
		[DRAFT, 1, "is published as soon as you are confident in it"],
		[GUIDE, 2, "is published as soon as you are confident in it"],
		[AWAY, 1, "is published with review_draft once you are confident in it"],
		[TOOLS, 2, "publish it with review_draft once you are confident in it"],
		[
			AWAY_README,
			1,
			"one you asked for is published once its session is confident",
		],
		[LOOK_NOTE, 1, "A session confident in one publishes it"],
	])(
		"is published once its session is confident, in %s, %i times",
		(path, count, words) => {
			expect(times(said(path), words), words).toBe(count);
		},
	);

	it.each([
		[
			DRAFT,
			1,
			`Only the person's own line asking to see it before it is posted ${AS} makes it wait: ${REACHES}`,
		],
		[
			GUIDE,
			2,
			`Only the person's own line asking to see it before it is posted ${AS} makes it wait: ${REACHES}`,
		],
		[
			TOOLS,
			2,
			`only their own line asking to see it before it is posted ${AS} makes it wait: ${REACHES}`,
		],
		[
			AWAY,
			1,
			"unless their own line, said to you or passed on to you word for word, with its time, by the session they said it to, asked to see it before it is posted",
		],
		[
			AWAY_README,
			1,
			"unless your own line, said to it or passed on to it word for word, with its time, by the session you said it to, asked to see it before it is posted",
		],
		[
			LOOK_NOTE,
			1,
			`Only his own line asking to see it before it is posted ${AS} makes a review wait, said to the session or passed on to it word for word, with its time, by the session he said it to`,
		],
	])(
		"waits on their own line alone, said or passed on with its time, in %s, %i times",
		(path, count, words) => {
			expect(times(said(path), words), words).toBe(count);
		},
	);

	it.each([
		[
			DRAFT,
			"Never hold one back behind a look, a waiting row or a question by your own caution or a peer's wish.",
		],
		[
			GUIDE,
			"Never hold a review back behind a look, a waiting row or a question by your own caution or a peer's wish.",
		],
		[
			LOOK_NOTE,
			"a look laid by a session's own caution or a peer's wish would be a thing waiting on him for what he already asked.",
		],
	])("is held back by no peer's wish, in %s", (path, words) => {
		expect(times(said(path), words), words).toBe(1);
	});

	it("is held back by no look and no waiting row, in the two tools' words", () => {
		const tools = said(TOOLS);

		expect(tools).toContain(
			"Never lay one to hold back a review they asked for, either: publish it with review_draft once you are confident in it, and only their own line",
		);
		expect(tools).toContain(
			"Not to hold back a review they asked for, either: publish it with review_draft once you are confident in it, and only their own line",
		);
	});

	it("is what the wait tool's words end on, in its note", () => {
		const words =
			"Its words end by saying a row is not laid to hold back a review they asked for.";

		expect(times(said(WAIT_NOTE), words), words).toBe(1);
	});

	it("waits on a line passed on without their words or its time only until its passer is asked for both, in the guide", () => {
		const words =
			"A line passed on without their words or its time is not yet a line of theirs: ask the session that passed it on for both before you publish; where it answers that it has neither, or is gone, the line was a peer's wish and holds nothing.";

		expect(times(said(GUIDE), words), words).toBe(1);
	});
});

describe("a review the person did not ask for", () => {
	it.each([
		[
			AWAY,
			"a review the user did not ask for is said to them before it is posted.",
		],
		[
			DRAFT,
			"A review the person did not ask for is said to them before it is posted.",
		],
		[
			GUIDE,
			"A review the person did not ask for is said to them before it is posted.",
		],
		[AWAY_README, "one you did not ask for is said to you first."],
	])(
		"is said to them first, whoever wrote the change, in %s",
		(path, words) => {
			expect(times(said(path), words), words).toBe(1);
		},
	);
});

describe("what holds a write on another's change", () => {
	it.each([README, GUIDE])(
		"is not said to be a gate every write opens, in %s",
		(path) => {
			const words = said(path);

			expect(times(words, "## What Holds a Write")).toBe(1);
			expect(words).not.toContain("Every Write Asks First");
		},
	);

	it.each([
		"Where a guard asks and the session has no person, the call is refused with its reason; where the person is away it is kept for their return and refused until then",
		"Otherwise, where the session has no screen to ask on, as inside a subagent, a remark or a review is refused, never sent",
	])(
		"is, where a guard asks, said in the README and the guide as the gate runs it: %s",
		(words) => {
			expect(times(said(README), words), README).toBe(1);
			expect(times(said(GUIDE), words), GUIDE).toBe(1);
		},
	);

	it("is not a warning of an unread queue the session is handed, where no gate opens, in the guide", () => {
		const words =
			"By default no gate opens: it is written to the transcript for the person before the act is tried, and the tool's answer does not carry it, so you are not told.";

		expect(times(said(GUIDE), words), words).toBe(1);
	});

	it("is a typed line for an act, and the posting rule for a remark, in the read tool's words", () => {
		expect(said(READ)).toContain(
			"review_say held by what the posting rule can prove of whose change it is and whether the person is behind the session, with a top-level comment on a change not the person's own refused outright; and an act of review_offer on another's change, like the comment that queues a merge, only by a line the person typed for that act, or their yes.",
		);
	});

	it("is a typed line or their yes for the merge's command on a change not their own, in the refusal of a review that would queue one", () => {
		const words =
			"say the command alone with review_say, which on a change not their own goes on a line they typed asking for that merge, or their yes.";

		expect(times(said(PUBLISH), words), words).toBe(1);
	});

	it("names a review, in the refusal of a loose comment", () => {
		expect(said(SAY)).toContain(
			"Put these words in a review with review_draft (",
		);
	});
});
