/**
 * A quest's mission as a presence says it: its two texts on one line
 * as a listing reads one, a credential said as its kind, the whole
 * left out where a text would then say nothing.
 */

import { describe, expect, it } from "vitest";
import type { Mission } from "../../../lib/internal/quest/fields/mission.ts";
import { missionKey } from "../../../lib/mesh/presence-mission.ts";

const whole: Mission = {
	purpose: "Keep the osprey's ledger within a day",
	end: { when: "the ledger closes daily for a week" },
	by: "cell",
	at: "2026-12-13T01:00:00.000Z",
	changes: 1,
};
/** A credential's shape, made here so no file holds one. */
const TOKEN = `ghp_${"a1B2".repeat(9)}`;

describe("a mission as a presence says it", () => {
	it("leaves the key out, never null, where there is none", () => {
		expect(Object.keys(missionKey(undefined))).toEqual([]);
	});

	it("says a whole mission as it stands", () => {
		expect(missionKey(whole)).toEqual({ mission: whole });
	});

	it("says a cell with no end by design as what it stands as", () => {
		const standing: Mission = { ...whole, end: { standing: "lead" } };

		expect(missionKey(standing)).toEqual({ mission: standing });
	});

	it.each([
		["a direction override", "\u202E"],
		["a zero-width space", "\u200B"],
		["a tag character", "\u{E0049}"],
		["a line separator", "\u2028"],
		["a variation selector", "\uFE0F"],
	])("says %s in either text as one blank", (_what, mark) => {
		const said = missionKey({
			...whole,
			purpose: `Keep the osprey's${mark}ledger within a day`,
			end: { when: `the ledger closes${mark}daily for a week` },
		});

		expect(said).toEqual({ mission: whole });
	});

	it("says a credential in either text as its kind alone", () => {
		const said = missionKey({
			...whole,
			purpose: `Rotate ${TOKEN} daily`,
			end: { when: `nothing reads ${TOKEN}` },
		}).mission;

		expect([said?.purpose, said?.end]).toEqual([
			"Rotate [secret scrubbed: GitHub token] daily",
			{ when: "nothing reads [secret scrubbed: GitHub token]" },
		]);
	});

	it.each([
		["its purpose", { ...whole, purpose: "\u200B\u2060" }],
		["what ends it", { ...whole, end: { when: "\u202E" } }],
	])(
		"says nothing rather than a part where %s is unseen characters alone",
		(_what, mission) => {
			expect(Object.keys(missionKey(mission))).toEqual([]);
		},
	);

	it("says nothing of a text the bound no longer holds", () => {
		const past = { ...whole, purpose: "a".repeat(241) };

		expect(Object.keys(missionKey(past))).toEqual([]);
	});

	it("keeps who stated it, when and how many times anew", () => {
		const said = missionKey({ ...whole, purpose: "Keep\u200Bit" }).mission;

		expect([said?.by, said?.at, said?.changes]).toEqual([
			"cell",
			"2026-12-13T01:00:00.000Z",
			1,
		]);
	});
});
