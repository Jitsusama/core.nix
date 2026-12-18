/**
 * An ask that took the place of one its person had written to says
 * when what of theirs came, so whoever shows its row can say that it
 * changed: a time and never a word of theirs. The agents daemon
 * reads nothing of its own for it (DM2UB0's shape of VV0WMB's
 * ruling, 17 December 2026).
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

const BEGUN = 1_800_000_000_000;
const CHANGED = new Date("2026-12-17T21:23:28.000Z");
const THEIRS = "2026-12-17T21:15:00.000Z";

/** Wants bound to a bus, with each thing they say. */
function made() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(BEGUN);
	wants.bind(bus);
	const raise = (more?: { changedAfterPersonsWord: string }) =>
		wants.raise(
			"question",
			"which room.",
			CHANGED,
			undefined,
			"",
			false,
			false,
			more,
		);
	return { wants, heard, raise };
}

describe("a question raised in the place of one its person wrote to", () => {
	it("says when what of theirs came", () => {
		const { heard, raise } = made();

		raise({ changedAfterPersonsWord: THEIRS });

		expect(heard.at(-1)).toMatchObject({
			kind: "question",
			since: CHANGED.toISOString(),
			changedAfterPersonsWord: THEIRS,
		});
	});

	it("goes on saying so as its words are said again in its place", () => {
		const { wants, heard, raise } = made();
		const lower = raise({ changedAfterPersonsWord: THEIRS });

		wants.resay?.(lower, "which of the rooms.");

		expect(heard.at(-1)).toMatchObject({
			said: "which of the rooms.",
			changedAfterPersonsWord: THEIRS,
		});
	});
});

describe("any other question", () => {
	it("says no such time", () => {
		const { heard, raise } = made();

		raise();

		expect(heard.at(-1)).not.toHaveProperty("changedAfterPersonsWord");
	});
});
