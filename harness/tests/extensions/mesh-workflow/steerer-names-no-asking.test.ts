/**
 * An answer from away that names no asking, to a want that has said
 * more than one ask, went to whichever ask the want said as it
 * arrived: their words to one question marked and ended the next, and
 * a pick was taken by a gate they had not read. A pick is now given to
 * no ask and says so; their own words reach the session as their
 * line, marked as answering no asking they can be shown to have read.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import { HELD_TALK } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import {
	ANSWER_GONE,
	ANSWER_TAKEN,
	ANSWER_UNNAMED,
	ANSWER_UNNAMED_WHY,
	EARLIER_ENTRY,
	UNNAMED_ENTRY,
} from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { PERSON_TALKED } from "../../../lib/internal/priority/typed.ts";
import {
	type GivenAnswer,
	sessionWants,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { isOthersSteerText } from "../../../lib/mesh/steer-whose.ts";
import {
	ANSWERED,
	ASK,
	answered,
	closingAsk,
	hearing,
	remembering,
	SESSION,
	SINCE,
	said,
	session,
	useOwnWords,
	WORDS,
} from "./support/own-words.ts";

useOwnWords();

describe("an answer naming no asking, to a want that has said more than one ask", () => {
	const OTHER = "Needs you: which region should the new store open in first?";
	const GATE = wantId("approval", SINCE.toISOString());
	/** Let `minutes` go by on the clock these cases read. */
	const pass = (minutes: number) =>
		vi.setSystemTime(Date.now() + minutes * 60_000);

	// Ten minutes before their answer says it was written, so a case
	// that lets none go by has it written as it comes.
	beforeEach(() => {
		const now = Date.parse(ANSWERED) - 10 * 60_000;
		vi.useFakeTimers({ toFake: ["Date"], now });
	});

	/** Two gates, the second raised over the first, and what each took. */
	function gates(allowOther = false): GivenAnswer[] {
		const took: GivenAnswer[] = [];
		for (const said of ["Push to main?", "Delete the branch?"]) {
			withSession(SESSION, () =>
				sessionWants().raise("approval", said, SINCE, {
					choices: [{ value: "yes", label: "Yes" }],
					allowOther,
					take: (given) => {
						took.push(given);
					},
				}),
			);
		}
		return took;
	}

	it("hands their words on as their line, marked as answering no asking they can be shown to have read", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);
		pass(2);

		const receipt = answered(one, want, { other: WORDS });

		expect(one.sent, "handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), "as typed").toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		const frame = text.slice(0, text.length - WORDS.length);
		expect(frame).toContain("in a line that names no ask of yours");
		expect(frame).toContain("nothing shows which of them they read");
		expect(frame).toContain(`What you ask them now: "${OTHER}"`);
		expect(frame).toContain(
			"Where you can't tell, act on nothing, say so and ask them anew.",
		);
		expect(frame).toContain("Tell them first, in one sentence");
		expect(frame, "asks no answer to what stands").not.toContain(
			"then do what is asked",
		);
		const to = { asking: "unshown", kind: "question" };
		expect(said(one, PERSON_TALKED)).toMatchObject([{ earlier: to }]);
		expect(one.talked, "a line that lifts no pause").toEqual([]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want }]]);
		expect(one.told, "nothing said lost").toEqual([]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
	});

	// An ask said in the minute before their line can't be shown read
	// (VV0WMB, 17 December 2026): a line that would answer the ask
	// before it alike is held to neither, and the ask made anew for it
	// is held to that no more, so a bare yes is turned back once.
	it("has the session hold a line that answers both asks alike to neither, once, where the ask that stands was said within the minute", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		pass(5);
		closingAsk("question", OTHER);

		answered(one, want, { other: WORDS });
		closingAsk("question", "Needs you: the merge, or the region?");
		answered(one, want, { other: WORDS });

		const [held, plain] = one.sent.map((sent) => sent.text);
		expect(held).toContain(
			`You said it less than a minute before their line came, so nothing shows they read it, and the ask before it was: "${ASK}".`,
		);
		expect(held).toContain(
			"Where their words would answer both alike, as a bare yes would, you can't tell: act on nothing, tell them in one line which two asks they could mean and ask them anew, once.",
		);
		expect(held).toContain(
			"Where they answer neither, act on nothing, say so and ask them anew.",
		);
		expect(plain, "the ask made anew").not.toContain("less than a minute");
		const to = { asking: "unshown", kind: "question" };
		expect(said(one, PERSON_TALKED)).toMatchObject([
			{ earlier: to },
			{ earlier: to },
		]);
		expect(one.logged).toEqual([
			[EARLIER_ENTRY, { ...to, asking: "unshown-in-the-minute", want }],
			[EARLIER_ENTRY, { ...to, want }],
		]);
	});

	// A page proves no hand of the person's: its words are told what
	// the person's are and spend nothing of theirs.
	it("holds a page's words the same, and the person's own after them", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);

		answered(one, want, { other: WORDS }, { page: true });
		answered(one, want, { other: WORDS });

		for (const { text } of one.sent) {
			expect(text).toContain(`the ask before it was: "${ASK}".`);
		}
		expect(one.sent, "both handed over").toHaveLength(2);
	});

	it("hands their words to a session they hold paused with no turn, held where the ask was said within the minute", () => {
		const one = session(true, true);
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);

		const receipt = answered(one, want, { other: WORDS });

		expect(one.sent, "no turn started").toEqual([]);
		expect(one.held).toMatchObject([
			{ said: { customType: HELD_TALK }, how: { triggerTurn: false } },
		]);
		const content = (one.held[0]?.said as { content?: string })?.content ?? "";
		expect(content).toContain("in a line that names no ask of yours");
		expect(content).toContain(`the ask before it was: "${ASK}".`);
		expect(content.endsWith(`\n\n${WORDS}`), content).toBe(true);
		expect(receipt[1]?.text).toBe(ANSWER_TAKEN);
		expect(one.talked, "the pause stands").toEqual([]);
		const asking = "unshown-in-the-minute";
		expect(one.logged).toEqual([
			[EARLIER_ENTRY, { asking, kind: "question", want }],
		]);
	});

	// A want can say no ask, with a line over the asks it has said: a
	// pick then came for a question it no longer asks, and their words
	// are theirs to the session all the same.
	it("says a pick came for no ask where the want says none now, and hands their words on as asking nothing", () => {
		const one = session();
		remembering(one);
		const want = closingAsk();
		closingAsk("question", OTHER);
		withSession(SESSION, () =>
			sessionWants().raise("question", "Three questions, in its window", SINCE),
		);

		const receipt = answered(one, want, { value: "yes" });
		answered(one, want, { other: WORDS });

		expect(one.told, "the pick: gone, not waiting").toEqual([ANSWER_GONE]);
		expect(receipt).toMatchObject([{ stage: "failed" }]);
		expect(one.sent, "their words, handed over once").toHaveLength(1);
		const text = one.sent[0]?.text ?? "";
		expect(text).toContain(
			"You ask them nothing that takes an answer now. Judge by their words which earlier ask they answer, and act on them only where nothing you have learned since changes what it rested on.",
		);
		expect(text, "speaks of no ask that stands").not.toContain(
			"what you ask now",
		);
	});

	it("gives a pick to no ask, says why on its talk and leaves the want as it was", () => {
		const heard = hearing();
		const took = gates();
		const stood = heard.length;
		const one = session();

		const receipt = answered(one, GATE, { value: "yes" });

		expect(took, "neither gate took it").toEqual([]);
		expect(one.sent, "nothing handed over").toEqual([]);
		expect(one.told).toEqual([ANSWER_UNNAMED]);
		expect(receipt).toMatchObject([
			{ stage: "failed", why: ANSWER_UNNAMED_WHY },
		]);
		expect(one.logged).toEqual([[UNNAMED_ENTRY, { want: GATE, gave: "pick" }]]);
		expect(heard.length, "nothing said anew, so nothing rings").toBe(stood);
	});

	it("hands their words on from a gate that takes words too, and gives the gate none of them", () => {
		const one = session();
		remembering(one);
		const took = gates(true);
		pass(2);

		answered(one, GATE, { other: WORDS });

		expect(took, "neither gate took them").toEqual([]);
		expect(one.sent, "handed over once").toHaveLength(1);
		const to = { asking: "unshown", kind: "approval" };
		expect(said(one, PERSON_TALKED)).toMatchObject([{ earlier: to }]);
		expect(one.logged).toEqual([[EARLIER_ENTRY, { ...to, want: GATE }]]);
	});

	it("gives blank words to nothing, as a pick", () => {
		hearing();
		const took = gates(true);
		const one = session();

		const receipt = answered(one, GATE, { other: "  " });

		expect(took).toEqual([]);
		expect(one.sent).toEqual([]);
		expect(one.told).toEqual([ANSWER_UNNAMED]);
		expect(receipt).toMatchObject([{ stage: "failed" }]);
		expect(one.logged).toEqual([
			[UNNAMED_ENTRY, { want: GATE, gave: "words" }],
		]);
	});

	it("takes a pick that names the asking the want says, as before", () => {
		const took = gates();
		const one = session();
		const count = remembering(one);

		const receipt = answered(one, GATE, { value: "yes" }, { raised: count() });

		expect(took).toEqual([{ value: "yes" }]);
		expect(receipt.map((line) => line.stage)).toEqual(["delivered", "replied"]);
		expect(one.logged).toEqual([]);
	});
});
