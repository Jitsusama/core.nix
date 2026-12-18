/**
 * The kind of work a summary pi's own summariser wrote names: how its
 * focus asks for the line, and how the line is read off a summary pi
 * wrote in one part or merged from two.
 */

import { compact } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	focusNamingKind,
	SPLIT_TURN_MARK,
	takeKindLines,
} from "../../../lib/compaction/pi-kind.ts";

const KINDS = "build: Change code. find: Find a cause.";

const ASKS = `After the summary, on a last line of its own, name the kind the work in the messages above has mostly been, judged by where its steps went and not by what the session was started for or what an earlier summary carries, as \`Kind of work: <kind>\`. The kinds: ${KINDS}`;

describe("the focus that asks pi's summariser for the kind of the work", () => {
	it("asks after the focus the compaction came with, as the wording was measured", () => {
		expect(focusNamingKind("keep the open review", KINDS), "the focus").toBe(
			`keep the open review\n\n${ASKS}`,
		);
	});

	it("is the ask alone for a compaction that came with no focus", () => {
		expect(focusNamingKind(undefined, KINDS), "the focus").toBe(ASKS);
	});
});

describe("the kind lines read off a summary pi wrote in one part", () => {
	it("takes the line off and says its word", () => {
		const read = takeKindLines(
			"## Goal\nMend the gate.\n\nKind of work: find",
			{ split: false, history: 4, opening: 0 },
		);

		expect(read, "the reading").toEqual({
			summary: "## Goal\nMend the gate.",
			word: "find",
		});
	});

	it("reads no mark of a split in it, though its words hold one", () => {
		const text = `## Goal\nMend it.${SPLIT_TURN_MARK}quoted\n\nKind of work: find`;

		expect(
			takeKindLines(text, { split: false, history: 4, opening: 0 }),
			"the reading",
		).toEqual({
			summary: `## Goal\nMend it.${SPLIT_TURN_MARK}quoted`,
			word: "find",
		});
	});
});

describe("the kind lines read off a summary pi merged from two parts", () => {
	/** pi's merge of a summary of the history and one of the split turn's opening. */
	const merged = (history: string, opening: string) =>
		`${history}${SPLIT_TURN_MARK}${opening}`;

	it("takes the line off each part and says the word of the history's, the larger", () => {
		const read = takeKindLines(
			merged(
				"## Goal\nMend the gate.\n\nKind of work: build",
				"## Original Request\nSay why it failed.\n\nKind of work: report",
			),
			{ split: true, history: 40, opening: 3 },
		);

		expect(read, "the reading").toEqual({
			summary: merged(
				"## Goal\nMend the gate.",
				"## Original Request\nSay why it failed.",
			),
			word: "build",
		});
	});

	// A long turn cut late: most of the stretch is the turn's opening,
	// and the history before it is a few messages of something else.
	it("says the word of the opening's where it summarised more messages", () => {
		const read = takeKindLines(
			merged(
				"## Goal\nWatch the run.\n\nKind of work: watch",
				"## Original Request\nMend the gate.\n\nKind of work: build",
			),
			{ split: true, history: 3, opening: 40 },
		);

		expect(read, "the reading").toEqual({
			summary: merged(
				"## Goal\nWatch the run.",
				"## Original Request\nMend the gate.",
			),
			word: "build",
		});
	});

	it("says the word of the history's where the two summarised as many", () => {
		const read = takeKindLines(
			merged(
				"## Goal\nMend the gate.\n\nKind of work: build",
				"Say why.\n\nKind of work: report",
			),
			{ split: true, history: 5, opening: 5 },
		);

		expect(read.word, "the word").toBe("build");
	});

	it("says no word where the larger part named none, whatever the other says", () => {
		const read = takeKindLines(
			merged("## Goal\nMend the gate.", "Say why.\n\nKind of work: build"),
			{ split: true, history: 40, opening: 3 },
		);

		expect(read, "the reading").toEqual({
			summary: merged("## Goal\nMend the gate.", "Say why."),
		});
	});

	// With no message before the split turn pi writes no history part:
	// it carries the summary before, or a line saying there is none, and
	// the turn's opening is the whole stretch.
	it("says the word of the opening's where pi summarised no history", () => {
		const read = takeKindLines(
			merged("No prior history.", "Say why.\n\nKind of work: build"),
			{ split: true, history: 0, opening: 1 },
		);

		expect(read, "the reading").toEqual({
			summary: merged("No prior history.", "Say why."),
			word: "build",
		});
	});

	// The summary carried in place of a history part may itself be a
	// merge of two, so the mark that parts this one is the last.
	it("parts the summary at its last mark", () => {
		const carried = merged("## Goal\nMend the gate.", "An earlier opening.");

		const read = takeKindLines(
			merged(carried, "Say why.\n\nKind of work: build"),
			{ split: true, history: 0, opening: 1 },
		);

		expect(read, "the reading").toEqual({
			summary: merged(carried, "Say why."),
			word: "build",
		});
	});

	it.each([
		["the history's", merged("Kind of work: build", "Say why.")],
		["the opening's", merged("## Goal\nMend it.", "Kind of work: build")],
	])("leaves no summary where %s part was its line alone", (_which, text) => {
		expect(
			takeKindLines(text, { split: true, history: 40, opening: 3 }),
			"the reading",
		).toEqual({ summary: "" });
	});

	it("reads a summary that holds no mark as one part", () => {
		const read = takeKindLines("## Goal\nMend it.\n\nKind of work: find", {
			split: true,
			history: 40,
			opening: 3,
		});

		expect(read, "the reading").toEqual({
			summary: "## Goal\nMend it.",
			word: "find",
		});
	});
});

describe("a summary pi's own summariser merges", () => {
	/** What a request is said to have used, which pi sums over its two. */
	const usage = {
		input: 1,
		output: 1,
		cacheRead: 0,
		cacheWrite: 0,
		totalTokens: 2,
		cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
	};

	/** A model that answers each of pi's two asks with a part and its line. */
	const answers = async (_model: unknown, context: unknown) => {
		// pi wraps the history it serialises in this tag, and the opening
		// of a split turn under a heading.
		const text = JSON.stringify(context).includes("<conversation>")
			? "## Goal\nMend the gate.\n\nKind of work: build"
			: "## Original Request\nSay why.\n\nKind of work: report";
		return {
			result: async () => ({
				role: "assistant",
				content: [{ type: "text", text }],
				stopReason: "stop",
				usage,
			}),
		};
	};

	/** A message of a session, as pi prepares one for its summariser. */
	const says = (role: "user" | "assistant", text: string) => ({
		role,
		content: [{ type: "text", text }],
		timestamp: 1,
	});

	// The mark is pi's own and no part of what it exports: this fails
	// where a pi words its merge another way, and the history's word
	// would be read off the wrong part.
	it("is parted where this reads it, and names the history's kind", async () => {
		type Compact = (...args: unknown[]) => Promise<{ summary: string }>;
		const { summary } = await (compact as unknown as Compact)(
			{
				firstKeptEntryId: "k1",
				messagesToSummarize: [says("user", "mend the gate")],
				turnPrefixMessages: [says("user", "say why it failed")],
				isSplitTurn: true,
				tokensBefore: 1_000,
				fileOps: { read: new Set(), edited: new Set(), written: new Set() },
				settings: { enabled: true, reserveTokens: 100, keepRecentTokens: 10 },
			},
			{ id: "m", provider: "p", api: "openai-responses", maxTokens: 1_000 },
			"key",
			undefined,
			focusNamingKind(undefined, KINDS),
			undefined,
			"high",
			answers,
		);

		expect(
			takeKindLines(summary, { split: true, history: 1, opening: 1 }),
			"the reading",
		).toEqual({
			summary: `## Goal\nMend the gate.${SPLIT_TURN_MARK}## Original Request\nSay why.`,
			word: "build",
		});
	});
});
