/**
 * A raising that waits behind another of its want.
 *
 * Each act a session holds for its person's word is a raising of its
 * one approval, and each was pushed over the last, so the person's
 * list showed the newest and the older stood unseen: on 18 December a
 * rerun held before the merge that waits on it was never shown. One
 * raised behind another leaves that one said, is said in its turn
 * under its own count and the want's start, and takes no answer
 * until then. A gate's panel still goes over them.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { TAKEN } from "../../../../lib/internal/session/took.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";

const HELD = new Date("2026-12-18T09:00:00.000Z");
const LATER = new Date("2026-12-18T09:05:00.000Z");
const FROM = 1_800_000_000_000;

/** Wants bound to a bus, with everything they say on it. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(FROM);
	wants.bind(bus);
	const taken: string[] = [];
	/** Raise an ask saying `said`, behind the raising `behind` lowers. */
	const asks = (said: string, at = HELD, behind?: () => void) =>
		wants.raise(
			"approval",
			said,
			at,
			{
				choices: [{ value: `yes:${said}`, label: "Yes" }],
				take: () => {
					taken.push(said);
					return TAKEN;
				},
			},
			undefined,
			false,
			false,
			behind === undefined ? undefined : { behind },
		);
	const standing = () => {
		const last = heard.at(-1);
		return last?.said === null ? undefined : last;
	};
	return { heard, wants, asks, standing, taken };
}

describe("a raising that waits behind another", () => {
	it("leaves the one it waits behind said, and says nothing itself", () => {
		const { heard, asks, standing } = bound();
		const first = asks("rerun the checks");
		const said = heard.length;

		asks("merge it", LATER, first);

		expect(heard.length, "the want was said again").toBe(said);
		expect(standing()?.said).toBe("rerun the checks");
	});

	it("is said once that one is lowered, under its own count and the want's start", () => {
		const { asks, standing } = bound();
		const first = asks("rerun the checks");
		const was = standing();
		asks("merge it", LATER, first);

		first();

		expect(standing()).toMatchObject({
			said: "merge it",
			since: HELD.toISOString(),
			ask: { choices: [{ value: "yes:merge it" }], raised: FROM + 2 },
		});
		expect(was?.ask?.raised, "the first's count").toBe(FROM + 1);
	});

	it("comes up in the order raised, each behind the last", () => {
		const { asks, standing } = bound();
		const first = asks("one");
		const second = asks("two", LATER, first);
		asks("three", LATER, second);

		first();
		const next = standing()?.said;
		second();

		expect([next, standing()?.said]).toEqual(["two", "three"]);
	});

	it("takes no answer while the one before it is said, named or not", () => {
		const { wants, asks, standing, taken } = bound();
		const first = asks("rerun the checks");
		asks("merge it", LATER, first);
		const id = wantId("approval", standing()?.since ?? "");

		const named = wants.answer?.(id, { value: "yes:merge it" }, FROM + 2);
		const unnamed = wants.answer?.(id, { value: "yes:merge it" });

		expect([named, unnamed], "an answer reached it").toEqual([false, false]);
		expect(taken).toEqual([]);
	});

	it("stays beneath an ask raised with no such word, as a gate's panel is", () => {
		const { asks, standing } = bound();
		const first = asks("rerun the checks");
		asks("merge it", LATER, first);

		const panel = asks("Send the draft?", LATER);
		const over = standing()?.said;
		panel();

		expect([over, standing()?.said]).toEqual([
			"Send the draft?",
			"rerun the checks",
		]);
	});

	it("keeps its place once the one before it is gone and a panel stands", () => {
		const { asks, standing } = bound();
		const first = asks("rerun the checks");
		asks("merge it", LATER, first);
		const panel = asks("Send the draft?", LATER);

		first();
		panel();

		expect(standing()?.said).toBe("merge it");
	});

	it("goes over the rest where the one it names stands no more", () => {
		const { asks, standing } = bound();
		const first = asks("rerun the checks");
		asks("a panel", LATER);
		first();

		asks("merge it", LATER, first);

		expect(standing()?.said).toBe("merge it");
	});

	it("is known by its want's start and its own count before it is said", () => {
		const { wants, asks } = bound();
		const first = asks("rerun the checks");
		const second = asks("merge it", LATER, first);

		expect(wants.namedAs?.(second)).toEqual({
			since: HELD.toISOString(),
			raised: FROM + 2,
		});
	});
});
