/**
 * A follower's record of the first lay its seat lacks, and where that
 * puts the seat against the bar a carry goes inside.
 */

import { describe, expect, it } from "vitest";
import { BEHIND_FOR_MS } from "../../../../lib/internal/carry/current-code.ts";
import { lackedBy } from "../../../../lib/internal/reload/lacked.ts";

const MINUTE = 60_000;
/** When its node laid the harness the seat lacks. */
const LAID = 1_000_000;

/** A record whose link says `link.at`, which a case moves. */
function record(at: number | undefined) {
	const link = { at };
	return { link, lacked: lackedBy(() => link.at) };
}

describe("a seat whose follower saw its node lay another harness", () => {
	/** One that ran the harness laid, and then found another laid. */
	const seen = () => {
		const { link, lacked } = record(LAID);
		lacked.runsLaid();
		lacked.lacksLaid(LAID + 1_000);
		return { link, lacked };
	};

	it("lacks it since the link's own time, not since the look that found it", () => {
		expect(seen().lacked.since()).toBe(LAID);
	});

	it.each([
		["minutes after", 2.6 * MINUTE, "inside"],
		["at the bar itself", BEHIND_FOR_MS, "inside"],
		["a millisecond past the bar", BEHIND_FOR_MS + 1, "past"],
		["an hour after", 60 * MINUTE, "past"],
	] as const)("is %s the lay %s the bar", (_when, after, lag) => {
		expect(seen().lacked.lag(LAID + after)).toBe(lag);
	});

	it("keeps the first lay it lacks through a later one", () => {
		const { link, lacked } = seen();
		link.at = LAID + BEHIND_FOR_MS;
		lacked.lacksLaid(link.at);

		expect(lacked.since()).toBe(LAID);
		expect(lacked.lag(link.at + 1)).toBe("past");
	});

	it("forgets a lay once the seat runs what is laid, and counts the next anew", () => {
		const { link, lacked } = seen();
		lacked.runsLaid();
		expect(lacked.since(), "it lacks none").toBeUndefined();
		expect(lacked.lag(LAID + 60 * MINUTE)).toBe("inside");

		link.at = LAID + 60 * MINUTE;
		lacked.lacksLaid(link.at + 1_000);

		expect(lacked.since()).toBe(link.at);
		expect(lacked.lag(link.at + MINUTE)).toBe("inside");
	});

	it("counts from the look where the link says a later time than that", () => {
		const { link, lacked } = record(LAID);
		lacked.runsLaid();
		// A link dated by another clock, ahead of the seat's.
		link.at = LAID + 60 * MINUTE;
		lacked.lacksLaid(LAID);

		expect(lacked.since()).toBe(LAID);
	});
});

describe("a seat whose follower never saw it on the harness laid", () => {
	/** One whose first look found another laid already. */
	const unseen = () => {
		const { lacked } = record(LAID);
		lacked.lacksLaid(LAID + 1_000);
		return lacked;
	};

	it("isn't read inside the bar: the link's time is only the latest its code was left", () => {
		expect(unseen().lag(LAID + MINUTE)).toBe("unread");
		expect(unseen().lag(LAID + BEHIND_FOR_MS)).toBe("unread");
	});

	it("is past the bar where the link's time alone is", () => {
		expect(unseen().lag(LAID + BEHIND_FOR_MS + 1)).toBe("past");
	});
});

describe("a seat whose node's link says no time", () => {
	it("isn't read, however long ago a look found another laid", () => {
		const { lacked } = record(undefined);
		lacked.runsLaid();
		lacked.lacksLaid(LAID);

		expect(lacked.since(), "its rest counts from the look").toBe(LAID);
		expect(lacked.lag(LAID + MINUTE)).toBe("unread");
		expect(lacked.lag(LAID + 60 * MINUTE)).toBe("unread");
	});
});
