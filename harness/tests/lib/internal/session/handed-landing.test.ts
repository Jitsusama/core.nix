/**
 * A landing's line left for whoever merges the change: the block its
 * writer leaves in the description, and what is read back from the
 * merge commit a keeper's loop made of it.
 */

import { describe, expect, it } from "vitest";
import {
	handedBlock,
	isHandedBlock,
	mergedByLoop,
} from "../../../../lib/internal/session/handed-landing.ts";

const LINE = "Panels now cover what they're drawn over.";

/** A merge commit's message as a loop writes one, with `copied` above its mark. */
function loopMessage(copied: readonly string[], mark = "KEEPER1 for WRITER2") {
	return [
		"Merge pull request #7 from someone/a-change",
		"",
		"Count the Widgets Twice",
		"",
		...copied,
		`Merged-By-Loop: ${mark}`,
		"",
	].join("\n");
}

describe("the block a writer leaves in a description", () => {
	it("quotes each part given on a line of its own, a bare quoted line between", () => {
		expect(
			handedBlock({
				person: LINE,
				noticeKind: "interest",
				undo: "put the setting back",
			}),
		).toBe(
			`> Landing line: ${LINE}\n>\n> Landing kind: interest\n>\n> Landing undo: put the setting back`,
		);
	});

	it("writes the line alone where no kind or undoing is given", () => {
		expect(handedBlock({ person: LINE })).toBe(`> Landing line: ${LINE}`);
	});

	it("holds each part to one bounded line", () => {
		const block = handedBlock({
			person: `Panels now cover\nwhat they're drawn over. ${"x".repeat(200)}`,
		});

		expect(block.split("\n"), "one line").toHaveLength(1);
		expect(block.length).toBe("> Landing line: ".length + 120);
		expect(block.endsWith("\u2026"), "a cut says so").toBe(true);
	});

	it("is known among a description's paragraphs by its first line", () => {
		expect(isHandedBlock(handedBlock({ person: LINE })), "its own").toBe(true);
		expect(isHandedBlock("> [!NOTE]\n> A stack."), "a stack note").toBe(false);
		expect(isHandedBlock(`Landing line: ${LINE}`), "unquoted").toBe(false);
	});
});

describe("what a merge commit's message says a loop left in it", () => {
	it("reads the line, the kind and the undoing a loop copied above its mark", () => {
		expect(
			mergedByLoop(
				loopMessage([
					`Landing line: ${LINE}`,
					"Landing kind: important",
					"Landing undo: put the setting back",
				]),
			),
		).toEqual({
			person: LINE,
			noticeKind: "important",
			undo: "put the setting back",
		});
	});

	it("reads a mark with no line above it as a loop's merge that carries none", () => {
		expect(mergedByLoop(loopMessage([]))).toEqual({});
	});

	it("reads nothing of a loop where the message doesn't end on its mark", () => {
		expect(
			mergedByLoop("Merge pull request #7 from someone/a-change\n"),
			"a merge typed in a shell",
		).toBeUndefined();
		expect(
			mergedByLoop(
				`${loopMessage([`Landing line: ${LINE}`])}\nSigned-off-by: x`,
			),
			"a mark that isn't the last line",
		).toBeUndefined();
		expect(
			mergedByLoop(loopMessage([], "KEEPER1 for")),
			"a mark that names no writer",
		).toBeUndefined();
	});

	it("takes the first line of each kind", () => {
		expect(
			mergedByLoop(
				loopMessage([`Landing line: ${LINE}`, "Landing line: another"]),
			),
		).toEqual({ person: LINE });
	});

	it("drops a kind no session may say, and bounds the line again at the read", () => {
		const read = mergedByLoop(
			loopMessage([`Landing line: ${"y".repeat(300)}`, "Landing kind: needs"]),
		);

		expect(read).not.toHaveProperty("noticeKind");
		expect(read?.person?.length, "cut to a landing's line").toBe(120);
	});
});
