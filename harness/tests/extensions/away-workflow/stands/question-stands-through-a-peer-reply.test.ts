/**
 * While its person is away, a question a session asked them stands
 * through a run no line of theirs began.
 *
 * A `Done:` or `Waiting:` at the end of any run took a standing
 * question back, whoever began the run, and an absence makes every
 * run end on one of three words: a reply to a peer that said nothing
 * of the question ended it. An ask leaves its person's list by their
 * act, or by its session taking it back in words that say so of that
 * ask (ruled 18 December 2026).
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { saysAskOver } from "../../../../extensions/away-workflow/asking.ts";
import {
	freshCarryOn,
	TAKEN_BACK_ENTRY,
	takeBackOnNothingLeft,
} from "../../../../extensions/away-workflow/carry-on.ts";
import {
	type Absence,
	afterRun,
	freshMemory,
} from "../../../../extensions/away-workflow/keep-going.ts";
import { QUESTION_STOOD_ENTRY } from "../../../../extensions/away-workflow/question-stands.ts";
import { AWAY_TOOL } from "../../../../extensions/away-workflow/tool-words.ts";
import { isAway } from "../../../../lib/internal/away/state.ts";
import { absentDesk, clearDesk, leaveDesk } from "../support/absent-desk.ts";

const LINE = "say which of the two roads.";
const ASKED = `There are two roads.\n\nNeeds you: ${LINE}`;
const TO_PEER = "Told the peer where its branch stands.";
const WAITING = `${TO_PEER}\n\nWaiting: on the peer's answer to my question.`;
const DONE = `${TO_PEER}\n\nDone: the peer has what it asked for.`;
const NOTHING = `${TO_PEER}\n\nNeeds you: nothing, the peer chose the road.`;
const OVER_WAITING =
	"The peer chose the road.\n\nWaiting: no longer asked, the peer chose the road; on its merge.";
const OVER_DONE =
	"The peer chose the road.\n\nDone: no longer asked, the peer chose the road and the work is out.";

let session: ReturnType<typeof absentDesk>;

/** What the log says of each run a question stood through. */
const stood = () => session.logged(QUESTION_STOOD_ENTRY);

// The session asks its person something, and then they leave.
beforeEach(async () => {
	clearDesk();
	session = absentDesk();
	await session.fire("session_start");
	await session.ends(ASKED);
	await session.leaves();
});

afterEach(async () => {
	await session.fire("session_shutdown");
	session.off();
	leaveDesk();
});

describe("a run a peer's message began, their person away and a question standing", () => {
	it("stands asked on their list before the peer writes", () => {
		expect(isAway(), "their person is away").toBe(true);
		expect(session.stands()).toEqual([["question", LINE]]);
	});

	it("leaves the question on their list where its reply ends Waiting: with no word of the question", async () => {
		const before = session.events("question");

		await session.ends(WAITING);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.events("question"), "neither ended nor said anew").toBe(
			before,
		);
	});

	it("leaves it where the reply ends Done: with no word of the question", async () => {
		await session.ends(DONE);

		expect(session.stands()).toEqual([["question", LINE]]);
	});

	// A question leaves the session its other work, as a block does not.
	it("sends the reply back where it ends unmarked, as any run is, the question standing and named", async () => {
		await session.ends(TO_PEER);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.sentBack()).toBe(1);
		expect(session.lastSentBack()).toContain(
			`A question of yours stands on the person's list: "${LINE}"`,
		);
	});

	it("takes the question back where a Waiting: line says it is asked no longer, and says so in the log", async () => {
		await session.ends(OVER_WAITING);

		expect(session.stands()).toEqual([]);
		expect(session.logged(TAKEN_BACK_ENTRY)).toEqual([
			{
				asked: LINE,
				by: "Waiting: no longer asked, the peer chose the road; on its merge.",
			},
		]);
	});

	it("takes it back where a Done: line says so", async () => {
		await session.ends(OVER_DONE);

		expect(session.stands()).toEqual([]);
	});

	it("takes it back on a last line Needs you: nothing, as before", async () => {
		await session.ends(NOTHING);

		expect(session.stands()).toEqual([]);
		expect(stood()).toEqual([]);
	});

	it("says in the log each run the question stood through, and how that run ended", async () => {
		await session.ends(TO_PEER);
		await session.ends(WAITING);
		await session.ends(OVER_WAITING);

		expect(stood()).toEqual([
			{ asked: LINE, ended: "unmarked" },
			{ asked: LINE, ended: "waiting" },
		]);
	});
});

describe("a run their own words began, their person away and a question standing", () => {
	it("takes the question back where its reply ends Waiting:, as before", async () => {
		session.talks();

		await session.ends(WAITING);

		expect(isAway(), "their words from the launcher end no absence").toBe(true);
		expect(session.stands()).toEqual([]);
		expect(stood()).toEqual([]);
	});

	it("is sent back as any run is where its reply ends unmarked", async () => {
		session.talks();

		await session.ends(TO_PEER);

		expect(session.sentBack()).toBe(1);
	});
});

describe("what a session is told as a run starts, their person away and a question standing", () => {
	it("is its question's line and how a reply to a peer is held to it, once", async () => {
		const first = await session.told();
		const second = await session.told();

		expect(first).toHaveLength(1);
		expect(first[0]).toContain("The user is away");
		expect(first[0]).toContain(
			`A question of yours stands on the person's list: "${LINE}"`,
		);
		expect(first[0]).toContain("leaves the question standing");
		expect(first[0]).toContain("only where that line says `no longer asked`");
		expect(second, "said once while it stands").toEqual([]);
	});

	it("is that they are away alone once the question is taken back", async () => {
		await session.told();
		await session.ends(OVER_DONE);

		const after = await session.told();

		expect(after).toHaveLength(1);
		expect(after[0]).toContain("The user is away");
		expect(after[0]).not.toContain(LINE);
	});
});

describe("the words that take a standing question back", () => {
	it.each([
		"Waiting: no longer asked, the peer chose the road; on its merge.",
		"Done: the peer chose the road, so that is no longer asked.",
		"**Done:** No longer asked: the work is out.",
	])("are read on a Done: or Waiting: last line: %j", (last) => {
		const over = saysAskOver(`Answered the peer.\n\n${last}`);

		expect(over, "read as the question's end").toBe(true);
	});

	it.each([
		["a Waiting: line that says nothing of it", WAITING],
		["a Done: line that says nothing of it", DONE],
		["the words above the last line", `No longer asked.\n\n${WAITING}`],
		["the words on no ending", "The road is no longer asked."],
		["a Blocked: line", "Blocked: no longer asked of the peer, on the go."],
	])("are not read in %s", (_what, text) => {
		expect(saysAskOver(text), "read as the question's end").toBe(false);
	});

	it("are taught by the away tool in one line, as the reader takes them", () => {
		const taught = AWAY_TOOL.promptGuidelines.filter((one) =>
			one.includes("no longer asked"),
		);
		const literal = /`(no longer asked)`/.exec(taught[0] ?? "")?.[1] ?? "";

		expect(taught).toHaveLength(1);
		expect(taught[0]).toMatch(/^While away, a question of yours /);
		expect(taught[0]).toContain("leaves the question standing");
		expect(
			saysAskOver(`Waiting: ${literal}, a peer answered it.`),
			"the taught words, read as the question's end",
		).toBe(true);
	});
});

describe("what a reply takes back of a question held through its run", () => {
	/** Wants over one question, and how often it was taken back. */
	const wants = (standing: { said: string; answered?: true } | undefined) => {
		let taken = 0;
		return {
			taken: () => taken,
			takeBack() {
				taken += 1;
			},
			standing: () => standing,
		};
	};

	it.each([
		["Waiting:", WAITING],
		["Done:", DONE],
	])(
		"is nothing where it ends %s with no word of the question",
		(_how, text) => {
			const wanting = wants({ said: LINE });

			const took = takeBackOnNothingLeft(text, wanting, freshCarryOn(), true);

			expect(took).toBeUndefined();
			expect(wanting.taken()).toBe(0);
		},
	);

	it("is the question where its last line says it is asked no longer", () => {
		const wanting = wants({ said: LINE });

		const took = takeBackOnNothingLeft(
			OVER_DONE,
			wanting,
			freshCarryOn(),
			true,
		);

		expect(took?.asked).toBe(LINE);
		expect(wanting.taken()).toBe(1);
	});

	it("is no reply listed as answering them unseen, as the mark takes none", () => {
		const wanting = wants({ said: "Answered you: the road.", answered: true });

		takeBackOnNothingLeft(OVER_DONE, wanting, freshCarryOn(), true);

		expect(wanting.taken()).toBe(0);
	});

	it("is the question on a Done: line where it is not held, as before", () => {
		const wanting = wants({ said: LINE });

		takeBackOnNothingLeft(DONE, wanting, freshCarryOn());

		expect(wanting.taken()).toBe(1);
	});
});

describe("what is sent back to a run that settles while a question stands, no line of theirs having begun it", () => {
	const ABSENCE: Absence = {
		since: "2026-10-12T22:00:00.000Z",
		held: 0,
		wakers: [],
		question: LINE,
	};
	const ran = (lastText: string, toolCalls = 1) => ({
		lastText,
		toolCalls,
		aborted: false,
	});
	const NAMED = `A question of yours stands on the person's list: "${LINE}"`;

	it("names the question where its reply ends unmarked", () => {
		const verdict = afterRun(ran(TO_PEER), ABSENCE, freshMemory());

		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain(NAMED);
		expect(text).toContain("did not end with a `Done:`");
	});

	it("names it where a Waiting: has nothing set to wake it", () => {
		const verdict = afterRun(ran(WAITING), ABSENCE, freshMemory());

		const text = verdict.kind === "nudge" ? verdict.text : "";
		expect(text).toContain(
			"You ended with Waiting:, but nothing is set to wake",
		);
		expect(text).toContain(NAMED);
	});

	it("rests on a Done: that says nothing of the question as any run does", () => {
		expect(afterRun(ran(DONE), ABSENCE, freshMemory())).toEqual({
			kind: "rest",
			why: "done",
		});
	});

	it.each([
		["the mark that takes the question back", NOTHING],
		["a line that says it is asked no longer", OVER_WAITING],
	])("names no question where its reply ends on %s", (_how, text) => {
		const verdict = afterRun(ran(text), ABSENCE, freshMemory());

		expect(verdict.kind).toBe("nudge");
		expect(verdict.kind === "nudge" ? verdict.text : "").not.toContain(
			"A question of yours stands",
		);
	});

	it("names none where no question stands", () => {
		const { question: _none, ...absence } = ABSENCE;

		const verdict = afterRun(ran(TO_PEER), absence, freshMemory());

		expect(verdict.kind === "nudge" ? verdict.text : "").not.toContain(
			"A question of yours stands",
		);
	});
});
