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

/**
 * A merge commit's message as a loop writes one: the host's first
 * line, the change's `title`, a blank line, `copied` one under another
 * and its mark on the very next line.
 */
function loopMessage(
	copied: readonly string[],
	{ mark = "KEEPER1 for WRITER2", title = "Count the Widgets Twice" } = {},
) {
	return [
		"Merge pull request #7 from someone/a-change",
		"",
		title,
		"",
		...copied,
		`Merged-By-Loop: ${mark}`,
	].join("\n");
}

/**
 * What a keeper's loop copies of a description: each line that reads
 * whole as one of the block's three, its quote mark taken off.
 */
function copiedBy(description: string): string[] {
	return description
		.split("\n")
		.filter((line) => /^> Landing (line|kind|undo): /.test(line))
		.map((line) => line.slice("> ".length));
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
		expect(block.endsWith("x..."), "a cut says so, in plain dots").toBe(true);
	});

	// The block is written into a description, whose judge refuses the
	// ellipsis character of whoever edits a section of it next.
	it("writes no ellipsis character, cut short or given by its writer", () => {
		const cut = handedBlock({ person: "y".repeat(300) });
		const given = handedBlock({
			person: "Panels cover\u2026 what they're drawn over\u2026",
		});

		expect(cut).not.toContain("\u2026");
		expect(given).toBe(
			"> Landing line: Panels cover... what they're drawn over...",
		);
	});

	it("carries no credential its writer quoted", () => {
		const key = `ghp_${"a1B2".repeat(9)}`;

		const block = handedBlock({
			person: `Sign in with ${key} to try it.`,
			undo: `take ${key} out again`,
		});

		expect(block).not.toContain(key);
		expect(block).toContain("> Landing line: Sign in with");
	});

	it("is known among a description's paragraphs by its first line", () => {
		expect(isHandedBlock(handedBlock({ person: LINE })), "its own").toBe(true);
		expect(isHandedBlock("> [!NOTE]\n> A stack."), "a stack note").toBe(false);
		expect(isHandedBlock(`Landing line: ${LINE}`), "unquoted").toBe(false);
	});
});

describe("what a merge commit's message says a loop left in it", () => {
	// The block is written quoted and read from a loop's copy of it: the
	// two ends meet only if what one writes the other reads.
	it("reads back the line a writer left, as a loop copies its block", () => {
		const said = {
			person: LINE,
			noticeKind: "interest",
			undo: "put the setting back",
		} as const;
		const description = `## TL;DR\n\nIt covers.\n\n${handedBlock(said)}\n`;

		expect(mergedByLoop(loopMessage(copiedBy(description)))).toEqual(said);
	});

	it("reads a copied line that still bears its quote mark", () => {
		expect(mergedByLoop(loopMessage([`> Landing line: ${LINE}`]))).toEqual({
			person: LINE,
		});
	});

	// A change's title is its writer's too, but it is no line left for
	// the person: only what stands directly above the mark is the copy.
	it("takes no line that doesn't stand directly above the mark", () => {
		const title = "Landing line: only a title";

		expect(mergedByLoop(loopMessage([], { title })), "a title alone").toEqual(
			{},
		);
		expect(
			mergedByLoop(loopMessage(["Landing kind: important"], { title })),
			"a title above a copied kind",
		).toEqual({ noticeKind: "important" });
		expect(
			mergedByLoop(loopMessage([`Landing line: ${LINE}`, ""])),
			"a blank line between the copy and the mark",
		).toEqual({});
	});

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
			mergedByLoop(loopMessage([], { mark: "KEEPER1 for" })),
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
