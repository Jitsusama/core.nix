/**
 * Telling a pi its own session began again from one somebody opened.
 */

import { describe, expect, it } from "vitest";
import { RESTARTING_ENTRY } from "../../../../extensions/reload-workflow/start-over.ts";
import {
	OWN_START_WITHIN_MS,
	RESTARTING,
	startedItself,
} from "../../../../lib/internal/reload/started-again.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");

/** The entry a session writes as it is about to be started again, `agoMs` before noon. */
const restarting = (agoMs: number, more: Record<string, unknown> = {}) => ({
	type: "custom",
	customType: RESTARTING,
	data: { at: new Date(NOON - agoMs).toISOString(), ...more },
});

describe("whether a pi began by its session starting itself again", () => {
	it("goes by the name the reload workflow writes the entry under", () => {
		expect(RESTARTING).toBe(RESTARTING_ENTRY);
	});

	it("is so where the newest such entry was written just before", () => {
		const branch = [
			restarting(60 * 60_000),
			{ type: "message" },
			restarting(60_000),
		];

		expect(startedItself(branch, NOON), "a minute before").toBe(true);
	});

	it.each<[string, unknown[]]>([
		["its log holds no such entry", [{ type: "message" }]],
		[
			"the entry is older than a start takes",
			[restarting(OWN_START_WITHIN_MS)],
		],
		["the entry says the seat stayed", [restarting(60_000, { stayed: true })]],
		[
			"the entry names no time",
			[{ type: "custom", customType: RESTARTING, data: {} }],
		],
		[
			"only an older entry is recent enough to read",
			[restarting(60_000), restarting(-60_000)],
		],
	])("is not so where %s", (what, branch) => {
		expect(startedItself(branch, NOON), what).toBe(false);
	});
});
