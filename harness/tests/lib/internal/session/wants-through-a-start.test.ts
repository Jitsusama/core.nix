/**
 * An ask kept through a start is said under the start its want was
 * kept under, whatever ask of its kind the new process raised first.
 *
 * A want is known by its kind and its start, and the asks of one
 * kind share a want, begun by the first of them raised. What a start
 * raises first is whichever extension started first, so a kept ask
 * stood under another ask's start and the answer written for it
 * named a want nothing had. So the want takes the kept start, and an
 * ask that stood before keeps the start it was said under: the want
 * says it under that start again once it is the ask said.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	answerWant,
	createWants,
	type GivenAnswer,
	onWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

/** When the kept ask's want began, in the process before. */
const KEPT = new Date("2026-12-17T08:00:00.000Z");
/** When this process began its want, by an ask of its own. */
const FIRST = new Date("2026-12-17T09:30:00.000Z");
const LATER = new Date("2026-12-17T09:31:00.000Z");

const BEGUN = 1_800_000_000_000;
/** The count the kept ask was raised under, in the process before. */
const COUNT = BEGUN - 60_000;

/** Wants made at `BEGUN` and bound, with what they say and what took an answer. */
function made() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(BEGUN);
	wants.bind(bus);
	const took: string[] = [];
	const ask = (name: string) => ({
		choices: [{ value: "yes", label: "Yes" }],
		take: (given: GivenAnswer) =>
			took.push(`${name}:${"value" in given ? given.value : ""}`),
	});
	/** Raise the ask a start of this process raises first. */
	const own = (more?: { firstSince: string }) =>
		wants.raise(
			"approval",
			"Look at it?",
			FIRST,
			ask("own"),
			"",
			false,
			false,
			more,
		);
	/** Raise the kept ask again, through the start or not. */
	const kept = (through = true, at = KEPT, raised = COUNT) =>
		wants.raise("approval", "Close it?", at, ask("kept"), "", false, false, {
			raised,
			...(through ? { through: true as const } : {}),
		});
	const said = () => {
		const last = heard.at(-1);
		return last !== undefined && last.said !== null
			? {
					since: last.since,
					said: last.said,
					raised: last.ask?.raised,
					...(last.firstSince === undefined
						? {}
						: { firstSince: last.firstSince }),
				}
			: undefined;
	};
	return { wants, heard, took, own, kept, said };
}

const yes = { value: "yes" };

describe("an ask kept through a start, raised over an ask this process raised first", () => {
	it("is said under the start its want was kept under and the count it had", () => {
		const { own, kept, said } = made();
		own();

		kept();

		expect(said()).toEqual({
			since: KEPT.toISOString(),
			said: "Close it?",
			raised: COUNT,
		});
	});

	it("takes an answer naming the want it was kept under, and none naming the start it was raised into", () => {
		const { wants, took, own, kept } = made();
		own();
		kept();

		const stray = answerWant(
			wantId("approval", FIRST.toISOString()),
			yes,
			wants,
			COUNT,
		);
		const named = answerWant(
			wantId("approval", KEPT.toISOString()),
			yes,
			wants,
			COUNT,
		);

		expect(stray, "one naming this process's start").toBe(false);
		expect(named, "one naming the kept start").toBe(true);
		expect(took).toEqual(["kept:yes"]);
	});

	it("leaves the ask beneath the start and the count it was said under, said again once the kept ask is lowered", () => {
		const { wants, took, own, kept, said } = made();
		const lowerOwn = own();
		const was = said();

		const lower = kept();
		const beneath = wants.namedAs?.(lowerOwn);
		lower();

		expect(beneath, "its name went with the want's start").toEqual({
			since: FIRST.toISOString(),
			raised: was?.raised,
		});
		expect(said(), "it came up as another ask").toEqual(was);
		expect(
			answerWant(
				wantId("approval", FIRST.toISOString()),
				yes,
				wants,
				was?.raised,
			),
			"an answer naming it as it was said",
		).toBe(true);
		expect(took).toEqual(["own:yes"]);
	});

	it("gives an ask raised after it the kept start, which that ask keeps once the kept one is lowered", () => {
		const { wants, own, kept, said } = made();
		own();
		const lower = kept();
		const after = wants.raise("approval", "Run it?", LATER, {
			choices: [{ value: "run", label: "Run It" }],
			take: () => {},
		});

		lower();

		expect(said()).toMatchObject({
			since: KEPT.toISOString(),
			said: "Run it?",
		});
		expect(wants.namedAs?.(after)?.since).toBe(KEPT.toISOString());
	});

	it("moves the want once: a second kept ask, kept under another start, joins it as it stands", () => {
		const { own, kept, said } = made();
		own();
		kept();

		kept(true, new Date("2026-12-17T07:00:00.000Z"), COUNT - 1);

		expect(said()).toMatchObject({
			since: KEPT.toISOString(),
			raised: COUNT - 1,
		});
	});

	it("ends the want with its last ask, and one raised after begins at its own start", () => {
		const { wants, heard, own, kept, said } = made();
		const lowerOwn = own();
		const lower = kept();

		lower();
		lowerOwn();
		const ended = heard.at(-1);
		wants.raise("approval", "Run it?", LATER);

		expect(ended).toEqual({ kind: "approval", said: null });
		expect(said()?.since).toBe(LATER.toISOString());
	});

	it("no longer says when the want's ask first stood, where that is not before the kept start", () => {
		const first = "2026-12-17T08:30:00.000Z";
		const { own, kept, said } = made();
		own({ firstSince: first });
		const was = said();

		kept();

		expect(was?.firstSince, "the ask said none before").toBe(first);
		expect(said()).not.toHaveProperty("firstSince");
	});
});

describe("an ask raised under a kept count and not through a start", () => {
	it("joins the want that stands under the start that want has", () => {
		const { own, kept, said } = made();
		own();

		kept(false);

		expect(said()).toEqual({
			since: FIRST.toISOString(),
			said: "Close it?",
			raised: COUNT,
		});
	});
});

describe("an ask kept through a start, raised where no ask of its kind stands", () => {
	it("begins its want at the kept start, which an ask raised after it stands under", () => {
		const { wants, kept, said } = made();
		kept();
		const lowerOwn = wants.raise("approval", "Look at it?", FIRST);

		expect(said()?.since).toBe(KEPT.toISOString());
		expect(wants.namedAs?.(lowerOwn)?.since).toBe(KEPT.toISOString());
	});
});
