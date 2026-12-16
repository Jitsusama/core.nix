/**
 * Which quests home took up from a worker machine are left behind, as
 * its node's answer says.
 */

import { describe, expect, it } from "vitest";
import {
	askTakenUp,
	leftBehind,
	takenUpFrom,
} from "../../../../../lib/internal/quest/discovery/left-behind.ts";

const QUEST = "QEST-20260101-WORKER";

/** The node's answer, made at noon on 3 January, of one quest. */
function answer(quest: Record<string, unknown>): unknown {
	return {
		made: "2026-01-03T12:00:00Z",
		quests: {
			[QUEST]: {
				began_on: "kestrel",
				taken_up: "2026-01-01T09:00:00Z",
				last_write: "2026-01-02T11:00:00Z",
				named_by: [],
				...quest,
			},
		},
	};
}

describe("a quest home took up from a worker machine", () => {
	it("is left behind once no living session names it and a day has passed with no write", () => {
		const left = leftBehind(takenUpFrom(answer({})), QUEST);

		expect(left).toEqual({
			on: "kestrel",
			written: "2026-01-02T11:00:00Z",
			takenUp: "2026-01-01T09:00:00Z",
		});
	});

	it("is not while a living session names it, however old its last write", () => {
		const taken = takenUpFrom(answer({ named_by: ["WORKER"] }));

		expect(leftBehind(taken, QUEST)).toBeUndefined();
	});

	it("is not within a day of its last write", () => {
		const taken = takenUpFrom(answer({ last_write: "2026-01-02T12:00:01Z" }));

		expect(leftBehind(taken, QUEST)).toBeUndefined();
	});

	it("is judged by when it was taken up where the node holds no ledger of it", () => {
		const left = leftBehind(takenUpFrom(answer({ last_write: null })), QUEST);

		expect(left).toEqual({ on: "kestrel", takenUp: "2026-01-01T09:00:00Z" });
	});
});

describe("a quest the node's answer doesn't name", () => {
	it("is not left behind: it began here", () => {
		const taken = takenUpFrom(answer({}));

		expect(leftBehind(taken, "QEST-20260101-HOMEON")).toBeUndefined();
	});
});

describe("the node, asked", () => {
	it("says what it took up by one mycelium command printing JSON", async () => {
		const asked: string[] = [];
		const taken = await askTakenUp(async (program, words) => {
			asked.push([program, ...words].join(" "));
			return `${JSON.stringify(answer({}))}\n`;
		});

		expect(asked).toEqual(["mycelium shared -o json"]);
		expect(leftBehind(taken, QUEST)?.on).toBe("kestrel");
	});

	it("gives no answer where the command is refused or prints none", async () => {
		const refused = askTakenUp(() => Promise.reject(new Error("exit 2")));
		const unknown = askTakenUp(async () => "unrecognized subcommand\n");

		expect(await refused).toBeUndefined();
		expect(await unknown).toBeUndefined();
	});
});

describe("no answer of the node's", () => {
	it("leaves every quest as it is", () => {
		expect(leftBehind(undefined, QUEST)).toBeUndefined();
	});

	it.each([
		["nothing", undefined],
		["words", "no such command"],
		["an answer that doesn't say when it was made", { quests: {} }],
		["one made at no time", { made: "soon", quests: {} }],
		["one with no quests", { made: "2026-01-03T12:00:00Z" }],
	])("is what %s reads as", (_what, said) => {
		expect(takenUpFrom(said)).toBeUndefined();
	});

	it("is what a quest said out of shape reads as, the rest standing", () => {
		const taken = takenUpFrom({
			made: "2026-01-03T12:00:00Z",
			quests: {
				[QUEST]: { began_on: "kestrel", taken_up: "then", named_by: [] },
				"QEST-20260101-SECOND": {
					began_on: "osprey",
					taken_up: "2026-01-01T09:00:00Z",
					last_write: null,
					named_by: [],
				},
			},
		});

		expect(leftBehind(taken, QUEST)).toBeUndefined();
		expect(leftBehind(taken, "QEST-20260101-SECOND")?.on).toBe("osprey");
	});
});
