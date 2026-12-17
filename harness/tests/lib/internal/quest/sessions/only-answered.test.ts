import { describe, expect, it } from "vitest";
import { automatedText } from "../../../../../lib/internal/automated.ts";
import { withoutAnswers } from "../../../../../lib/internal/quest/sessions/only-answered.ts";
import { RESUMED_TEXT } from "../../../../../lib/mesh/steer.ts";

/** A log's entry holding `content` as a user's message. */
const user = (content: string) => ({
	type: "message",
	message: { role: "user", content },
});

/** A log's entry holding `text` as a reply that called no tool. */
const reply = (text: string) => ({
	type: "message",
	message: { role: "assistant", content: [{ type: "text", text }] },
});

/** A line the person writes that takes work up. */
const THEIRS = user("and mend the far gate too");

/** A reply that ends asking them, as a session marks one. */
const ASKS = reply(
	"The gate is red.\n\nNeeds you: which of the two gates to mend first\nOptions: the near one, or the far one\nI'd choose: the near one",
);

/** What the harness says to a session under its own header. */
const HARNESS = user(automatedText("a peer answered", "the gate is green"));

/** The words the launcher's frame puts over a line of theirs. */
const framed = (words: string) =>
	user(
		`[Joel is asking from outside this window: answer first, in a line or two, then do what is asked.]\n\n${words}`,
	);

describe("a log without the person's lines that only answered its session", () => {
	it("keeps a line of theirs that no ask of the session's stood before", () => {
		const log = [reply("The gate is green."), THEIRS];

		expect(withoutAnswers(log)).toEqual(log);
	});

	it("leaves out a line that follows a reply marked as needing them", () => {
		expect(withoutAnswers([ASKS, user("the near one")])).toEqual([ASKS]);
	});

	it("leaves out a line that follows a run ended blocked on them", () => {
		const blocked = reply("Blocked: the login is theirs to give");

		expect(withoutAnswers([blocked, user("done, try now")])).toEqual([blocked]);
	});

	it("keeps the line after their answer, which the ask no longer stands before", () => {
		const log = [ASKS, user("the near one"), reply("Mended."), THEIRS];

		expect(withoutAnswers(log)).toEqual([ASKS, reply("Mended."), THEIRS]);
	});

	it("reads an ask as standing through a reply to the harness that ends unmarked", () => {
		const log = [ASKS, HARNESS, reply("Noted the peer's answer.")];

		expect(withoutAnswers([...log, user("the far one")])).toEqual(log);
	});

	it("keeps a line once the session said nothing needs them", () => {
		const log = [
			ASKS,
			HARNESS,
			reply("Needs you: nothing, a peer chose"),
			THEIRS,
		];

		expect(withoutAnswers(log)).toEqual(log);
	});

	it.each(["Done: both gates mended", "Waiting: the gate's run"])(
		"keeps a line once a run ended «%s» after one that ended blocked",
		(ending) => {
			const log = [reply("Blocked: a login"), HARNESS, reply(ending), THEIRS];

			expect(withoutAnswers(log)).toEqual(log);
		},
	);

	it("leaves out an answer picked from their look list", () => {
		const picked = user(
			'[The person answered from outside this window what this session put on their look list, "Keep the bar?". They picked: Keep It. Act on it, and take nothing back: the look is already off their list.]',
		);

		expect(withoutAnswers([reply("Laid a look."), picked])).toEqual([
			reply("Laid a look."),
		]);
	});

	it("leaves out a plain yes, typed or under the launcher's frame", () => {
		const log = [reply("The merge is held on a row.")];

		expect(withoutAnswers([...log, user("yes, do it")])).toEqual(log);
		expect(withoutAnswers([...log, framed("go ahead")])).toEqual(log);
	});

	it("keeps a yes that says more than yes", () => {
		const log = [reply("Held."), framed("yes, and mend the far gate too")];

		expect(withoutAnswers(log)).toEqual(log);
	});

	it("reads their resuming a session as no line of theirs and no answer", () => {
		const log = [ASKS, user(RESUMED_TEXT), user("the near one"), THEIRS];

		expect(withoutAnswers(log)).toEqual([ASKS, user(RESUMED_TEXT), THEIRS]);
	});

	it("keeps what is no line of theirs, whatever stood before it", () => {
		const log = [ASKS, HARNESS, { type: "custom", customType: "note" }];

		expect(withoutAnswers(log)).toEqual(log);
	});
});
