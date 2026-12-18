/**
 * Parked peers: what a message says of itself that lets it wake one,
 * asked of each landing before any marker or presence is read for it.
 * It is held to what `wakes` answers, so a way to wake a parked peer
 * added there is one this lets through.
 */

import { describe, expect, it } from "vitest";
import { ALL } from "../../../lib/mesh/group.ts";
import { BEARS_TYPED_LINE, type Message } from "../../../lib/mesh/message.ts";
import { couldWake, wakes } from "../../../lib/mesh/parked.ts";
import { message, parked } from "./support/parked.ts";

/** What the parked peer sent before it parked, by id. */
const sent: Record<string, Message> = {
	"1-85PKB2-1-asked": message({
		id: "1-85PKB2-1-asked",
		from: "85PKB2",
		to: ["@80ECO2"],
	}),
	"1-85PKB2-1-told": message({
		id: "1-85PKB2-1-told",
		from: "85PKB2",
		to: ["@80ECO2"],
		intent: "fyi",
	}),
};
const read = (id: string) => sent[id];

/** Every shape of message a parked peer may hear, a minute after it was sent. */
function shapes(): Message[] {
	const intents = ["fyi", "finding", "question", "hold", "pivot"] as const;
	const tos = [["@85PKB2"], ["#quest/wcjqsg"], [ALL], ["@85PKB2", "@WCJQSG"]];
	const replies = [undefined, "1-85PKB2-1-asked", "1-85PKB2-1-told"];
	const bearings = [undefined, BEARS_TYPED_LINE] as const;
	return intents.flatMap((intent) =>
		tos.flatMap((to) =>
			replies.flatMap((re) =>
				bearings.flatMap((bears) =>
					[false, true].map((proposes) =>
						message({
							intent,
							to,
							text: "85PKB2: agentic-harness.pi lands at noon",
							...(re === undefined ? {} : { re }),
							...(bears === undefined ? {} : { bears }),
							...(proposes ? { proposes } : {}),
						}),
					),
				),
			),
		),
	);
}

const at = Date.parse(message().at) + 60_000;

describe("what a message says of itself that lets it wake a parked peer", () => {
	it("holds of every message that wakes one", () => {
		const waking = shapes().filter((one) => wakes(one, parked, read, at));
		const missed = waking.filter((one) => !couldWake(one));

		expect(missed).toEqual([]);
		// Each way a message wakes is among the shapes, so none goes untried.
		const wakingBy = (holds: (one: Message) => boolean) =>
			waking.filter(holds).length;
		expect(wakingBy((one) => one.intent === "question")).toBeGreaterThan(0);
		expect(wakingBy((one) => one.intent === "hold")).toBeGreaterThan(0);
		expect(
			wakingBy((one) => one.intent === "fyi" && one.re !== undefined),
		).toBeGreaterThan(0);
		expect(
			wakingBy(
				(one) => one.intent === "finding" && one.bears === BEARS_TYPED_LINE,
			),
		).toBeGreaterThan(0);
	});

	it("is not so of news that answers nothing, wherever it went and whatever it names", () => {
		for (const intent of ["fyi", "finding", "pivot"] as const) {
			for (const to of [["@85PKB2"], ["#quest/wcjqsg"], [ALL]]) {
				expect(
					couldWake(message({ intent, to })),
					`${intent} to ${to[0]}, answering nothing, could wake`,
				).toBe(false);
			}
		}
	});

	it("is so of a question, a hold, a reply and a line the person typed", () => {
		const waking: [string, Message][] = [
			["a question", message()],
			["a hold", message({ intent: "hold" })],
			["a reply", message({ intent: "fyi", re: "1-85PKB2-1-asked" })],
			[
				"a line the person typed",
				message({ intent: "finding", bears: BEARS_TYPED_LINE }),
			],
		];
		for (const [said, one] of waking) {
			expect(couldWake(one), `${said} could not wake`).toBe(true);
		}
	});
});
