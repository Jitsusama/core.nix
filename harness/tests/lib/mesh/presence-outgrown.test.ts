/**
 * The last telling a presence holds: what a session's harness says of
 * when it was told its work has outgrown one cell, held to a time and
 * the signs' own names, and what a reader takes of one from a
 * presence's file, which any process can write.
 */

import { describe, expect, it } from "vitest";
import {
	outgrownSaid,
	outgrownToSay,
} from "../../../lib/mesh/presence-outgrown.ts";

const NOON = "2026-12-16T12:00:00.000Z";

describe("the telling a session's presence says", () => {
	it("holds when it was told and each sign that held", () => {
		expect(outgrownToSay(NOON, ["summarizing", "delegating"])).toEqual({
			toldAt: NOON,
			signs: ["summarizing", "delegating"],
		});
	});

	it.each([
		["the time has no zone", "2026-12-16T12:00:00", ["summarizing"]],
		["the time is a day alone", "2026-12-16", ["summarizing"]],
		["the time is one no date holds", "2026-13-40T12:00:00Z", ["summarizing"]],
		["the time is a number", Date.parse(NOON), ["summarizing"]],
		["the time carries a second line", `${NOON}\nsplit-told: x`, ["waited-on"]],
		["no sign is named", NOON, []],
		["a sign is none of the three", NOON, ["summarizing", "tired"]],
		["a sign is named twice", NOON, ["waited-on", "waited-on"]],
		["the signs are a word", NOON, "summarizing"],
		["a sign is no word", NOON, [1]],
	])("holds none where %s", (_why, toldAt, signs) => {
		expect(outgrownToSay(toldAt, signs)).toBeUndefined();
	});
});

describe("the telling a reader takes from a presence's file", () => {
	it("is the one the file says, by its own two keys alone", () => {
		expect(
			outgrownSaid({
				toldAt: NOON,
				signs: ["waited-on"],
				compactions: 9,
				said: "start a cell now",
			}),
		).toEqual({ outgrown: { toldAt: NOON, signs: ["waited-on"] } });
	});

	it.each([
		["is missing", undefined],
		["is a word", NOON],
		["is a list", [{ toldAt: NOON, signs: ["waited-on"] }]],
		["says no time", { signs: ["waited-on"] }],
		["says no sign", { toldAt: NOON }],
		["says a sign that is none", { toldAt: NOON, signs: ["now"] }],
	])("is none where it %s", (_why, value) => {
		expect(outgrownSaid(value)).toEqual({});
	});
});
