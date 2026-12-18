/**
 * Whether the person answered a reply that showed a rule's words, as
 * the session's own log says it.
 */
import { describe, expect, it } from "vitest";
import { answeredShown } from "../../../extensions/correction-capture/answered.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import { replied, typed } from "../../support/written-logs.ts";

const RULE = "Push the branch before the gate runs.";

/** A log entry dated `at`, a minute for each step. */
const dated = (entry: unknown, minute: number): unknown => ({
	...(entry as object),
	timestamp: new Date(Date.UTC(2026, 11, 18, 20, minute)).toISOString(),
});

/** What a tool answered, as a session's log keeps it. */
const toolSaid = (id: string, text: string): unknown => ({
	type: "message",
	id,
	message: { role: "toolResult", content: [{ type: "text", text }] },
});

/** The reading, of a log nothing handed its first words. */
const answered = (branch: readonly unknown[], words = RULE) =>
	answeredShown(branch, words, [], false);

describe("a rule the person answered", () => {
	it("is one a reply held whole, with a line of theirs straight after", () => {
		const branch = [
			typed("u1", "remember that"),
			replied("a1", `Here is the draft:\n- ${RULE}\nShall I file it?`),
			dated(typed("u2", "yes"), 5),
		];

		expect(answered(branch)).toEqual({
			at: Date.UTC(2026, 11, 18, 20, 5),
		});
	});

	it("is found though the reply wrapped its words over lines", () => {
		const branch = [
			replied("a1", "Draft: Push the branch\n  before the gate   runs."),
			typed("u1", "file it"),
		];

		expect(answered(branch)).toEqual({});
	});

	it("is none where no line of theirs follows the reply", () => {
		const branch = [typed("u1", "remember that"), replied("a1", RULE)];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where the reply held other words, or the rule in part", () => {
		const branch = [
			replied("a1", "Draft: Push the branch before the gate."),
			typed("u1", "yes"),
		];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where only a tool's answer held the rule", () => {
		const branch = [
			typed("u1", "remember that"),
			toolSaid("t1", `Drafted rules (not filed yet):\n- ${RULE}`),
			replied("a1", "I drafted one rule."),
			typed("u2", "yes"),
		];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where a tool answered between the reply and their line", () => {
		const branch = [
			replied("a1", RULE),
			toolSaid("t1", "a page a stranger wrote"),
			typed("u1", "carry on"),
		];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where the session said something else before their line", () => {
		const branch = [
			replied("a1", RULE),
			replied("a2", "The build is green."),
			typed("u1", "good"),
		];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where the line after it is the harness's, not theirs", () => {
		const branch = [
			typed("u1", "remember that"),
			replied("a1", RULE),
			typed("u2", automatedText("a job ended", "yes, file it")),
		];

		expect(answered(branch)).toBeUndefined();
	});

	it("is none where the only line after it is one a command line handed the start", () => {
		const branch = [replied("a1", RULE), typed("u1", "yes")];

		expect(answeredShown(branch, RULE, ["yes"], false)).toBeUndefined();
	});

	it("reads through entries that are no message", () => {
		const branch = [
			replied("a1", RULE),
			{ type: "custom", customType: "standing", data: {} },
			{ type: "custom_message", customType: "mesh", content: "a peer's fyi" },
			typed("u1", "yes"),
		];

		expect(answered(branch)).toEqual({});
	});

	it("takes the newest line that answered such a reply", () => {
		const branch = [
			replied("a1", RULE),
			dated(typed("u1", "not yet"), 1),
			replied("a2", `Again: ${RULE}`),
			dated(typed("u2", "yes"), 9),
		];

		expect(answered(branch)).toEqual({ at: Date.UTC(2026, 11, 18, 20, 9) });
	});

	it("is none for a rule of no words", () => {
		const branch = [replied("a1", "Draft."), typed("u1", "yes")];

		expect(answered(branch, "   ")).toBeUndefined();
	});
});
