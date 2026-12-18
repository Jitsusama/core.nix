/**
 * What a carry stages of its session's rest is staged first of all,
 * as a park is, and read as its done file's words are gathered, not
 * before: a word that came while its trees packed is seen, and the
 * session lands awake with no carry of its warming placed.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { warmingCarryIn } from "../../../../lib/internal/cache/warming-carry.ts";
import { warmAlong } from "../../../../lib/internal/carry/parked-along.ts";
import {
	NOTHING_STAGED,
	restSaid,
	restStaged,
	sawAtRest,
} from "../../../../lib/internal/carry/rest-said.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a27d63-0000-7000-8000-0000000osprey";
const REFRESHED = Date.parse("2026-12-18T15:20:00.000Z");

const PARKED = {
	addresses: ["ATREST"],
	parkedAt: "2026-12-18T16:00:00.000Z",
	flags: [],
};

/** The warming its pi held, as its shutdown would have written it. */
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

const made: string[] = [];
afterEach(() => removeAll(made));

/** A carry's staging folder, empty. */
const staging = () => folder(made, "rest-staged");

/** A session's rest, counting each time it is asked whether it rests still. */
function resting(still: () => boolean, warming: typeof CARRY | undefined) {
	const asked = { times: 0 };
	return {
		asked,
		rest: {
			parked: PARKED,
			warming,
			still: () => {
				asked.times += 1;
				return still();
			},
		},
	};
}

describe("what a carry is given of its session's rest", () => {
	it("is nothing more than it came with, where nothing was laid", () => {
		const carrying = { quest: "QEST-20261218-ATREST" };

		expect(restSaid(undefined, carrying), "the carry as it came").toBe(
			carrying,
		);
	});

	it("is what stages its rest, as a parked session's park is staged", () => {
		const laid = () => NOTHING_STAGED;

		const carrying = restSaid(laid, { quest: "QEST-20261218-ATREST" });

		expect(carrying.park, "what its carry stages first of all").toBe(laid);
		expect(carrying.quest, "the rest of the carry, as it came").toBe(
			"QEST-20261218-ATREST",
		);
	});

	it("stages and says nothing for a session that doesn't rest", () => {
		expect({ ...NOTHING_STAGED.said }, "its done file's words").toEqual({});
		expect(NOTHING_STAGED.placed, "what is placed with it").toEqual([]);
	});
});

describe("a session's rest, staged with its carry", () => {
	it("asks whether it rests still only once its words are read, and once for all of them", () => {
		const { rest, asked } = resting(() => true, CARRY);
		const into = staging();

		const staged = restStaged(rest, into);

		expect(asked.times, "asked as it is staged").toBe(0);
		const said = { ...staged.said };
		const bytes = statSync(join(into, warmAlong(SESSION))).size;
		expect(said, "what the done file says, as a carry gathers it").toEqual({
			landsParked: true,
			parked: { ...PARKED, warm: warmAlong(SESSION), warmBytes: bytes },
		});
		expect(staged.placed, "what is placed with the done file").toEqual([
			warmAlong(SESSION),
		]);
		expect(staged.said.landsParked, "read again").toBe(true);
		expect(
			asked.times,
			"asked over both words, the file and a second read",
		).toBe(1);
	});

	it("says neither word and places no carry where it rests no longer as they are read", () => {
		let rests = true;
		const { rest } = resting(() => rests, CARRY);
		const staged = restStaged(rest, staging());

		rests = false;

		expect(
			JSON.parse(JSON.stringify({ ...staged.said })),
			"what its done file is written with",
		).toEqual({});
		expect(
			staged.placed,
			"a carry of its warming beside a done file that names none",
		).toEqual([]);
	});

	it("says it rests and places nothing where its pi held no warming", () => {
		const { rest } = resting(() => true, undefined);
		const into = staging();

		const staged = restStaged(rest, into);

		expect({ ...staged.said }, "what the done file says").toEqual({
			landsParked: true,
			parked: PARKED,
		});
		expect(staged.placed, "what is placed with it").toEqual([]);
		expect(readdirSync(into), "what staging holds").toEqual([]);
	});
});

describe("a resting session's warming, staged to go beside its done file", () => {
	it("is the carry its pi held, under the name a parked landing reads", () => {
		const into = staging();

		restStaged(resting(() => true, CARRY).rest, into);

		expect(
			warmingCarryIn(readFileSync(join(into, warmAlong(SESSION))), SESSION),
			"the carry as a landing reads it",
		).toEqual(CARRY);
	});

	it("is read as its done file is and dated when its cache entry was last refreshed", () => {
		const into = staging();

		restStaged(resting(() => true, CARRY).rest, into);

		const laid = statSync(join(into, warmAlong(SESSION)));
		// A node of another account shares the handover, and passes over
		// a file it may not read: the done file would name a warming that
		// never crossed.
		expect(
			laid.mode & 0o777,
			"whoever reads the done file beside it reads it",
		).toBe(0o666 & ~process.umask());
		expect(laid.mtimeMs, "the time a neighbour reads as its refresh").toBe(
			REFRESHED,
		);
	});

	it("leaves nothing else where it was staged", () => {
		const into = staging();

		restStaged(resting(() => true, CARRY).rest, into);

		expect(readdirSync(into), "what staging holds").toEqual([
			warmAlong(SESSION),
		]);
	});

	it("is refused where it is more than the share takes, and leaves nothing staged", () => {
		const into = staging();

		expect(
			() => restStaged(resting(() => true, CARRY).rest, into, 8),
			"a carry the share would drop on its way",
		).toThrow(/more than the share takes \(8\)/);
		expect(readdirSync(into), "what staging holds").toEqual([]);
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
