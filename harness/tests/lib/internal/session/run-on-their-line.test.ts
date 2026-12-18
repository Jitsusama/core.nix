/**
 * Whether the run under way in a session is on a line of the
 * person's: what makes a hypha made in it theirs.
 */

import { describe, expect, it } from "vitest";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { ROLLOVER_RECORD } from "../../../../lib/internal/session/rollover.ts";
import { runOnTheirLine } from "../../../../lib/internal/session/run-on-their-line.ts";

/** A line a log keeps as a user's, typed or handed by the harness. */
const typed = (text: string) => ({
	type: "message",
	timestamp: "2026-12-18T02:40:00.000Z",
	message: { role: "user", content: text },
});

/** A turn the harness began, under its header. */
const automated = typed(automatedText("background work is reporting", "j1"));

/** A message of the session's that ended as `stopReason` says. */
const said = (stopReason: string) => ({
	type: "message",
	message: {
		role: "assistant",
		stopReason,
		content: [{ type: "text", text: "The gate is mended." }],
	},
});

/** What a tool answered, as a log keeps it. */
const answered = { type: "message", message: { role: "toolResult" } };

/** What a log that rolled from another keeps of the roll. */
const rolled = {
	type: "custom",
	customType: ROLLOVER_RECORD,
	data: { parentSession: "older.jsonl", parentLeaf: "m9", carried: {} },
};

/** Whether a log's run under way is on a line of theirs, no words handed at its start. */
const theirs = (log: readonly unknown[]) => runOnTheirLine(log, [], false);

describe("the run under way in a session", () => {
	it("is on a line of theirs where their newest line began it and nothing has ended it", () => {
		const log = [typed("mend the far gate"), said("toolUse"), answered];

		expect(theirs(log), "the run their line began").toBe(true);
	});

	it("is on a line of theirs where they typed into a run the harness began", () => {
		const log = [automated, said("toolUse"), typed("and the near gate")];

		expect(theirs(log), "a run their line came into").toBe(true);
	});

	it.each(["stop", "error", "aborted", "length"])(
		"is on no line of theirs once the run their line began ended as %s",
		(ended) => {
			const log = [typed("mend the far gate"), said(ended), automated];

			expect(theirs([...log, said("toolUse")]), "a later run").toBe(false);
		},
	);

	it("is on no line of theirs where the harness began a turn after their line, though no message ended the run before", () => {
		const log = [typed("mend the far gate"), said("toolUse"), automated];

		expect(theirs(log), "a turn the harness began").toBe(false);
	});

	it("is on no line of theirs where they typed none", () => {
		expect(theirs([automated, said("toolUse")]), "no line").toBe(false);
	});

	it("is read as theirs where the log rolled and holds neither a line of theirs nor the end of a run, since the log it left may hold the line that began this one", () => {
		const log = [said("toolUse"), answered, rolled, said("toolUse")];

		expect(theirs(log), "a run begun before the roll").toBe(true);
	});

	it("is on no line of theirs in a log that rolled once a run has ended in it", () => {
		const log = [rolled, said("stop"), automated, said("toolUse")];

		expect(theirs(log), "a run begun in this log").toBe(false);
	});
});
