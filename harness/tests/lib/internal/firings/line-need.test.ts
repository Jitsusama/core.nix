/**
 * What comes of a line the person typed is said on the session's bus
 * for whatever keeps the count: the judge's holding and the need's,
 * each naming the line by its sum, and nothing else said there.
 */

import { describe, expect, it } from "vitest";
import type { Held } from "../../../../lib/internal/firings/kept.ts";
import {
	LINE_JUDGE,
	LINE_NEED,
	onLineCounted,
	sayLineCounted,
} from "../../../../lib/internal/firings/line-need.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const SUM = "ab".repeat(32);

const row = (mechanism: string, more: Partial<Held> = {}): Held => ({
	at: "2026-12-16T04:25:12.000Z",
	mechanism,
	fired: 1,
	session: "session-a",
	ref: SUM,
	...more,
});

/** A listener that keeps what it hears in `heard`, at once. */
const into = (heard: Held[]) => async (held: Held) => {
	heard.push(held);
};

describe("a line's counts on the bus", () => {
	it("are heard as they were said, the judge's and the need's", () => {
		const bus = fakePi().events;
		const heard: Held[] = [];
		onLineCounted(bus, into(heard));
		const stayed = row(LINE_NEED, { fired: 0, why: "no node answered" });

		sayLineCounted(bus, row(LINE_JUDGE));
		sayLineCounted(bus, stayed);

		expect(heard).toEqual([row(LINE_JUDGE), stayed]);
	});

	it("are heard no more once the listener stops", () => {
		const bus = fakePi().events;
		const heard: Held[] = [];
		const stop = onLineCounted(bus, into(heard));

		stop();
		sayLineCounted(bus, row(LINE_JUDGE));

		expect(heard).toEqual([]);
	});

	it.each([
		["another mechanism's", row("warmer")],
		["one with no time", { ...row(LINE_JUDGE), at: 5 }],
		["one with no session", { ...row(LINE_JUDGE), session: undefined }],
		["one that says no count", { ...row(LINE_JUDGE), fired: "1" }],
		["what is no holding", "a line"],
	])("leave out %s", (_what, said) => {
		const pi = fakePi();
		const heard: Held[] = [];
		onLineCounted(pi.events, into(heard));

		pi.events.emit("agentic-harness.pi/firings/line-counted", said);

		expect(heard).toEqual([]);
	});

	it("are said to be kept only once every keeper has kept them", async () => {
		const bus = fakePi().events;
		let keep = () => {};
		let kept = false;
		onLineCounted(
			bus,
			() =>
				new Promise<void>((resolve) => {
					keep = () => {
						kept = true;
						resolve();
					};
				}),
		);

		let said = false;
		const saying = sayLineCounted(bus, row(LINE_JUDGE)).then(() => {
			said = true;
		});
		await Promise.resolve();
		expect(said, "said before its keeper kept the row").toBe(false);

		keep();
		await saying;
		expect(kept, "the row kept once the saying ends").toBe(true);
	});

	it("are said at once where nothing keeps them", async () => {
		await expect(
			sayLineCounted(fakePi().events, row(LINE_JUDGE)),
		).resolves.toBeUndefined();
	});
});
