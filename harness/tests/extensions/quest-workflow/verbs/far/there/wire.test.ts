/**
 * What crosses for a close asked from another machine: an ask and an
 * answer are each read whole or not at all, and an ask carries only
 * which hypha, which close, why, and whether to change nothing.
 */

import { describe, expect, it } from "vitest";
import {
	ASK_MOST_BYTES,
	answerFrom,
	answerLine,
	askFrom,
	askLine,
	REASON_MOST,
} from "../../../../../../extensions/quest-workflow/verbs/far/there/wire.ts";

const QUEST = "QEST-20261218-AVB9W0";

describe("an ask as it crosses", () => {
	it("reads back what was written", () => {
		const ask = { id: QUEST, act: "regress", reason: "ended", dryRun: true };

		expect(askFrom(askLine({ ...ask, act: "regress" }))).toEqual(ask);
	});

	it("keeps only the four words it knows", () => {
		const fed = JSON.stringify({ id: QUEST, act: "undo", asker: "K3STRL" });

		expect(askFrom(fed)).toEqual({ id: QUEST, act: "undo" });
	});

	it("puts a reason on one line and cuts it at its most", () => {
		const fed = JSON.stringify({
			id: QUEST,
			act: "regress",
			reason: `two\nlines ${"x".repeat(REASON_MOST)}`,
		});

		const reason = askFrom(fed)?.reason;

		expect(reason).toMatch(/^two lines x/u);
		expect(reason).toHaveLength(REASON_MOST);
	});

	it.each([
		["no JSON", "close it"],
		["a list", "[]"],
		["a hypha's tag for its id", JSON.stringify({ id: "AVB9W0", act: "undo" })],
		[
			"a document's id",
			JSON.stringify({ id: "PLAN-20261218-AVB9W0", act: "undo" }),
		],
		["no verb it knows", JSON.stringify({ id: QUEST, act: "delete" })],
		["a regress with no reason", JSON.stringify({ id: QUEST, act: "regress" })],
		[
			"a regress with a blank reason",
			JSON.stringify({ id: QUEST, act: "regress", reason: " " }),
		],
		[
			"a reason that is no text",
			JSON.stringify({ id: QUEST, act: "autolyse", reason: 4 }),
		],
		[
			"a dry run that is no yes or no",
			JSON.stringify({ id: QUEST, act: "autolyse", dryRun: "yes" }),
		],
		[
			"more than its row feeds",
			JSON.stringify({
				id: QUEST,
				act: "autolyse",
				reason: "x".repeat(ASK_MOST_BYTES),
			}),
		],
	])("reads no ask in %s", (_, fed) => {
		expect(askFrom(fed)).toBeUndefined();
	});
});

describe("an answer as it crosses", () => {
	it("reads back what was written", () => {
		const answer = { did: "autolysed", said: "osprey autolysed it." } as const;

		expect(answerFrom(answerLine(answer))).toEqual(answer);
	});

	it.each([
		["one cut short", '{"did":"autolysed","said":"osprey autol'],
		[
			"one with no end of line",
			'{"did":"autolysed","said":"osprey autolysed it."}',
		],
		["a word it does not know", '{"did":"removed","said":"gone"}\n'],
		["no words", '{"did":"autolysed","said":" "}\n'],
		["nothing", ""],
	])("reads no answer in %s", (_, written) => {
		expect(answerFrom(written)).toBeUndefined();
	});
});
