import { describe, expect, it } from "vitest";
import { automatedText } from "../../../../../lib/internal/automated.ts";
import {
	readForClose,
	wroteBy,
} from "../../../../../lib/internal/quest/sessions/only-answered.ts";
import { RESUMED_TEXT } from "../../../../../lib/mesh/steer.ts";

/** When the lines of these cases were written. */
const AT = "2026-12-17T21:10:05.000Z";

/** A log's entry holding `content` as a user's message. */
const user = (content: string) => ({
	type: "message",
	timestamp: AT,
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

/** An answer picked from their look list, as its session reads it. */
const PICKED = user(
	'[The person answered from outside this window what this session put on their look list, "Keep the bar?". They picked: Keep It. Act on it, and take nothing back: the look is already off their list.]',
);

/** Whether a log holds the line of theirs that takes work up. */
const holdsTheirs = (log: readonly unknown[]) => log.includes(THEIRS);

describe("a log read for a close, without the lines that only answered its session", () => {
	it("keeps a line of theirs that no ask of the session's stood before", () => {
		const log = [reply("The gate is green."), THEIRS];

		expect(readForClose(log)).toEqual({
			without: log,
			leftOut: [],
			afterAsk: [],
		});
	});

	it.each([
		["yes, do it", "yes"],
		["no, leave it", "no"],
	])("leaves out «%s» said to a reply marked as needing them", (words, as) => {
		const read = readForClose([ASKS, framed(words)]);

		expect(read.without).toEqual([ASKS]);
		expect(read.leftOut).toEqual([{ at: Date.parse(AT), as }]);
	});

	it("leaves out a plain yes that follows a run ended blocked on them", () => {
		const blocked = reply("Blocked: the login is theirs to give");

		expect(readForClose([blocked, user("go ahead")]).without).toEqual([
			blocked,
		]);
	});

	it("keeps other words said after an ask, and says they came after one", () => {
		const words = user("the near one, and mend the far gate too");

		const read = readForClose([ASKS, words]);

		expect(read.without).toEqual([ASKS, words]);
		expect(read.afterAsk).toEqual([words]);
		expect(read.leftOut).toEqual([]);
	});

	it("keeps a plain yes no ask stood before, as a line of theirs like any other", () => {
		const log = [reply("I could mend the far gate too."), user("yes, do it")];

		expect(readForClose(log)).toEqual({
			without: log,
			leftOut: [],
			afterAsk: [],
		});
	});

	it("reads the ask as answered by their line, so the next is a line like any other", () => {
		const log = [ASKS, user("yes"), reply("Mended."), user("yes")];

		const read = readForClose(log);

		expect(read.without).toEqual([ASKS, reply("Mended."), user("yes")]);
		expect(read.afterAsk).toEqual([]);
	});

	it("reads an ask as standing through a reply to the harness that ends unmarked", () => {
		const log = [ASKS, HARNESS, reply("Noted the peer's answer.")];

		expect(readForClose([...log, user("no")]).without).toEqual(log);
	});

	it("reads no ask as standing once the session said nothing needs them", () => {
		const log = [ASKS, reply("Needs you: nothing, a peer chose"), user("ok")];

		expect(readForClose(log)).toEqual({
			without: log,
			leftOut: [],
			afterAsk: [],
		});
	});

	it.each(["Done: both gates mended", "Waiting: the gate's run"])(
		"reads no ask as standing once a run ended «%s» after one that ended blocked",
		(ending) => {
			const log = [reply("Blocked: a login"), reply(ending), user("ok")];

			expect(readForClose(log).leftOut).toEqual([]);
		},
	);

	it("leaves out an answer picked from their look list, whatever stood before", () => {
		const read = readForClose([reply("Laid a look."), PICKED]);

		expect(read.without).toEqual([reply("Laid a look.")]);
		expect(read.leftOut).toEqual([{ at: Date.parse(AT), as: "pick" }]);
	});

	it("reads their resuming a session as no line of theirs and no answer", () => {
		const log = [ASKS, user(RESUMED_TEXT), user("yes")];

		expect(readForClose(log).without).toEqual([ASKS, user(RESUMED_TEXT)]);
	});
});

describe("how a log read for a close says the person wrote in it", () => {
	it("says they wrote where a line of theirs stands that followed no ask", () => {
		const read = readForClose([ASKS, user("the near one"), THEIRS]);

		expect(wroteBy(read, holdsTheirs)).toBe("wrote");
	});

	it("says they wrote after an ask, and when, where only such words hold it", () => {
		const read = readForClose([ASKS, user("the near one")]);

		expect(wroteBy(read, (log) => log.length > 1)).toEqual({
			afterAsk: Date.parse(AT),
		});
	});

	it("says nothing where the log holds no line of theirs once answers are out", () => {
		const read = readForClose([ASKS, user("yes")]);

		expect(wroteBy(read, (log) => log.length > 1)).toBeUndefined();
	});
});
