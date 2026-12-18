/**
 * What a carry is given of its session's rest is read as its done
 * file's words are gathered, not as the carry is asked: a word that
 * came while its trees packed is seen, and the session lands awake.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { warmingCarryIn } from "../../../../lib/internal/cache/warming-carry.ts";
import {
	type ParkedCarried,
	stagingOfPack,
	warmAlong,
} from "../../../../lib/internal/carry/parked-along.ts";
import {
	type RestLaid,
	restSaid,
	sawAtRest,
	warmLaid,
} from "../../../../lib/internal/carry/rest-said.ts";
import { folder, removeAll } from "./support/machines.ts";

const PARKED = {
	addresses: ["ATREST"],
	parkedAt: "2026-12-18T16:00:00.000Z",
	flags: [],
};

/** What was laid, counting each time it is asked whether it rests still. */
function laid(still: () => boolean) {
	const asked = { times: 0 };
	const rest: RestLaid = {
		said: { landsParked: true, parked: PARKED },
		still: () => {
			asked.times += 1;
			return still();
		},
	};
	return { rest, asked };
}

describe("what a carry is given of its session's rest", () => {
	it("is nothing more than it came with, where nothing was laid", () => {
		const carrying = { quest: "QEST-20261218-ATREST" };

		expect(restSaid(undefined, carrying), "the carry as it came").toBe(
			carrying,
		);
	});

	it("asks whether it rests still only once its words are read, and once for both", () => {
		const { rest, asked } = laid(() => true);

		const carrying: ParkedCarried & { quest: string } = restSaid(rest, {
			quest: "QEST-20261218-ATREST",
		});

		expect(asked.times, "asked as the carry is given it").toBe(0);
		const { landsParked, parked } = carrying;
		expect(landsParked, "the word a landing reads").toBe(true);
		expect(parked, "what its park keeps").toEqual(PARKED);
		expect(carrying.landsParked, "read again").toBe(true);
		expect(asked.times, "asked over both words and a second read").toBe(1);
		expect(carrying.quest, "the rest of the carry, as it came").toBe(
			"QEST-20261218-ATREST",
		);
	});

	it("says neither word where it rests no longer as they are read", () => {
		let rests = true;
		const { rest } = laid(() => rests);
		const carrying: ParkedCarried = restSaid(rest, {});

		rests = false;

		expect(carrying.landsParked, "the word a landing reads").toBeUndefined();
		expect(carrying.parked, "what its park keeps").toBeUndefined();
	});
});

describe("a resting session's warming, laid beside its done file", () => {
	const made: string[] = [];
	afterEach(() => removeAll(made));

	const SESSION = "01a27d63-0000-7000-8000-0000000osprey";
	const REFRESHED = Date.parse("2026-12-18T15:20:00.000Z");
	const CARRY = {
		sessionId: SESSION,
		payload: { model: "a-model", messages: [{ role: "user", content: "go" }] },
		// As every carry reads: a request nobody waits on.
		headers: { "x-pi-attended": null },
		provider: "a",
		modelId: "a-model",
		at: REFRESHED - 60_000,
		refreshedAt: REFRESHED,
		warms: 2,
		drawsOn: null,
	};

	/** A handover not yet made, two folders under a hypha's scratch. */
	const handover = () => join(folder(made, "rest-laid"), "handover", "kestrel");

	it("is the carry its pi held, under the name a parked landing reads, with its bytes", async () => {
		const into = handover();

		const said = await warmLaid(into, CARRY);

		const file = join(into, warmAlong(SESSION));
		expect(said.warm, "the name its done file says").toBe(warmAlong(SESSION));
		expect(said.warmBytes, "the bytes its done file says").toBe(
			statSync(file).size,
		);
		expect(
			warmingCarryIn(readFileSync(file), SESSION),
			"the carry as a landing reads it",
		).toEqual(CARRY);
	});

	it("is its owner's alone and dated when its cache entry was last refreshed", async () => {
		const into = handover();

		await warmLaid(into, CARRY);

		const laid = statSync(join(into, warmAlong(SESSION)));
		expect(laid.mode & 0o777, "who may read the conversation").toBe(0o600);
		expect(laid.mtimeMs, "the time a neighbour reads as its refresh").toBe(
			REFRESHED,
		);
	});

	it("is dated so whether or not it names a budget, which the cache's writer dates only one that does", async () => {
		const into = handover();
		const { drawsOn: _unnamed, ...unnamed } = CARRY;

		await warmLaid(into, unnamed);

		expect(
			statSync(join(into, warmAlong(SESSION))).mtimeMs,
			"the time a neighbour reads as its refresh",
		).toBe(REFRESHED);
	});

	it("leaves nothing else in the handover, and nothing where it was staged", async () => {
		const into = handover();

		await warmLaid(into, CARRY);

		expect(readdirSync(into), "what lies in the handover").toEqual([
			warmAlong(SESSION),
		]);
		expect(readdirSync(stagingOfPack(into)), "what staging holds").toEqual([]);
	});
});

describe("whether an order saw its session at rest", () => {
	const LANDS_PARKED = JSON.stringify({ takes: 1, landsParked: true });
	const BY_NODE = { by: "node@kestrel", takes: LANDS_PARKED };
	const UNBROKEN = { ended: false, ran: false };

	it("is so for its node's carry of an idle session with nothing out, to a machine that parks one", () => {
		expect(sawAtRest(BY_NODE, true, UNBROKEN, false), "at rest").toBe(true);
	});

	it.each([
		["the session asked it", { ...BY_NODE, itself: true as const }],
		["a session's address chose it", { ...BY_NODE, by: "WCJQSG" }],
		["the landing's word is unsaid", { ...BY_NODE, takes: "unsaid" }],
		["the landing gave no word", { by: "node@kestrel" }],
	])("is not so where %s", (_why, ordered) => {
		expect(sawAtRest(ordered, true, UNBROKEN, false), "at rest").toBe(false);
	});

	it.each([
		["it was busy at a look", false, UNBROKEN, false],
		["a run was ended to go", true, { ended: true, ran: false }, false],
		["a run started and was ended", true, { ended: false, ran: true }, false],
		["a command is out, or an end left to say", true, UNBROKEN, true],
	] as const)("is not so where %s", (_why, rested, taken, out) => {
		expect(sawAtRest(BY_NODE, rested, taken, out), "at rest").toBe(false);
	});
});
