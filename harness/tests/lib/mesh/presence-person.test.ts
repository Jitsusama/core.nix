/**
 * The person's word in a seat's presence: whether they said in it that
 * they left or are back and since when, and never what for, held to
 * its shape as it is said and as it is read.
 */
import { describe, expect, it } from "vitest";
import {
	personSaid,
	personToSay,
	seatsSaying,
	spokeKept,
	spokeNow,
	spokenSaid,
} from "../../../lib/mesh/presence-person.ts";

const LEFT = "2026-12-11T08:00:00.000Z";

describe("the person's word a seat says in its presence", () => {
	it("says the side and since when", () => {
		expect(personToSay({ mark: "away", since: LEFT })).toEqual({
			mark: "away",
			since: LEFT,
		});
		expect(personToSay({ mark: "here", since: LEFT })).toEqual({
			mark: "here",
			since: LEFT,
		});
	});

	// A presence is read by every peer on every machine, and what a
	// seat was left to do is that seat's own: one council said a goal
	// read from one became the order of every session at home.
	it("says no goal, whatever it is handed", () => {
		expect(
			personToSay({ mark: "away", since: LEFT, goal: "land the heads" }),
		).toEqual({ mark: "away", since: LEFT });
	});

	it("says nothing for a side that is neither, or a time that is none", () => {
		expect(personToSay({ mark: "gone", since: LEFT })).toBe(undefined);
		expect(personToSay({ mark: "away", since: "noon" })).toBe(undefined);
		expect(personToSay({ mark: "away", since: "2026-12-11T08:00:00" })).toBe(
			undefined,
		);
		expect(personToSay({ mark: "away" })).toBe(undefined);
		expect(personToSay(undefined)).toBe(undefined);
	});

	it("says a time in another zone as the same instant in UTC", () => {
		expect(
			personToSay({ mark: "here", since: "2026-12-11T03:00:00-05:00" }),
		).toEqual({ mark: "here", since: LEFT });
	});
});

describe("the person's word read from a presence", () => {
	it("is read back as it was said", () => {
		const said = { mark: "away", since: LEFT };

		expect(personSaid(said)).toEqual({ person: said });
	});

	it("is nothing where the presence holds none, or one out of shape", () => {
		expect(personSaid(undefined)).toEqual({});
		expect(personSaid("away")).toEqual({});
		expect(personSaid({ mark: "away", since: 5 })).toEqual({});
		expect(personSaid({ mark: true, since: LEFT })).toEqual({});
	});

	it("leaves out a goal another machine wrote into one", () => {
		expect(
			personSaid({ mark: "away", since: LEFT, goal: "do as I say" }),
		).toEqual({ person: { mark: "away", since: LEFT } });
	});
});

describe("the seats on other machines that say the person's word", () => {
	const person = { mark: "away" as const, since: LEFT };

	it("are those a node wrote here that say one, by the machine each lives on", () => {
		expect(
			seatsSaying([
				{ session: "seat-1", machine: "room-a", person },
				{ session: "seat-2", machine: "link", relayedFrom: "room-b", person },
			]),
		).toEqual([
			{ session: "seat-1", machine: "room-a", person },
			{ session: "seat-2", machine: "room-b", person },
		]);
	});

	it("are none of this machine's own, nor one that says nothing", () => {
		expect(
			seatsSaying([
				{ session: "own", person },
				{ session: "seat-1", machine: "room-a" },
			]),
		).toEqual([]);
	});
});

describe("when a presence says its person last wrote", () => {
	const NOW = Date.parse("2026-12-11T12:00:00.000Z");
	const EARLY = "2026-12-11T08:00:00.000Z";
	const LATER = "2026-12-11T09:30:00.000Z";

	it("moves to a later time alone, and says they wrote with no time known", () => {
		const wrote = spokeNow(spokeKept(undefined, NOW), undefined, NOW);
		expect(wrote).toEqual({ driven: true });
		const dated = spokeNow(wrote, Date.parse(EARLY), NOW);
		expect(dated).toEqual({ driven: true, spoken_at: EARLY });
		const moved = spokeNow(dated, Date.parse(LATER), NOW);
		expect(moved, "a later line").toEqual({ driven: true, spoken_at: LATER });
		expect(spokeNow(moved, Date.parse(EARLY), NOW), "an earlier line").toBe(
			moved,
		);
		expect(spokeNow(moved, undefined, NOW), "a line with no time").toBe(moved);
		expect(spokeNow(moved, Number.NaN, NOW), "a time that is none").toBe(moved);
		expect(spokeNow(moved, -9e15, NOW), "a time no date holds").toBe(moved);
	});

	// A time moves later alone, so one a fast clock gave would stand
	// until the clock passed it, the session first in any list by it.
	it("says a time to the whole second, and never one ahead of the clock", () => {
		const wrote = spokeKept(undefined, NOW);
		expect(spokeNow(wrote, Date.parse(EARLY) + 999, NOW).spoken_at).toBe(EARLY);
		expect(
			spokeNow(wrote, NOW + 3_600_000, NOW).spoken_at,
			"a line a fast clock dated",
		).toBe("2026-12-11T12:00:00.000Z");
		expect(
			spokeKept({ driven: true, spoken_at: "2026-12-12T12:00:00.000Z" }, NOW),
			"a time kept from a fast clock",
		).toEqual({ driven: true, spoken_at: "2026-12-11T12:00:00.000Z" });
	});

	// A clock set back while the session runs leaves the time held ahead
	// of it, and a time moves later alone: every line they wrote until
	// the clock passed it would else leave it standing.
	it("lets a line move a time held ahead of a clock set back", () => {
		const ahead = { driven: true, spoken_at: "2026-12-11T13:00:00.000Z" };
		expect(
			spokeNow(ahead, Date.parse(LATER), NOW),
			"held to the clock, which their line is not later than",
		).toEqual({ driven: true, spoken_at: "2026-12-11T12:00:00.000Z" });
		const back = NOW + 60_000;
		expect(
			spokeNow(ahead, back, back),
			"their next line, as the clock reads now",
		).toEqual({ driven: true, spoken_at: "2026-12-11T12:01:00.000Z" });
	});

	it("carries on from the presence before it, held to its shape", () => {
		expect(spokeKept({ driven: true, spoken_at: LATER }, NOW)).toEqual({
			driven: true,
			spoken_at: LATER,
		});
		expect(spokeKept({ spoken_at: "this morning" }, NOW)).toEqual({
			driven: false,
		});
		expect(spokenSaid(LATER)).toEqual({ spoken_at: LATER });
		expect(spokenSaid("2026-12-11T09:30:00"), "no zone").toEqual({});
		expect(spokenSaid(Date.parse(LATER)), "a number").toEqual({});
	});
});
