/**
 * Whether the newest line the person typed in a session has no
 * finished reply: what alone holds the end of work a cell asked for.
 */

import { describe, expect, it } from "vitest";
import {
	lineWordOf,
	newestLineUnanswered,
} from "../../../../lib/internal/session/line-unanswered.ts";

/** A line the person typed, as a log keeps it. */
const typed = (text: string) => ({
	type: "message",
	timestamp: "2026-12-18T02:40:00.000Z",
	message: { role: "user", content: text },
});

/** A message of the session's that ended as `stopReason` says. */
const said = (stopReason: string, text = "The gate is mended.") => ({
	type: "message",
	message: {
		role: "assistant",
		stopReason,
		content: [{ type: "text", text }],
	},
});

/** What a tool answered, as a log keeps it. */
const answered = { type: "message", message: { role: "toolResult" } };

/** Whether a log's newest line of theirs has no finished reply, no words handed at its start. */
const unanswered = (log: readonly unknown[]) =>
	newestLineUnanswered(log, [], false);

describe("the newest line the person typed in a session", () => {
	it("is answered where the run it began ended on a finished reply", () => {
		const log = [typed("mend the far gate"), said("toolUse"), answered];

		expect(unanswered([...log, said("stop")]), "a finished reply").toBe(false);
	});

	it("is not read as unanswered while the run it began is still going", () => {
		const log = [typed("mend the far gate"), said("toolUse"), answered];

		expect(unanswered(log), "the run that asks is its own").toBe(false);
	});

	it("has no finished reply where nothing of the session's follows it", () => {
		const log = [
			typed("mend the far gate"),
			said("stop"),
			typed("and the near"),
		];

		expect(unanswered(log), "its run never began").toBe(true);
	});

	it("has no finished reply where its run failed, was stopped or ended on no words", () => {
		for (const ended of [said("error"), said("aborted"), said("stop", " ")]) {
			const log = [typed("mend the far gate"), said("toolUse"), ended];

			expect(unanswered(log), `ended ${ended.message.stopReason}`).toBe(true);
		}
	});

	it("is answered where a later line of theirs was, whatever became of an earlier one", () => {
		const log = [
			typed("mend the far gate"),
			said("aborted"),
			typed("mend the near gate"),
			said("stop"),
		];

		expect(unanswered(log), "they were there after it").toBe(false);
	});

	it("is none where they typed no line", () => {
		expect(unanswered([said("stop")]), "no line of theirs").toBe(false);
	});
});

describe("the one word a log says of the person's lines", () => {
	it("is never where it holds no line of theirs", () => {
		expect(lineWordOf([said("stop")], [], false)).toBe("never");
	});

	it("is answered where their newest line has a finished reply", () => {
		const log = [typed("mend the far gate"), said("stop")];

		expect(lineWordOf(log, [], false)).toBe("answered");
	});

	it("is unanswered where it has none", () => {
		const log = [typed("mend the far gate"), said("error")];

		expect(lineWordOf(log, [], false)).toBe("unanswered");
	});
});
