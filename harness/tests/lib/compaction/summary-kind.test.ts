/**
 * The kind of work a summary's last line names: how the closing
 * instruction asks for it, and how the line is read off the reply.
 */

import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
	summaryInstruction,
	takeKindLine,
} from "../../../lib/compaction/summary.ts";

const KINDS = "build: Change code. find: Find a cause.";

/** The instruction's paragraphs, in order. */
const paragraphs = (text: string) => text.split("\n\n");

describe("a summary asked for the kind of its work", () => {
	it("says nothing of a kind where none is asked for", () => {
		const plain = summaryInstruction({ hasPreviousSummary: true });

		expect(plain, "the instruction").not.toContain("Kind of work");
		expect(paragraphs(plain).at(-1), "its last paragraph").toBe(
			"Reply with the summary only.",
		);
	});

	// A session never started on a role is sent what it was sent before
	// kinds, to the byte: the cache it reads and its summary both hold.
	it("words an instruction that asks for none as before, to the letter", () => {
		const said = [false, true].map((hasPreviousSummary) =>
			createHash("sha256")
				.update(
					summaryInstruction({
						hasPreviousSummary,
						customInstructions: "keep the open review",
						length: { replacedTokens: 120_000, maxOutputTokens: 51_200 },
					}),
				)
				.digest("hex"),
		);

		expect(said, "the hash of each instruction").toEqual([
			"d2cdd9e3821dea8864c3474d934150865686a932a2b8f9685ca5fcab5c5c8e8e",
			"1b7dca5eacbc3c495e283f28fc2fcca692eb2cbcffbdaf9edbe715239b9ac0c4",
		]);
	});

	it("asks, after everything else, for the kind of the work since the summary it opens with", () => {
		const asked = paragraphs(
			summaryInstruction({
				hasPreviousSummary: true,
				customInstructions: "keep the open review",
				kinds: KINDS,
			}),
		);

		expect(asked.slice(-3), "its last three paragraphs").toEqual([
			"Additional focus: keep the open review",
			`After the summary, on a last line of its own, name the kind the work since the summary this conversation opens with has mostly been, judged by where its steps went and not by what the session was started for, as \`Kind of work: <kind>\`. The kinds: ${KINDS}`,
			"Reply with the summary and that line only.",
		]);
	});

	it("asks of a first compaction for the kind of the work since the conversation began", () => {
		const asked = paragraphs(
			summaryInstruction({ hasPreviousSummary: false, kinds: KINDS }),
		);

		expect(asked.at(-2), "the paragraph that asks").toBe(
			`After the summary, on a last line of its own, name the kind the work since this conversation began has mostly been, judged by where its steps went and not by what the session was started for, as \`Kind of work: <kind>\`. The kinds: ${KINDS}`,
		);
	});

	it("leaves the rest of the instruction as it is where it asks", () => {
		const options = {
			hasPreviousSummary: true,
			length: { replacedTokens: 120_000, maxOutputTokens: 51_200 },
		};
		const plain = paragraphs(summaryInstruction(options));
		const asked = paragraphs(summaryInstruction({ ...options, kinds: KINDS }));

		expect(asked.slice(0, -2), "what comes before the ask").toEqual(
			plain.slice(0, -1),
		);
	});
});

describe("the kind line read off a summary", () => {
	it("takes the line off and says its word", () => {
		const read = takeKindLine("## Goal\nMend the gate.\n\nKind of work: build");

		expect(read, "the summary and its kind").toEqual({
			summary: "## Goal\nMend the gate.",
			word: "build",
		});
	});

	it("reads a line said in code marks or bold, or ended with a stop", () => {
		const said = [
			"S\n`Kind of work: find`",
			"S\nKind of work: `find`",
			"S\n**Kind of work:** find",
			"S\nKind of work: find.\n\n",
		].map(takeKindLine);

		expect(said, "each reading").toEqual(
			Array.from({ length: 4 }, () => ({ summary: "S", word: "find" })),
		);
	});

	it("reads a line however the model dressed it", () => {
		const dressed = [
			"S\n**Kind of work**: find",
			"S\n- Kind of work: find",
			"S\n> Kind of work: find",
			"S\n## Kind of work: find",
			"S\nKind of Work: find",
			"S\nkind of work : **find**",
			"S\n\n```\nKind of work: find\n```",
			"S\n\n```text\nKind of work: find\n```\n",
		];

		expect(dressed.map(takeKindLine), "each reading").toEqual(
			dressed.map(() => ({ summary: "S", word: "find" })),
		);
	});

	it("takes off a line the reply went on after, or opened with", () => {
		const said = [
			"S\nKind of work: find\n\nThe work was mostly reading.",
			"Kind of work: find\nS\n\nThe work was mostly reading.",
		].map(takeKindLine);

		expect(said, "each reading").toEqual(
			Array.from({ length: 2 }, () => ({
				summary: "S\n\nThe work was mostly reading.",
				word: "find",
			})),
		);
	});

	it("takes off every such line, and reads the last", () => {
		const twice = "Kind of work: build\nS\nKind of work: find";

		expect(takeKindLine(twice), "the reading").toEqual({
			summary: "S",
			word: "find",
		});
	});

	it("takes off a line far above the reply's end, and trusts it for no word", () => {
		const rest = `${"a line\n".repeat(8)}the end`;

		expect(
			takeKindLine(`S\nKind of work: find\n${rest}`),
			"the reading",
		).toEqual({ summary: `S\n${rest}` });
	});

	it("trusts for a word a line among the reply's last six, and none above", () => {
		const followedBy = (lines: number) =>
			takeKindLine(`S\nKind of work: find\n${"a line\n".repeat(lines)}`);

		expect(
			[followedBy(5).word, followedBy(6).word],
			"the word, five lines and six lines from the end",
		).toEqual(["find", undefined]);
	});

	// A fence goes with the line only where the two hold it alone: the
	// one above a line that follows a block is the block's own close.
	it("leaves the fence that closes a block the line follows", () => {
		const block = "S\n```\nthe code\n```";

		expect(
			takeKindLine(`${block}\nKind of work: find\nthe end`),
			"the reading",
		).toEqual({ summary: `${block}\nthe end`, word: "find" });
	});

	it("reads a line as long as a reply may be in no more than a moment", () => {
		const long = `S\nKind of work: a${"*".repeat(50_000)}x`;
		const before = performance.now();

		const read = takeKindLine(long);

		expect(read, "the reading").toEqual({ summary: "S" });
		expect(
			performance.now() - before,
			"milliseconds it took, where a run of marks read twice over takes seconds",
		).toBeLessThan(1_000);
	});

	it("leaves a summary with no such line whole, saying no word", () => {
		const whole = [
			"## Goal\nMend the gate.",
			"## Goal\nThe kind of work: build",
			"## Goal\nIts kind of work was building: a gate.",
			"",
		];

		expect(whole.map(takeKindLine), "each reading").toEqual(
			whole.map((summary) => ({ summary })),
		);
	});

	it("takes a line that names no one word off all the same, saying none", () => {
		const said = [
			"S\nKind of work: Build",
			"S\nKind of work: build and study",
			"S\nKind of work:",
			"S\nKind of work: <kind>",
		].map(takeKindLine);

		expect(said, "each reading").toEqual(
			Array.from({ length: 4 }, () => ({ summary: "S" })),
		);
	});

	it("says a word no kind has as the reply wrote it, for its caller to judge", () => {
		expect(takeKindLine("S\nKind of work: biuld"), "the reading").toEqual({
			summary: "S",
			word: "biuld",
		});
	});
});
