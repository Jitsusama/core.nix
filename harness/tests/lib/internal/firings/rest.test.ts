/**
 * An idle session's rest, as the warmer's count judges it: when it
 * comes to hold, whether the timer that says so ran on time, and how
 * many warms its log holds since its last request.
 */

import { describe, expect, it } from "vitest";
import {
	HARNESS_WARM,
	heldAfter,
	PI_WARM,
	ranOnTime,
	restDueAt,
	warmsSince,
} from "../../../../lib/internal/firings/rest.ts";

const MINUTE = 60_000;
const NOON = Date.parse("2026-12-15T12:00:00.000Z");

describe("how long after its request a rest comes to hold", () => {
	it("is 4 minutes 45 seconds for a five-minute entry", () => {
		expect(heldAfter(5 * MINUTE)).toBe(4 * MINUTE + 45_000);
	});

	it("is 54 minutes 30 seconds for an hour's entry, before idle compaction falls due", () => {
		expect(heldAfter(60 * MINUTE)).toBe(54 * MINUTE + 30_000);
	});

	it("is never for an entry too short to warm", () => {
		expect(heldAfter(10_000)).toBeUndefined();
	});
});

describe("when a rest comes to hold", () => {
	it("is that long after the request, where the run settled before a warm was due", () => {
		expect(restDueAt(NOON, 5 * MINUTE, NOON + 2_000)).toBe(
			NOON + 4 * MINUTE + 45_000,
		);
		expect(restDueAt(NOON, 60 * MINUTE, NOON + 20 * MINUTE)).toBe(
			NOON + 54 * MINUTE + 30_000,
		);
	});

	it("leaves a warm sent as the run settled the same time to land", () => {
		expect(restDueAt(NOON, 5 * MINUTE, NOON + 4 * MINUTE + 40_000)).toBe(
			NOON + 4 * MINUTE + 55_000,
		);
		expect(restDueAt(NOON, 60 * MINUTE, NOON + 56 * MINUTE)).toBe(
			NOON + 56 * MINUTE + 30_000,
		);
	});

	it("is never where the run settled after the last moment a warm could go out", () => {
		expect(
			restDueAt(NOON, 5 * MINUTE, NOON + 4 * MINUTE + 46_000),
		).toBeUndefined();
		expect(restDueAt(NOON, 5 * MINUTE, NOON + 10 * MINUTE)).toBeUndefined();
		expect(restDueAt(NOON, 60 * MINUTE, NOON + 58 * MINUTE)).toBeUndefined();
	});

	it("is never for an entry too short to warm", () => {
		expect(restDueAt(NOON, 5_000, NOON + 1_000)).toBeUndefined();
	});
});

describe("whether the timer that says a rest holds ran on time", () => {
	const dueAt = NOON + 4 * MINUTE + 45_000;

	it("did where it ran when it was due, or within a warmer's own margin", () => {
		expect(ranOnTime(dueAt, 5 * MINUTE, dueAt), "on the moment").toBe(true);
		expect(ranOnTime(dueAt, 5 * MINUTE, dueAt + 15_000), "15 seconds on").toBe(
			true,
		);
		expect(
			ranOnTime(NOON + 55 * MINUTE, 60 * MINUTE, NOON + 58 * MINUTE),
			"an hour's entry, three minutes on",
		).toBe(true);
	});

	it("did not where the machine slept past it, as a warmer's own timer would not have", () => {
		expect(ranOnTime(dueAt, 5 * MINUTE, dueAt + 16_000), "16 seconds on").toBe(
			false,
		);
		expect(
			ranOnTime(dueAt, 5 * MINUTE, dueAt + 8 * 60 * MINUTE),
			"eight hours on",
		).toBe(false);
	});
});

describe("the warms a session's log holds since a request", () => {
	const at = (minutes: number) =>
		new Date(NOON + minutes * MINUTE).toISOString();
	const log = [
		{ type: "custom", customType: HARNESS_WARM, timestamp: at(-70) },
		{ type: "usage", kind: PI_WARM, timestamp: at(-30) },
		{ type: "message", timestamp: at(0), message: { role: "assistant" } },
		{ type: "usage", kind: PI_WARM, timestamp: at(5) },
		{ type: "custom", customType: "harness-call", timestamp: at(6) },
		{ type: "usage", kind: "summary", timestamp: at(7) },
		{ type: "custom", customType: HARNESS_WARM, timestamp: at(54) },
		"not an entry",
	];

	it("counts pi's warms and the harness's alike", () => {
		expect(warmsSince(log, NOON)).toBe(2);
	});

	it("counts none from before the request", () => {
		expect(warmsSince(log, NOON + 60 * MINUTE)).toBe(0);
		expect(warmsSince(log, NOON - 40 * MINUTE)).toBe(3);
	});

	it("names the entries the two warmers write", () => {
		expect(PI_WARM).toBe("cache_warm");
		expect(HARNESS_WARM).toBe("compaction-cache-warm");
	});
});
