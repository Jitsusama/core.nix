/**
 * What a quest's sessions spent, asked over pi's bus: the pair of
 * amounts whoever keeps the ledger answered with in time, and nothing
 * where nobody took the ask, the answer failed, came late or is no
 * pair of amounts.
 */
import { describe, expect, it } from "vitest";
import {
	askQuestSpent,
	isQuestSpentAsk,
	QUEST_SPENT_ASK,
	type QuestSpentAsk,
} from "../../../../lib/internal/session/quest-spent.ts";

const QUEST = "QEST-20261215-ABC123";
const SINCE = Date.parse("2026-12-08T12:00:00Z");

/** A bus whose one listener takes each ask as `take` does. */
const busThat = (take: (ask: QuestSpentAsk) => void) => ({
	emit(channel: string, data: unknown) {
		if (channel === QUEST_SPENT_ASK && isQuestSpentAsk(data)) take(data);
	},
});

/** What an ask answered with `answer` comes to. */
const answeredWith = (answer: unknown) =>
	askQuestSpent(
		busThat((ask) => {
			ask.spent = Promise.resolve(answer);
		}),
		QUEST,
		SINCE,
		1000,
	);

describe("what a quest spent, asked over the bus", () => {
	it("is the pair of amounts the ledger's keeper answered with", async () => {
		expect(await answeredWith({ here: 10.34, said: 2, turns: 7 })).toEqual({
			here: 10.34,
			said: 2,
		});
	});

	it("names the quest and the moment it counts from", async () => {
		const asked: unknown[] = [];

		await askQuestSpent(
			busThat((ask) => asked.push([ask.quest, ask.since])),
			QUEST,
			SINCE,
			1000,
		);

		expect(asked).toEqual([[QUEST, SINCE]]);
	});

	it("is nothing where nobody took the ask or the answer is no promise", async () => {
		const unpromised = busThat((ask) => {
			Reflect.set(ask, "spent", { here: 1, said: 0 });
		});

		expect([
			await askQuestSpent({ emit() {} }, QUEST, SINCE, 1000),
			await askQuestSpent(unpromised, QUEST, SINCE, 1000),
		]).toEqual([undefined, undefined]);
	});

	it.each([
		undefined,
		"12.34",
		{ here: 1 },
		{ here: "1", said: 0 },
		{ here: Number.NaN, said: 0 },
		{ here: 1, said: -1 },
		{ here: Number.POSITIVE_INFINITY, said: 0 },
	])(
		"is nothing where the answer is no pair of amounts: %j",
		async (answer) => {
			expect(await answeredWith(answer)).toBeUndefined();
		},
	);

	it("is nothing where the answer failed", async () => {
		const failing = busThat((ask) => {
			ask.spent = Promise.reject(new Error("the ledger is closed"));
		});

		expect(await askQuestSpent(failing, QUEST, SINCE, 1000)).toBeUndefined();
	});

	it("is nothing where the answer comes later than it waits", async () => {
		let answer: (spent: unknown) => void = () => {};
		const slow = busThat((ask) => {
			ask.spent = new Promise((resolve) => {
				answer = resolve;
			});
		});

		const asked = await askQuestSpent(slow, QUEST, SINCE, 5);
		answer({ here: 1, said: 0 });

		expect(asked).toBeUndefined();
	});

	it("takes for an ask only what names a quest and a moment", () => {
		expect([
			isQuestSpentAsk({ quest: QUEST, since: SINCE }),
			isQuestSpentAsk({ quest: QUEST }),
			isQuestSpentAsk({ quest: 7, since: SINCE }),
			isQuestSpentAsk({ quest: QUEST, since: "then" }),
			isQuestSpentAsk(undefined),
		]).toEqual([true, false, false, false, false]);
	});
});
