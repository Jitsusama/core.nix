/**
 * A carry a machine's node chose, through a whole session: who the
 * steer claims carries it reaches what holds the carry only through
 * the look the session's state hands its ordering (peer/state.ts), and
 * the window only through the host installed in the process. With
 * either dropped there, every part still passes on its own.
 */

import { afterEach, describe, expect, it } from "vitest";
import { REFUSAL_ENTRY } from "../../../extensions/mesh-workflow/peer/refusal-kept.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { until } from "../../support/until.ts";
import {
	refusedFor as refusedOff,
	viewedAndSeated as seated,
	viewedGone,
} from "./support/viewed.ts";

const QUEST = "QEST-20261211-V1EWED";

const refusedFor = () => refusedOff(QUEST);

afterEach(() => viewedGone(QUEST));

/** The session a window views, and what steers a carry to it as `by` would. */
async function viewedAndSeated() {
	const { told, steered, entries } = await seated(QUEST);
	return {
		told,
		entries,
		steered: (by: string) =>
			steered({
				act: "ordered-carry",
				why: "this machine has stalled",
				by,
				from: by,
			}),
	};
}

// Given 30 s, so one that hangs says so soon: a session first looks at
// its inbox three seconds after it starts, as it does for a person.
describe("an ordered carry of a session a window views", () => {
	it("is refused for the window where this machine's node chose it", async () => {
		const one = await viewedAndSeated();

		one.steered(`node@${thisMachine()}`);

		await until(
			"its carry to be refused",
			() => refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor()).toContain(
			"a window is open on it, and a carry its node chose leaves a conversation the person has open where it is",
		);
		// Its log keeps the refusal too, by the entry its state hands the
		// ordering, written after the file its node reads.
		await until(
			"its refusal to be kept in its log",
			() => one.entries.some(({ type }) => type === REFUSAL_ENTRY),
			10_000,
		);
		expect(
			one.entries.find(({ type }) => type === REFUSAL_ENTRY)?.data,
		).toEqual({
			to: "skiff",
			why: expect.stringContaining("a window is open on it"),
			at: expect.any(String),
		});
	}, 30_000);

	it("is held by no window where the session asked it of itself", async () => {
		const one = await viewedAndSeated();

		one.steered("7M6JKG");

		// Its screen is told of a refusal before the refusal is written,
		// so the file is waited for, and both are read.
		await until(
			"its carry to go or its refusal to be written",
			() =>
				one.told.some((text) => text.includes("Carried to")) ||
				refusedFor() !== undefined,
			10_000,
		);
		expect(refusedFor() ?? "").not.toContain("a window is open on it");
		expect(one.told.join("\n")).not.toContain("a window is open on it");
	}, 30_000);
});
