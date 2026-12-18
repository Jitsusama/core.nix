/**
 * With its person here, a question a session asked them stands
 * through a run no line of theirs was written to it began.
 *
 * While they are away such a run leaves the question standing
 * (question-stands-through-a-peer-reply.test.ts). With them at their
 * keys a `Done:` or `Waiting:` at the end of a reply to a peer still
 * took it back, though the ruling names the run and not their
 * absence: an ask leaves its person's list by their act, or by its
 * session taking it back in words that say so of that ask (ruled 18
 * December 2026).
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { QUESTION_STOOD_ENTRY } from "../../../../extensions/away-workflow/question-stands.ts";
import { isAway } from "../../../../lib/internal/away/state.ts";
import { absentDesk, clearDesk, leaveDesk } from "../support/absent-desk.ts";
import {
	ASKED,
	DONE,
	LINE,
	OVER_DONE,
	TO_PEER,
	takesItBackWhereSaid,
	WAITING,
} from "../support/asked-then-a-peer.ts";

let session: ReturnType<typeof absentDesk>;

/** What the log says of each run a question stood through. */
const stood = () => session.logged(QUESTION_STOOD_ENTRY);

// The session asks its person something, and they stay at their keys.
beforeEach(async () => {
	clearDesk();
	session = absentDesk();
	await session.fire("session_start");
	await session.ends(ASKED);
});

afterEach(async () => {
	await session.fire("session_shutdown");
	session.off();
	leaveDesk();
});

describe("a run a peer's message began, their person here and a question standing", () => {
	it("stands asked on their list before the peer writes", () => {
		expect(isAway(), "their person is away").toBe(false);
		expect(session.stands()).toEqual([["question", LINE]]);
	});

	it.each([
		["Waiting:", WAITING],
		["Done:", DONE],
	])(
		"leaves the question on their list where its reply ends %s with no word of the question",
		async (_how, text) => {
			const before = session.events("question");

			await session.ends(text);

			expect(session.stands()).toEqual([["question", LINE]]);
			expect(session.events("question"), "neither ended nor said anew").toBe(
				before,
			);
		},
	);

	it("leaves it where the reply ends unmarked, sending nothing back, as before", async () => {
		await session.ends(TO_PEER);

		expect(session.stands()).toEqual([["question", LINE]]);
		expect(session.sentBack()).toBe(0);
	});

	takesItBackWhereSaid(() => session);

	it("says in the log each run the question stood through, how it ended and that they were here", async () => {
		await session.ends(TO_PEER);
		await session.ends(DONE);
		await session.ends(OVER_DONE);

		expect(stood()).toEqual([
			{ asked: LINE, ended: "unmarked", here: true },
			{ asked: LINE, ended: "done", here: true },
		]);
	});
});

describe("the reply to a line of theirs written to the question, their person here", () => {
	it.each([
		["Done:", DONE],
		["unmarked", TO_PEER],
	])("ends the question where it ends %s, as before", async (_how, text) => {
		session.talks();

		await session.ends(text);

		expect(session.stands()).toEqual([]);
		expect(stood(), "no run it stood through").toEqual([]);
	});
});
