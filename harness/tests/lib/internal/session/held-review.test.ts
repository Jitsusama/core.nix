/**
 * A review held for the person's say, asked over the bus to be shown
 * to them on a row: who answers, and what is answered where nobody
 * does.
 */

import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	answerShown,
	askShown,
	type HeldReview,
} from "../../../../lib/internal/session/held-review.ts";

const REVIEW: HeldReview = {
	change: "https://harbour.example/wren/oars/pull/12",
	label: "wren/oars#12",
	author: "morgan",
	file: "/tmp/review.md",
	verdict: "comment",
	remarks: 2,
	held: "unexpected",
	showing: "a".repeat(64),
};

/** A session's context, of which an ask carries only the reference. */
const ctx = {} as ExtensionContext;

describe("asking that a held review be shown", () => {
	it("hands the review and its session to what answers, and takes its answer", async () => {
		const bus = createEventBus();
		const asked: unknown[] = [];
		answerShown(bus, async (review, session) => {
			asked.push([review, session]);
			return { laid: true };
		});

		expect(await askShown(bus, REVIEW, ctx)).toEqual({ laid: true });
		expect(asked).toEqual([[REVIEW, ctx]]);
	});

	it("is not laid, at once, where nothing on the bus answers", async () => {
		const began = Date.now();

		expect(await askShown(createEventBus(), REVIEW, ctx)).toEqual({
			laid: false,
			why: "nothing keeps a look list here",
		});
		expect(Date.now() - began).toBeLessThan(1000);
	});

	it("is not laid where what answers throws, saying why", async () => {
		const bus = createEventBus();
		answerShown(bus, async () => {
			throw new Error("the list's folder is gone");
		});

		expect(await askShown(bus, REVIEW, ctx)).toEqual({
			laid: false,
			why: "the list's folder is gone",
		});
	});

	it("is not laid where what took the ask doesn't answer in time", async () => {
		const bus = createEventBus();
		answerShown(bus, () => new Promise(() => {}));

		expect(await askShown(bus, REVIEW, ctx, undefined, 20)).toEqual({
			laid: false,
			why: "the row was not laid in time",
		});
	});

	it("answers no more once its disposer is called", async () => {
		const bus = createEventBus();
		const stop = answerShown(bus, async () => ({ laid: true }));
		stop();

		expect(await askShown(bus, REVIEW, ctx)).toMatchObject({ laid: false });
	});
});
