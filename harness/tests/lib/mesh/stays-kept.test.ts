/**
 * The word a session took that it stays, as its own log keeps it: a
 * start reads the newest entry of its own, and only the machine that
 * kept it takes it for a word.
 */

import { describe, expect, it } from "vitest";
import type { Stays } from "../../../lib/mesh/presence-stays.ts";
import {
	type KeptStays,
	STAYS_KEPT,
	staysKeeper,
	staysKeptIn,
} from "../../../lib/mesh/stays-kept.ts";

const session = "01a15f3a-2255-7463-9909-afa624b025fe";
const fork = "02b26a4b-3366-7574-8a1a-b0b735c136ff";

const word: Stays = {
	why: "it asks root of the cloud machines by a key kept here",
	by: "7M6JKG",
	at: "2026-12-18T09:00:00.000Z",
};

/** A log's entry keeping `stays` for `of` on `machine`. */
const kept = (
	stays: unknown,
	machine: unknown = "osprey",
	of: unknown = session,
) => ({
	type: "custom",
	customType: STAYS_KEPT,
	data: { session: of, machine, stays },
});

describe("the word a session's log kept that it stays", () => {
	it("is the one its newest entry holds, on the machine that kept it", () => {
		const earlier = { ...word, why: "a terminal is joined to it" };

		expect(staysKeptIn([kept(earlier), kept(word)], session, "osprey")).toEqual(
			word,
		);
	});

	it("is read past entries that keep other things", () => {
		const entries = [kept(word), { type: "message" }, null, "a line"];

		expect(staysKeptIn(entries, session, "osprey")).toEqual(word);
	});

	it.each([
		["its log keeps none", []],
		["its newest says it stays no more", [kept(word), kept(null)]],
		["another machine kept its newest", [kept(word), kept(word, "kestrel")]],
		[
			"only another session's are there, as in a fork",
			[kept(word, "osprey", fork)],
		],
		["its newest holds no why", [kept({ at: word.at })]],
		["its newest says no time it was taken", [kept({ why: word.why })]],
	])("is nothing where %s", (_, entries) => {
		expect(staysKeptIn(entries, session, "osprey")).toBeUndefined();
	});

	it("is its own newest, whatever another session's after it says", () => {
		const entries = [kept(word), kept(null, "osprey", fork)];

		expect(staysKeptIn(entries, session, "osprey")).toEqual(word);
	});

	it("is read past an entry that names no machine a machine can be named", () => {
		const entries = [kept(word), kept(word, "-rf")];

		expect(staysKeptIn(entries, session, "osprey")).toEqual(word);
	});
});

describe("what keeps a session's word in its log", () => {
	/** A keeper over `entries`, and what it wrote. */
	const keeping = (entries: readonly unknown[]) => {
		const wrote: KeptStays[] = [];
		const keep = staysKeeper(entries, session, "osprey", (one) =>
			wrote.push(one),
		);
		return { keep, wrote };
	};

	it("writes a word its log doesn't hold, once", () => {
		const { keep, wrote } = keeping([]);

		keep(word);
		keep(word);

		expect(wrote).toEqual([{ session, machine: "osprey", stays: word }]);
	});

	it("writes nothing for a word its newest entry holds already", () => {
		const { keep, wrote } = keeping([kept(word)]);

		keep(word);

		expect(wrote).toEqual([]);
	});

	it("writes that it stays no more over a word it kept", () => {
		const { keep, wrote } = keeping([kept(word)]);

		keep(undefined);

		expect(wrote).toEqual([{ session, machine: "osprey", stays: null }]);
	});

	it("writes nothing for a session that never took a word", () => {
		const { keep, wrote } = keeping([]);

		keep(undefined);

		expect(wrote).toEqual([]);
	});

	it("writes its word over one another machine kept", () => {
		const { keep, wrote } = keeping([kept(word, "kestrel")]);

		keep(word);

		expect(wrote).toEqual([{ session, machine: "osprey", stays: word }]);
	});
});
