/** Until when a session keeps its own cache entry warm, as its warming says. */

import { afterEach, describe, expect, it } from "vitest";
import {
	keepsWarm,
	keptWarmUntil,
} from "../../../../lib/internal/cache/kept-warm.ts";

const NOW = Date.parse("2026-12-17T08:00:00.000Z");

afterEach(() => keepsWarm());

describe("until when a session keeps its cache warm", () => {
	it("is as its warming last said", () => {
		expect(keptWarmUntil(NOW), "nothing said yet").toBeUndefined();
		keepsWarm(NOW + 60_000);
		expect(keptWarmUntil(NOW), "once said").toBe(NOW + 60_000);
		keepsWarm(NOW + 120_000);
		expect(keptWarmUntil(NOW), "said again").toBe(NOW + 120_000);
	});

	it("is nothing once what it kept has lapsed, or it says it keeps none", () => {
		keepsWarm(NOW);
		expect(keptWarmUntil(NOW), "lapsed at this moment").toBeUndefined();
		keepsWarm(NOW + 60_000);
		keepsWarm();
		expect(keptWarmUntil(NOW), "taken back").toBeUndefined();
	});
});
