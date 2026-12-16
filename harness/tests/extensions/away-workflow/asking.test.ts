/**
 * Whether a reply asks its person for something, and the line that
 * says what.
 */

import { describe, expect, it } from "vitest";
import {
	askedOnlyByClosing,
	askIn,
	needsNothing,
	needsYouLine,
} from "../../../extensions/away-workflow/asking.ts";

describe("a reply whose last line says nothing is needed", () => {
	for (const last of [
		"Needs you: nothing",
		"Needs you: nothing.",
		"**Needs you:** nothing",
		"- Needs you: none",
		"needs you: nothing at all",
		"Needs you: nothing right now.",
		"Needs you: nothing needed from you",
		"Needs you: nothing, a peer answered it.",
		"Needs you: nothing. The other seat merged it.",
		"Needs you: nothing - answered through a peer",
		"Needs you: nothing \u2014 answered through a peer",
		"Needs you: nothing (a peer answered it)",
		"Needs you: none; it was overtaken",
		"Needs you: nothing, while you were out a peer answered it",
		"Needs you: nothing, a peer approved it",
	]) {
		it(`reads "${last}" as its word that nothing waits on them`, () => {
			const reply = `It was answered elsewhere.\n\n${last}`;

			expect(needsNothing(reply), "said nothing is needed").toBe(true);
		});
	}

	// Each says this reply adds no ask, or holds one back: an ask an
	// earlier reply made still stands under it.
	for (const last of [
		"Needs you: nothing else",
		"Needs you: nothing more",
		"Needs you: nothing new",
		"Needs you: nothing new; the two above stand",
		"Needs you: nothing further.",
		"Needs you: nothing yet",
		"Needs you: none for now",
		"Needs you: no",
		"Needs you: n/a",
		"Needs you: nothing, but say if the first is wrong",
		"Needs you: nothing, unless you want the second",
		"Needs you: nothing. Or shall I take the first?",
		"Needs you: nothing-like",
		"Needs you: nothing until the verdict is in",
		"Needs you: nothing, until the gate ends",
		"Needs you: nothing pending the gate",
		"Needs you: nothing since my question above",
		"Needs you: nothing because a peer answered it",
		"Needs you: nothing because the question above still wants an answer",
		"Needs you: nothing because you answered it above",
		"Needs you: nothing, pending approval of the plan",
		"Needs you: nothing, waiting on the gate",
		"Needs you: nothing. Please approve the plan.",
		"Needs you: nothing now that the gate passed",
		"Needs you: nothing from me yet",
		"Needs you: nothing from me, but say if the first is wrong",
		"Needs you: nothing from me; the model choice is on your list from its own session.",
		"Needs you: nothing from this session",
		// Each puts off on a yes the reader can't tell is the person's,
		// and rings nothing: what it must never do is end an ask that
		// stands.
		"Needs you: nothing until Joel's approval",
		"Needs you: nothing pending a decision",
		"Needs you: nothing pending permission to merge",
		"Needs you: nothing until it is allowed",
		"Needs you: nothing pending an OK",
		"Needs you: nothing until I get the green light",
		"Needs you: nothing until y\u200bou say go",
	]) {
		it(`reads "${last}" as no word that an earlier ask is over`, () => {
			const reply = `Read the peer's line.\n\n${last}`;

			expect(needsNothing(reply), "said nothing is needed").toBe(false);
		});
	}

	// A peer's reply, quoted as a run's last line, is the peer's word.
	it("reads none where its last line quotes the mark", () => {
		const reply = "The peer wrote:\n\n> Needs you: nothing";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	// A closing remark under an asking mark hides nothing; one under
	// this mark leaves what stands as it is.
	it("reads none where a closing remark stands under the mark", () => {
		const reply = "Needs you: nothing\nI'll keep watching the build.";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	it("reads none where the mark asks for something", () => {
		const reply = "Read it.\n\nNeeds you: your yes to merge";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	it("reads none where the reply bears no mark", () => {
		const reply = "Nothing is needed of you.";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	// A mark said higher up is no ending.
	it("reads none where the mark is not its last line", () => {
		const reply = "Needs you: nothing\n\nA peer's line was read.";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	it("reads none of a reply with no words", () => {
		expect(needsNothing(""), "said nothing is needed").toBe(false);
	});

	// A character nobody sees changes nothing a reply says.
	for (const last of [
		"Needs y\u200bou: nothing",
		"\ufeffNeeds you: no\u2060thing, a peer answered it.",
		"Needs\u00a0you: nothing",
		"Needs you: nothing\n\u200b",
	]) {
		it(`reads ${JSON.stringify(last)} through what nobody sees`, () => {
			const reply = `It was answered elsewhere.\n\n${last}`;

			expect(needsNothing(reply), "said nothing is needed").toBe(true);
		});
	}
});

describe("a reply marked as needing its person", () => {
	it("is read from its last line, whatever dresses it", () => {
		expect(needsYouLine("Plan ready.\n\nNeeds you: say go to deploy.")).toBe(
			"say go to deploy.",
		);
		expect(
			needsYouLine("Plan ready.\n\n**Needs you:** a yes on the deploy\n"),
			"bold",
		).toBe("a yes on the deploy");
		expect(needsYouLine("- needs you: pick A or B"), "a bullet").toBe(
			"pick A or B",
		);
		expect(needsYouLine("### Needs you: say go"), "a heading").toBe("say go");
		expect(needsYouLine("*Needs you:* say go"), "italics").toBe("say go");
		expect(needsYouLine("1. **Needs you: say go**"), "a numbered item").toBe(
			"say go",
		);
	});

	it("is read under a closing remark, and from the lines under a mark that stands alone", () => {
		expect(
			needsYouLine(
				"Needs you: say go to deploy.\n\nI'll keep watching the build meanwhile.",
			),
			"the paragraph before the last",
		).toBe("say go to deploy.");
		expect(
			needsYouLine("Needs you:\n- pick A or B\n- say when the window opens"),
			"two asks under one mark",
		).toBe("pick A or B; say when the window opens");
		expect(
			needsYouLine("Looked.\n\nNeeds you:\n\n- pick the window\n- say go"),
			"its list a blank line under it",
		).toBe("pick the window; say go");
		expect(
			needsYouLine("Needs you: no rush, but pick A or B"),
			"a line that only opens like nothing",
		).toBe("no rush, but pick A or B");
		expect(
			needsYouLine("Needs you: the first.\n\nNeeds you: the second."),
			"the last of two",
		).toBe("the second.");
		expect(
			needsYouLine("Needs you: the first.\nNeeds you: the second."),
			"and of two in one paragraph",
		).toBe("the second.");
	});

	// The reason a seat gives for its ask being over is no new ask.
	it("is none where the mark says nothing and then why", () => {
		for (const nothing of [
			"nothing, a peer answered it.",
			"nothing - answered through a peer",
			"nothing (a peer answered it)",
			"none needed. The other seat merged it.",
		]) {
			expect(
				needsYouLine(`All green.\n\nNeeds you: ${nothing}`),
				`a mark that says ${nothing}`,
			).toBeUndefined();
		}
	});

	// 10 December: a reply ending "Needs you: nothing yet. Your go
	// comes once the gate ends." rang for its person as a question.
	// 14 December: so did "nothing until the verdict is in, ...", twice.
	for (const nothing of [
		"nothing until the verdict is in, then the merge is mine",
		"nothing, until the gate ends",
		"none while the council reads",
		"nothing since a peer answered it",
		"nothing until the verdict is in, by 8:40 pm at the latest.",
		"nothing till the gate ends",
		"nothing pending the gate",
		"nothing before the gate ends",
		"nothing because a peer answered it",
		"nothing because you answered it above",
		"nothing since you answered it",
		"nothing since you approved it",
		"nothing because a peer approved it",
		"nothing until the build is confirmed",
		"nothing until the owners decide",
		"nothing since no decision was made on the first",
		"nothing because the window is not confirmed",
		"nothing pending the judge's approval",
		"nothing pending the council's green light",
		"nothing until the build is OK",
		"nothing until the gate is green",
		// Known wrong, each a yes the reader can't tell is the person's:
		// their own name reads as the judge's does, and a decision,
		// permission and allowed are a gate's words as often as theirs.
		"nothing until Joel's approval",
		"nothing pending a decision",
		"nothing pending permission to merge",
		"nothing until it is allowed",
		"nothing from me. It needs no permission.",
		"nothing, waiting on the gate",
		"nothing yet. Your go comes once the gate ends.",
		"nothing for now, the gate is still running",
		"none yet (the council is out)",
		"Nothing more; it merged.",
		"nothing else - the rest is mine",
		// Read from the week to 15 December 2026: six of sixty asks
		// opened so and went on to list what already stood.
		"nothing new",
		"Nothing new.",
		"nothing new; still open: the merge go and the model choice",
		"nothing new. Still open: (1) the merge go (2) the model choice",
		"nothing new - the two asks above stand",
		"nothing new yet",
		// 15 December 2026: the next was listed as a question, and rang.
		"nothing from me; the model choice is on your list from its own session.",
		"nothing from this session",
		"nothing from me yet",
		"none from this session. A peer holds the rest.",
	]) {
		it(`is none where its mark says "${nothing}"`, () => {
			const reply = `The gate runs.\n\nNeeds you: ${nothing}`;

			expect(needsYouLine(reply), "what it needs").toBeUndefined();
			expect(askIn(reply), "what it asks").toBeUndefined();
		});
	}

	it("still takes no earlier ask back where its nothing is only for now", () => {
		const reply = "Needs you: nothing yet. Your go comes once the gate ends.";

		expect(needsNothing(reply), "said nothing is needed").toBe(false);
	});

	for (const asks of [
		"nothing yet, but say go when you want it started",
		"nothing yet unless the gate fails",
		"nothing more. Or shall I take the first?",
		"nothing new, but confirm the window",
		"nothing new. Or shall I take the first?",
		"no decision can be made until you log in",
		"nothing until you say which of the two?",
		"nothing until you say go",
		"nothing pending approval of the plan",
		"nothing before the restart is approved",
		"nothing until the gate ends, then approve the merge",
		"nothing. Until then, please look at the change",
		"nothing until the plan has a sign-off",
		"nothing while the go-ahead is out",
		"nothing pending _approval_ of the plan",
		"nothing until _you_ say go",
		"nothing until the owner signs off",
		"nothing pending the go ahead",
		"nothing pending a yes on the merge",
		"nothing pending an OK",
		"nothing until the okay on the plan",
		"nothing until I get the green light",
		"nothing pending a green-light on the deploy",
		"nothing until the deploy is greenlit",
		// Known wrong: a yes named after the word is somebody else's,
		// and is read as the person's all the same.
		"nothing until the OK from the gate",
		"nothing pending approval from the council",
		"nothing until it is authorised",
		"nothing until the gate ends, then please look at it",
		"nothing, pending approval of the plan",
		"nothing, until the plan is approved",
		"nothing - awaiting your go-ahead",
		"nothing. Please approve the plan.",
		"nothing, until you pick one of the two",
		"nothing pending your approval",
		"nothing until the gate ends, but confirm the window",
		"nothing while the gate runs; say go when it is green",
		"nothing, until the gate ends; then say go",
		"nothing until the verdict is in. Meanwhile pick one.",
		"nothing because the peer is out. Pick one.",
		"nothing now that the gate passed",
		"nothing to decide, but confirm the window",
		"none of these, so say which you want",
		"nothing from me; the reviewer needs your sign-off on the plan",
		"nothing from me. Your approval is still wanted on the deploy.",
		"nothing from me, say go and I'll start",
		"nothing from this session. Pick one of the two.",
		"nothing from this session, but say if the first is wrong",
	]) {
		it(`is the line where its mark says "${asks}"`, () => {
			expect(needsYouLine(`Needs you: ${asks}`)).toBe(asks);
		});
	}

	// A character nobody sees hides no ask, in the mark or under it.
	it("reads its mark and its line through what nobody sees", () => {
		expect(
			needsYouLine("Needs you: nothing until y\u200bou say go"),
			"a put-off that names them",
		).toBe("nothing until you say go");
		expect(
			needsYouLine("Needs y\u200dou: a yes on the merge"),
			"a mark with a joiner in it",
		).toBe("a yes on the merge");
		expect(
			needsYouLine("\u200bNeeds\u00a0you: a yes on the merge"),
			"a mark after one, on a space that never breaks",
		).toBe("a yes on the merge");
		expect(
			needsYouLine("Needs you: which face \u{1f469}\u200d\u{1f4bb} wears"),
			"a joiner that makes one picture of two",
		).toBe("which face \u{1f469}\u200d\u{1f4bb} wears");
	});

	it("is the line where its nothing holds an ask back", () => {
		expect(
			needsYouLine("Needs you: nothing, but say if the first is wrong"),
		).toBe("nothing, but say if the first is wrong");
		expect(needsYouLine("Needs you: nothing. Or shall I take the first?")).toBe(
			"nothing. Or shall I take the first?",
		);
	});

	it("is none where the mark is further up, mid-line, or says nothing", () => {
		expect(
			needsYouLine(
				"Needs you: a yes.\n\nI asked.\n\nYou said yes, so I went on.",
			),
			"three paragraphs up",
		).toBeUndefined();
		expect(needsYouLine("Needs you:"), "nothing after it").toBeUndefined();
		expect(needsYouLine("This needs you: a yes."), "mid-line").toBeUndefined();
		for (const nothing of ["nothing.", "None", "nothing yet", "n/a", "No."]) {
			expect(
				needsYouLine(`All green.\n\nNeeds you: ${nothing}`),
				`a mark that says ${nothing}`,
			).toBeUndefined();
		}
		expect(
			needsYouLine("You wrote:\n\n> Needs you: say go"),
			"a mark quoted from elsewhere",
		).toBeUndefined();
		expect(
			needsYouLine("It reads:\n\n```\nNeeds you: a yes\n```"),
			"in a fenced block",
		).toBeUndefined();
		expect(needsYouLine(""), "an empty reply").toBeUndefined();
	});
});

/** Replies that end on a question, or on choices under one, unmarked. */
const CLOSING_QUESTIONS = [
	"Built it.\n\nShall I merge it?\n",
	"Ready.\n\nOr should I save each as a draft (for you to send)?",
	"Built it.\n\n**Deploy tonight?**",
	"Which do you want?\n\n1. Deploy tonight\n2. Wait for the window",
	"Two ways on:\n1. Deploy tonight?\n2. Or wait for the window.",
	"1. Deploy tonight?\n\n2. Or wait for the window.",
];

describe("the line of a reply that asks", () => {
	it("is what its mark says, though no question mark is in it", () => {
		const reply =
			"**My recommendation:** don't deploy tonight.\n\nNeeds you: say go, and I'll start it through Infra Central and watch it.";

		expect(askIn(reply)).toBe(
			"say go, and I'll start it through Infra Central and watch it.",
		);
		expect(
			askIn("Shall I?\n\nNeeds you: a yes on the merge."),
			"over a question beside it",
		).toBe("a yes on the merge.");
	});

	// 15 December: each of these listed its session and rang for its
	// person, with nothing stuck until they answered.
	it("is none for a reply that merely ends on a question", () => {
		for (const reply of CLOSING_QUESTIONS) {
			expect(askIn(reply), reply).toBeUndefined();
		}
	});

	// 4 December, as they were sent: what a deploy's go was put to Joel in.
	// None is marked and none ends on a question, so none is read as asking
	// here; what lists them is that they answered his line (answered.ts).
	it("is none for an ask made in plain statements", () => {
		for (const reply of [
			"Everything is staged.\n\nIf you'd rather go now anyway, say so, and I'll start it through Infra Central and watch it.",
			"Ready when you are.\n\nSay go and I'll start.",
			"Both build.\n\nDo you want A or B? I'd pick A.",
		]) {
			expect(askIn(reply), reply).toBeUndefined();
		}
	});

	it("is none for a question with its answer after it, a quoted one, or a heading over a list", () => {
		for (const [reply, why] of [
			["Is it? Yes.\nMerged.", "answered on its own line"],
			["Is it?\nYes.\nMerged.", "answered on the next"],
			[
				"Merged.\nIs it live? Yes, I checked the health page.",
				"and on the last",
			],
			[
				"Fixed.\n\n**Why did it fail?**\nThe token had expired, so I renewed it.",
				"a bold lead-in",
			],
			["Fixed.\n\n**What changed?**\n- the token\n- the guard", "a heading"],
			["Fixed.\n\n## What changed?\n\n- the token\n- the guard", "a heading"],
			[
				"> where are we at?\nStep 3 of 5, tests green.",
				"quoted, then answered",
			],
			["Step 3 of 5.\n\n> where are we at?", "a quote it ends on"],
			["It returns a ? b : c when unset.", "a ternary in prose"],
			['Renamed the entry to "How do I reset it?"', "a question it quotes"],
			["It passes now (was it ever green?)", "a question in brackets"],
			[
				"1. **Why did it fail?**\n   - the token expired",
				"a numbered heading over its answer",
			],
			[
				"Which do you want?\n\n1. **Deploy tonight**\n   Risk: the window is short.\n2. **Wait**\n   Safer.",
				"choices that each run past a line, which the mark is for",
			],
			[
				"Shall I merge it?\n\nI merged it, since you said so earlier.",
				"an earlier paragraph",
			],
		]) {
			expect(askIn(reply ?? ""), why).toBeUndefined();
		}
	});

	it("is none for a question mark that asks nothing", () => {
		expect(
			askIn("See https://example.test/find?q=1 for the run."),
			"in a URL",
		).toBeUndefined();
		expect(
			askIn("The guard reads `a ? b : c` and `ok?`"),
			"in code spans",
		).toBeUndefined();
		expect(
			askIn("It reads:\n\n```ts\nconst x = a ? b : c;\nwhy?\n```"),
			"in a fenced block, which is set aside",
		).toBeUndefined();
		expect(askIn(""), "an empty reply").toBeUndefined();
	});

	it("is none where the reply says how it ended", () => {
		for (const ending of ["Done", "Waiting", "Blocked"]) {
			expect(
				askIn(`Needs you: a yes.\n\nWhich one?\n${ending}: is that right?`),
				ending,
			).toBe(undefined);
		}
	});
});

// What a question kept from before 15 December is known by, for a
// start to drop it: the reply it was kept with asked by its closing
// question alone.
describe("a reply that asked only by the question it ends on", () => {
	it("is one that ends on a question, or on choices under one", () => {
		for (const reply of CLOSING_QUESTIONS) {
			expect(askedOnlyByClosing(reply), reply).toBe(true);
		}
	});

	it("is none that a mark asks in, whatever it ends on", () => {
		for (const reply of [
			"Shall I?\n\nNeeds you: a yes on the merge.",
			"Needs you: a yes on the merge.\n\nShall I?",
			"Two ways on.\n\nNeeds you: which of the two?",
			"Needs you:\n- pick A or B?",
		]) {
			expect(askedOnlyByClosing(reply), reply).toBe(false);
		}
	});

	it("is one whose mark says nothing, over the question it ends on", () => {
		expect(
			askedOnlyByClosing("Needs you: nothing yet.\n\nShall I go on?"),
			"a mark that asks nothing leaves the closing question the only ask",
		).toBe(true);
	});

	it("is none that ends on no question, or says how it ended", () => {
		for (const reply of [
			"Step 3 of 5, tests green.",
			"Is it live? Yes, I checked the health page.",
			"Fixed.\n\n## What changed?\n\n- the token\n- the guard",
			"Step 3 of 5.\n\n> where are we at?",
			"Waiting: 09:00, then ask whether B opens or waits?",
			"Blocked: which of the two?",
			"",
		]) {
			expect(askedOnlyByClosing(reply), reply).toBe(false);
		}
	});
});
