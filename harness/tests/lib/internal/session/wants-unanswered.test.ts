/**
 * The mark of an approval that went unanswered, as a want says it.
 *
 * A session whose panel went unanswered keeps a mark beneath the
 * panel's own raising, so its want stands on once the panel is gone.
 * Said as a plain approval it read as an approval raised anew: on
 * 18 December one panel taken back after its ten minutes had its
 * person's shell asked to sound a second time, though nothing new
 * was asked. So the mark says, by a field of its own, that it is
 * the ask that stood and asks nothing new, under the start that ask
 * was said under.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const ASKED = new Date("2026-12-18T09:00:00.000Z");
/** When an ask kept through a start began its want, in the process before. */
const KEPT = new Date("2026-12-18T07:00:00.000Z");

const MARK = "A panel here went unanswered";

/** Wants bound to a bus, with everything they say on it. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(1_800_000_000_000);
	wants.bind(bus);
	/** Raise a panel's ask, as a gate does. */
	const panel = (said = "Send the draft?", at = ASKED, more = {}) =>
		wants.raise(
			"approval",
			said,
			at,
			{ choices: [{ value: "allow", label: "Allow" }], take: () => {} },
			undefined,
			false,
			false,
			more,
		);
	/** Raise the mark beneath, as a panel left unanswered does. */
	const mark = () => {
		const lower = wants.raiseBeneath?.("approval", MARK, { unanswered: true });
		if (lower === undefined) throw new Error("these wants raise none beneath");
		return lower;
	};
	return { heard, wants, panel, mark };
}

describe("the mark of an approval that went unanswered", () => {
	it("says nothing while the ask it marks is still the one said", () => {
		const { heard, panel, mark } = bound();
		panel();
		const said = heard.length;

		mark();

		expect(heard.length, "the ask stays said, as it was").toBe(said);
	});

	it("says that it went unanswered, under the start of the ask that stood and with no ask", () => {
		const { heard, panel, mark } = bound();
		const lowerPanel = panel();
		mark();

		lowerPanel();

		expect(heard.at(-1)).toEqual({
			kind: "approval",
			since: ASKED.toISOString(),
			said: MARK,
			unanswered: true,
		});
	});

	it("keeps the start its ask was said under, where an ask kept through a start moved the want", () => {
		const { heard, panel, mark } = bound();
		const lowerPanel = panel();
		const lowerKept = panel("Close it?", KEPT, { through: true });
		lowerKept();
		expect(heard.at(-1), "the panel's ask, said again").toMatchObject({
			since: ASKED.toISOString(),
			said: "Send the draft?",
		});
		mark();

		lowerPanel();

		expect(heard.at(-1)).toMatchObject({
			since: ASKED.toISOString(),
			said: MARK,
			unanswered: true,
		});
	});

	it("is said by the mark alone: an ask raised over it says none, and it says so again from beneath", () => {
		const { heard, panel, mark } = bound();
		mark();

		const lowerPanel = panel();
		const over = heard.at(-1);
		lowerPanel();

		expect(over, "the ask over it").toMatchObject({ said: "Send the draft?" });
		expect(over, "the ask over it").not.toHaveProperty("unanswered");
		expect(heard.at(-1), "the mark again").toMatchObject({
			said: MARK,
			unanswered: true,
		});
	});

	it("is said by no other raising beneath, nor by a plain approval", () => {
		const { heard, wants } = bound();
		const lower = wants.raiseBeneath?.("approval", "Refusing here");
		const beneath = heard.at(-1);
		lower?.();

		wants.raise("approval", "Holds a call");

		expect(beneath, "a raising beneath").toMatchObject({
			said: "Refusing here",
		});
		expect(beneath, "a raising beneath").not.toHaveProperty("unanswered");
		expect(heard.at(-1), "a plain approval").not.toHaveProperty("unanswered");
	});

	it("ends with its want once it is lowered, as any raising does", () => {
		const { heard, mark } = bound();
		const lower = mark();

		lower();

		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
	});
});
