/**
 * What the away tool teaches of the line that says a reply needs the
 * person.
 *
 * Joel, 8 December: sessions that had saved a Slack draft ended their
 * replies "Needs you: send the draft from your Slack drafts" and laid
 * a row on his list for it. "i didn't ask, you need to"; "stop
 * blocking on me". A draft saved for him is his to send when he
 * likes, and nothing waits on it: the session says once where it is
 * and goes on.
 *
 * 15 December: only that line lists a session as needing him. A
 * question a reply merely ends on lists nothing and rings nothing.
 * And a step a session can undo asks him nothing: it is taken, and
 * he is told after.
 */

import { describe, expect, it } from "vitest";
import {
	askIn,
	askPartsIn,
	needsNothing,
} from "../../../extensions/away-workflow/asking.ts";
import { AWAY_TOOL } from "../../../extensions/away-workflow/tool-words.ts";

describe("what the away tool teaches of a message saved as a draft", () => {
	const taught = AWAY_TOOL.promptGuidelines.filter((line) =>
		line.includes("saved as a draft"),
	);

	it("says in one line of its own that it is the person's to send when they like", () => {
		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(
			/^A message saved as a draft for the user to send \(a Slack draft, a mail draft or any other tool's; not a review's draft\) is theirs to send when they like, away or not: /,
		);
	});

	// The same day, of a mail draft: nothing named it, so a session
	// could still end on "send the email draft". The ruling covers any
	// message written for him to send, said once as the run ends, with
	// that nothing was sent, and never asked after.
	//
	// A second council: "say it in the reply that ends the run, and
	// carry on" asked for two things in an order that can't hold.
	it("carries on first, and says once, as the run ends, where it is and that nothing was sent", () => {
		expect(taught[0]).toContain(
			": carry on by a road of your own, and say once, in the reply that ends the run, where it is and that nothing was sent.",
		);
	});

	// The same council: with everything left needing the draft's answer,
	// an away run had no ending it was let use. `Blocked:` is forbidden
	// here, a `Waiting:` on a reply nothing wakes is sent back to end
	// `Blocked:`, and `Done:` was taught as the goal met. `Done:` is the
	// one the run rests on, so the words name it.
	it("never asks after it, and leaves undone what needs its answer, saying so on the ending an away run rests on", () => {
		expect(taught[0]).toContain(
			"Never ask later whether it was sent; work that needs its answer stays undone, and the reply says so: while away, on a `Done:` line that names what is left.",
		);
	});

	// A council, 8 December: taught beside `Needs you:` alone, an away run
	// could still end `Blocked:` on it, or on a question about it, and
	// each of those lists the session as needing him.
	it("names every ending that would list the session as needing them", () => {
		expect(taught[0]).toMatch(
			/never a `Needs you:` line, a `Blocked:` line or a closing question\. A review's draft /,
		);
	});

	// The same council: "a draft" is also a draft pull request and a
	// review's draft, and a review's draft is no message of his to send.
	// With "any other tool's" beside it, the words leave that one out by
	// name.
	it("speaks of a message, not of every draft, and leaves a review's draft out by name", () => {
		const others = AWAY_TOOL.promptGuidelines.filter(
			(line) => /\bdraft\b/.test(line) && !line.includes("message saved"),
		);

		expect(others).toEqual([]);
		expect(taught[0]).toContain("not a review's draft)");
	});

	// This is the one line of a review every session reads, whether or
	// not it loads the review guide, so it says the whole rule (his
	// words of 14 December): a review he asked for, "you should never
	// be blocked on me to post reviews you are confident in"; one he
	// asked to see, "it should wait on me"; one he was not expecting,
	// "i should be prompted before posting".
	it("says whose review is published once confident, what makes it wait and what is said first", () => {
		expect(taught[0]).toMatch(
			/ A review's draft is no such message: one the user asked for is published with review_draft once you are confident in it, unless their own line, said to you or passed on to you word for word, with its time, by the session they said it to, asked to see it before it is posted; a review the user did not ask for is said to them before it is posted\.$/,
		);
	});
});

// Joel, 28 November: "fuck asking me meaningless qusitions you should
// be able to answer. we have a mycelium, use it to figure that out".
// The harness sends an ask's first line back once (settle-first.ts),
// and the line a session reads as it starts says why, so the run it
// costs is seldom spent.
describe("what the away tool teaches of settling what is the session's own first", () => {
	const taught = AWAY_TOOL.promptGuidelines.filter((line) =>
		line.startsWith("Before a `Needs you:` line"),
	);

	it("says in one line where to look before asking, the network among them", () => {
		expect(taught).toHaveLength(1);
		expect(taught[0]).toContain(
			"look for the answer in your records, the skills and the repository's guide, put what you can't find to the network (mesh_send to need)",
		);
	});

	it("says a first ask is sent back once, and reaches them said again", () => {
		expect(taught[0]).toMatch(
			/An ask's first `Needs you:` line is sent back to you once to be weighed so; said again, it reaches them as you write it\.$/,
		);
	});
});

// Joel, 15 December, of the page that says only what waits on him
// rings: "let's build it and iterate as we go along". A reply that
// closed on a question listed its session and rang, so the line that
// teaches the mark says the mark alone lists, and what goes on it.
describe("what the away tool teaches of an ask work can't go on without", () => {
	const taught = AWAY_TOOL.promptGuidelines.filter((line) =>
		line.includes("end the reply with a line starting `Needs you:`"),
	);

	// A session that goes on with other work while one thing waits on
	// its person marks that one thing, or it would reach no list at all.
	it("says in one line of its own that the mark is for what work can't go on without, though other work goes on", () => {
		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(
			/^When the user is not away and work of yours can't go on without their go, choice or answer, whether or not other work goes on meanwhile, end the reply with a line starting `Needs you:` /,
		);
	});

	// The page's five parts of a question put to him: what it is, what
	// led to it, its answers, the one recommended and what it holds up.
	// His words, 14 December, of a choice put to him: "that I have the
	// context needed to handle it in that dialog".
	// Said in prose, none of sixty asks read from the week to 15
	// December held every part, and nothing could show a part where
	// the question is shown. So each has its label and its own line,
	// and the mark's line says the question alone.
	it("says the ask whole, each part on a labelled line under the mark, so it can be answered where it is read", () => {
		expect(taught[0]).toContain(
			"that says only what is being decided and, directly under it and ending the reply, what makes the ask whole, each on a line of its own that opens with its label: `Led to it:`, `Holds up:` and, where there is a choice, `Options:`, with where each leads, and `I'd choose:`.",
		);
	});

	// Other rules, and the mesh's, speak of "a last line starting
	// `Needs you:`". Read beside lines under the mark, a session would
	// write it both ways, so the line says the two are one thing.
	it("says the labelled lines are part of the mark's line, so no rule that names a last line contradicts it", () => {
		expect(taught[0]).toContain(
			"Those lines are part of the `Needs you:` line: a rule that speaks of a last line starting `Needs you:` means the mark with them under it.",
		);
	});

	// What it teaches is what the reader lifts: each label it names is
	// read as that part, and the mark's line stays the question.
	it("teaches the labels the reader lifts", () => {
		const reply = [
			"Both build.",
			"",
			"Needs you: pick the first or the second.",
			"Led to it: the two can't both ship this week.",
			"Options: the first, which ships Friday; the second, which waits a week.",
			"I'd choose: the first.",
			"Holds up: the release notes.",
		].join("\n");
		expect(askIn(reply)).toBe("pick the first or the second.");
		expect(askPartsIn(reply)).toEqual({
			ledTo: "the two can't both ship this week.",
			options: "the first, which ships Friday; the second, which waits a week.",
			recommended: "the first.",
			holdsUp: "the release notes.",
		});
		for (const label of [
			"Led to it:",
			"Options:",
			"I'd choose:",
			"Holds up:",
		]) {
			expect(taught[0]).toContain(`\`${label}\``);
		}
	});

	it("says only the mark lists it, and that a closing question is listed nowhere and rings nothing", () => {
		expect(taught[0]).toContain(
			"In a session of theirs only that line lists it as needing them.",
		);
		expect(taught[0]).toMatch(
			/A closing question without it is listed nowhere and rings nothing: they read it only when they next come to the session, so close on one only where nothing waits on its answer\.$/,
		);
	});

	// No line may still teach that a question a reply ends on stands.
	it("teaches nowhere that a question a reply ended on stands", () => {
		expect(
			AWAY_TOOL.promptGuidelines.filter((line) =>
				line.includes("a question a reply ended on"),
			),
		).toEqual([]);
	});

	// What the line says lists a session is what the code reads as
	// asking, and what it says is listed nowhere is read as asking nothing.
	it("teaches what the reader takes as asking, and as not", () => {
		expect(
			askIn("Both build.\n\nNeeds you: pick the first or the second."),
		).toBe("pick the first or the second.");
		expect(askIn("Both build.\n\nShall I take the first?")).toBeUndefined();
	});
});

// The page Joel said to build on 15 December: "A session takes a step
// it can reverse without asking, and tells you after." It isn't
// stuck, so it doesn't ring. His words, 8 December, to a session
// holding a merge for his word: "fuck, stop blocking on me". No gate
// held that merge: the session judged it his to allow, as the line
// that teaches the mark let it, since a go is something work "can't
// go on without". So the leave is taught, with what still waits.
describe("what the away tool teaches of a step it can undo", () => {
	const taught = AWAY_TOOL.promptGuidelines.filter((line) =>
		line.includes("A step you can undo"),
	);

	it("says in one line of its own that it needs nobody's word, and is told after with what undoes it", () => {
		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(
			/^A step you can undo needs nobody's word, away or not: take it, and tell them after, in the reply that ends the run, what you did and what undoes it\./,
		);
	});

	// Going ahead means not asking him, never passing a gate, and only
	// for the session's own change: another's stays its writer's.
	it("names a merge of its own change, past the repository's own gate, where a revert undoes it", () => {
		expect(taught[0]).toContain(
			"A merge of a change you put up yourself is such a step where a revert undoes it, it goes through the repository's own gate (its checks, its required reviews, its merge queue) and you can show that merging releases nothing to production.",
		);
	});

	// Each of these lists the session as needing him, or leaves the
	// step untaken until he answers.
	it("names every way of making such a step wait on them", () => {
		expect(taught[0]).toContain(
			"Never ask their go for such a step: end on no `Needs you:` line, `Blocked:` line or closing question over one, and lay no ask, wait or look for one.",
		);
	});

	// The costly error is a release in his name he never saw, so a
	// merge the session can't show releases nothing is a release. It
	// is asked as any ask is, by the ending its run rests on.
	it("has a merge that deploys, or that it can't tell of, wait as a release", () => {
		expect(taught[0]).toContain(
			"What waits for their word, asked as any ask is (a `Needs you:` line, or `Blocked:` while away), is a release to production, which a merge is where the repository's guide or its pipeline says its trunk deploys, and any merge where you can't tell whether it does;",
		);
	});

	// Every council, fleet and machine a session starts spends some
	// money, and none of those waits on him: what waits is a purchase.
	it("has a purchase, anything in their name and what nothing undoes wait", () => {
		expect(taught[0]).toContain(
			"spending money, as a purchase or a paid plan; anything in their name, as a post, a message or an act on a change another put up, which stays its writer's to merge; and a step nothing undoes.",
		);
	});

	// A rule his machine or a repository's guide already gives,
	// narrower or wider, is his word and this line is not. Nor does
	// it unsay the lines beside it: a review he asked for is still
	// published, and a push to trunk is still not a plain push.
	it("passes no gate, and gives way to a rule that speaks of the step itself", () => {
		expect(taught[0]).toMatch(
			/ This passes no gate, and where the user, the repository's guide or another of these rules speaks of the step itself, narrower or wider, that wins\.$/,
		);
	});

	// The line on a push said a merge was as it had been, which read
	// beside this one would have a merge both go ahead and wait.
	it("is the one line that says what a merge waits on", () => {
		// The line on how a run ends names a merge as a thing a run may
		// rest on, which says nothing of whose go a merge needs.
		const others = AWAY_TOOL.promptGuidelines.filter(
			(line) =>
				/\bmerges?\b/.test(line) &&
				!line.includes("A step you can undo") &&
				!line.startsWith("While away, end a run only"),
		);

		expect(others).toHaveLength(1);
		expect(others[0]).toMatch(
			/nor is a post in the user's name or a go to production, which are as they were\. A merge goes by the rule on a step you can undo\.$/,
		);
	});
});

describe("what the away tool teaches of an ask that no longer needs them", () => {
	const line = AWAY_TOOL.promptGuidelines.find((one) =>
		one.includes("`Needs you: nothing`"),
	);

	const taught = AWAY_TOOL.promptGuidelines.filter((one) =>
		one.includes("Needs you: nothing"),
	);

	it("says in one line of its own what takes a standing ask back", () => {
		expect(taught).toHaveLength(1);
		expect(line).toMatch(/^With the user not away, an ask so listed stands /);
		expect(line).toContain("stands until they answer it");
		expect(line).toContain(
			"Only once that ask no longer needs them, as when a peer answered it, end a reply with the last line `Needs you: nothing`",
		);
	});

	// Read as "end any reply that needs nothing on the mark", the line
	// would teach the habit that wipes an ask nobody has read.
	it("says when not to write it, and what a reply meanwhile ends on", () => {
		expect(line).toContain("a reply to a peer while it stands ends unmarked");
		expect(line).toContain("A reply with no ask standing needs no such line");
		expect(line).toContain(
			"never write it while an ask of yours still waits on them",
		);
	});

	// A reply to their line that ends unmarked ends the ask (here.ts),
	// so the line must not teach that every unmarked reply keeps it.
	it("says a reply to their line keeps the ask only by ending on it again", () => {
		expect(line).toContain(
			"through every reply to a peer or to background work that ends unmarked",
		);
		expect(line).toContain(
			"A reply to a line of theirs that left the ask unanswered ends on its `Needs you:` line again, word for word, with the lines under it: ended unmarked, that reply is read as the ask answered.",
		);
	});

	it("says it ends no Blocked:", () => {
		expect(line).toContain(
			"It ends no `Blocked:`, which stands until they write or a run ends `Done:` or `Waiting:`",
		);
	});

	// The line it teaches, and the one with its reason, are ones the
	// code reads as taking an ask back.
	it("teaches a line the reader takes as its word", () => {
		const literal = /`(Needs you: nothing)`/.exec(line ?? "")?.[1] ?? "";

		expect(needsNothing(`Read it.\n\n${literal}`), "the taught line").toBe(
			true,
		);
		expect(
			needsNothing(`Read it.\n\n${literal}, a peer answered it.`),
			"with its reason after a comma",
		).toBe(true);
	});
});

describe("what the away tool teaches of a push of a branch", () => {
	const taught = AWAY_TOOL.promptGuidelines.filter((line) =>
		line.includes("push of a branch"),
	);

	// The person, 8 December, of a commit a session had kept back for
	// their word while they were away, with a wait laid on them over
	// it: "you don't ever need my permission to push a branch." No gate
	// held it; the session judged the push theirs to allow.
	it("says in one line of its own that it needs nobody's word, away or not", () => {
		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(
			/^A push of a branch to the remote its checkout fetches from needs nobody's word, away or not: push it, and say what went where\./,
		);
	});

	// Each of these lists the session as needing them, or leaves the
	// branch unpushed until they answer. A council, the same day: the
	// ask tool was left out, and "hold" read as overriding a gate.
	it("names every way of making one wait on them by its own judgement", () => {
		expect(taught[0]).toContain(
			"Never keep one back for the user by your own judgement, and never end on a `Needs you:` line, a `Blocked:` line or a closing question over one, or lay an ask, a wait or a look for one.",
		);
	});

	// The same council: a push a guard, a check or the remote refuses
	// had no word in the line, which read as leave to force it.
	it("leaves a refused push to its refusal", () => {
		expect(taught[0]).toContain(
			"A push that a tool or the remote refuses is done as its refusal says.",
		);
	});

	// The same council: the limits stood in the skill alone, and what
	// stays the person's was said by whether it was asked for, which
	// read as leave for the asked-for kind. It is said as what does
	// not change. A merge has had a line of its own since 15 December.
	it("leaves out a replacing push and a push to trunk, and gives leave for nothing else", () => {
		expect(taught[0]).toMatch(
			/A push that replaces what the remote holds, and a push to trunk, are not this; nor is a post in the user's name or a go to production, which are as they were\. A merge goes by the rule on a step you can undo\.$/,
		);
	});
});
