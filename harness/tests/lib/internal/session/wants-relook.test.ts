/**
 * A look a raising says, changed in place: a file written again after
 * its look was laid is said with the sum it has now, and the want
 * keeps its start and its raising, so the person's list takes it for
 * the look it already holds and never for a new one.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	createWants,
	forgetWants,
	type GivenAnswer,
	onWants,
	SEEN,
	type WantEvent,
	type WantLook,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

const AT = new Date("2026-12-12T17:00:00.000Z");
const LATER = new Date("2026-12-12T17:25:00.000Z");
const QUEST = "QEST-20261211-AB12CD";
const LAID = "a".repeat(64);
const WRITTEN = "b".repeat(64);

/** A bus with wants bound to it, and everything said on it. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(0);
	wants.bind(bus);
	return { heard, wants };
}

afterEach(() => {
	forgetWants();
});

/** A look at a plan whose whole lies in a quest's record under `sha256`. */
function plan(sha256: string): WantLook {
	return {
		kind: "file",
		target: "/work/quests/plan.md",
		title: "The plan",
		text: "# The plan",
		cut: true,
		copy: { quest: QUEST, path: "attachments/plan.md", sha256 },
	};
}

/** An ask that only shows `look`, telling `take` of an answer. */
function shows(
	look: WantLook | undefined,
	take: (given: GivenAnswer) => void = () => {},
) {
	return {
		choices: [{ value: SEEN, label: "Just See" }],
		...(look === undefined ? {} : { look }),
		take,
	};
}

const gate = {
	choices: [{ value: "allow", label: "Allow" }],
	take: () => {},
};

/** The look with the sum the file has once written again. */
const written = (look: WantLook): WantLook => ({
	...look,
	copy: { quest: QUEST, path: "attachments/plan.md", sha256: WRITTEN },
});

describe("a raising's look changed in place", () => {
	it("says the want again with the look changed, its start and its raising kept", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID)),
		);
		const first = heard.at(-1);

		const took = wants.relook?.(lower, written);

		expect(took, "a raising that stood").toBe(true);
		expect(heard).toHaveLength(2);
		expect(heard.at(-1)).toEqual({
			kind: "approval",
			since: AT.toISOString(),
			said: "Look: The plan",
			ask: {
				choices: [{ value: SEEN, label: "Just See" }],
				look: plan(WRITTEN),
				raised: 1,
			},
		});
		expect(first, "as it was first said").toMatchObject({
			since: AT.toISOString(),
			ask: { look: plan(LAID), raised: 1 },
		});
	});

	it("says nothing where the change leaves the look as it was", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID)),
		);

		const took = wants.relook?.(lower, (look) => look);

		expect(took, "a raising that stood").toBe(true);
		expect(heard).toHaveLength(1);
	});

	it("changes a raising beneath an ask unsaid, and says it changed once the ask is lowered", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID)),
		);
		const lowerGate = wants.raise("approval", "Send the draft?", LATER, gate);
		const before = heard.length;

		const took = wants.relook?.(lower, written);

		expect(took, "a raising that stood").toBe(true);
		expect(heard).toHaveLength(before);
		lowerGate();
		expect(heard.at(-1)).toMatchObject({
			said: "Look: The plan",
			ask: { look: plan(WRITTEN) },
		});
	});

	it("still gives an answer to what took one before the look changed", () => {
		const { wants } = bound();
		const given: GivenAnswer[] = [];
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID), (one) => given.push(one)),
		);
		wants.relook?.(lower, written);

		const took = wants.answer?.(
			wantId("approval", AT.toISOString()),
			{ value: SEEN },
			1,
		);

		expect(took, "the answer").toBe(true);
		expect(given).toEqual([{ value: SEEN }]);
	});

	it("changes nothing of a raising lowered, and asks nothing of the change", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID)),
		);
		lower();
		const before = heard.length;
		let asked = 0;

		const took = wants.relook?.(lower, (look) => {
			asked++;
			return written(look);
		});

		expect(took, "a raising lowered").toBe(false);
		expect(asked).toBe(0);
		expect(heard).toHaveLength(before);
	});

	// Ended and never lowered: the raising is still known, its want is
	// not the one that stands.
	it("changes nothing of a raising whose want ended, though another of its kind stands", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Look: The plan",
			AT,
			shows(plan(LAID)),
		);
		wants.end("approval");
		wants.raise("approval", "Look: Another", LATER, shows(plan(LAID)));
		const before = heard.length;
		let asked = 0;

		const took = wants.relook?.(lower, (look) => {
			asked++;
			return written(look);
		});

		expect(took, "a raising of a want that ended").toBe(false);
		expect(asked).toBe(0);
		expect(heard).toHaveLength(before);
	});

	it("changes nothing of a raising that says no look", () => {
		const { heard, wants } = bound();
		const lower = wants.raise(
			"approval",
			"Did you see it?",
			AT,
			shows(undefined),
		);

		const took = wants.relook?.(lower, written);

		expect(took, "a raising with no look").toBe(false);
		expect(heard).toHaveLength(1);
	});
});
