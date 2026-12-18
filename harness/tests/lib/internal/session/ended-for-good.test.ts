/**
 * The note that a session was asked to end for good, which what it
 * leaves on the machine is taken by: a park, a reload and a quit by
 * hand write none, and a close that failed takes its own back.
 */

import { describe, expect, it } from "vitest";
import {
	endedForGood,
	endsForGood,
} from "../../../../lib/internal/session/ended-for-good.ts";

describe("the note that a session ends for good", () => {
	it("says how it ends, of that session alone", () => {
		const back = endsForGood("sess-a", "its hypha has ended");

		expect(endedForGood("sess-a")).toBe("its hypha has ended");
		expect(endedForGood("sess-b")).toBeUndefined();
		back();
	});

	it("is taken back where its close failed", () => {
		endsForGood("sess-a", "it ended itself")();

		expect(endedForGood("sess-a")).toBeUndefined();
	});

	it("is not taken back by an earlier end's failure once a later end is noted", () => {
		const first = endsForGood("sess-a", "it ended itself");
		const second = endsForGood("sess-a", "its hypha has ended");
		first();

		expect(endedForGood("sess-a")).toBe("its hypha has ended");
		second();
	});
});
