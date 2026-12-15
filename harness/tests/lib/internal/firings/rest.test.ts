/**
 * An idle session's rest, as the warmer's count judges it: whether it
 * outlasted the latest moment its first warm could go out, and how many
 * warms its log holds since its last request.
 */

import { describe, expect, it } from "vitest";
import {
	firstWarmBy,
	HARNESS_WARM,
	PI_WARM,
	type Rest,
	restHeld,
	warmsSince,
} from "../../../../lib/internal/firings/rest.ts";

const MINUTE = 60_000;
const NOON = Date.parse("2026-12-15T12:00:00.000Z");

describe("the latest moment a rest's first warm can go out", () => {
	it("is 4 minutes 45 seconds after the request for a five-minute entry", () => {
		expect(firstWarmBy(5 * MINUTE)).toBe(4 * MINUTE + 45_000);
	});

	it("is 57 minutes after the request for an hour's entry", () => {
		expect(firstWarmBy(60 * MINUTE)).toBe(57 * MINUTE);
	});

	it("is never for an entry too short to warm", () => {
		expect(firstWarmBy(10_000)).toBeUndefined();
	});
});

describe("whether a rest's condition held", () => {
	/** A rest on a five-minute entry, settled two seconds after its request. */
	const rest: Rest = {
		requestAt: NOON,
		lifetimeMs: 5 * MINUTE,
		settledWall: NOON + 2_000,
		settledSteady: 1_000_000,
	};
	/** The clocks `ms` after the rest settled, the machine awake throughout. */
	const later = (ms: number, slept = 0) => ({
		wall: rest.settledWall + ms + slept,
		steady: rest.settledSteady + ms,
	});

	it("did not while the first warm could still go out", () => {
		expect(restHeld(rest, later(4 * MINUTE)), "four minutes in").toBe(false);
	});

	it("did once the rest outlasted that moment", () => {
		expect(
			restHeld(rest, later(4 * MINUTE + 43_000)),
			"4 minutes 45 seconds after the request",
		).toBe(true);
		expect(restHeld(rest, later(3 * 60 * MINUTE)), "three hours in").toBe(true);
	});

	it("did not where the machine slept through the warm's time", () => {
		expect(
			restHeld(rest, later(MINUTE, 8 * 60 * MINUTE)),
			"a minute awake and eight hours asleep",
		).toBe(false);
	});

	it("did where the clock was only nudged", () => {
		expect(
			restHeld(rest, later(10 * MINUTE, 2_000)),
			"ten minutes awake, the clock set two seconds on",
		).toBe(true);
	});

	it("did not for an entry too short to warm", () => {
		expect(
			restHeld({ ...rest, lifetimeMs: 5_000 }, later(MINUTE)),
			"an entry of five seconds",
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
