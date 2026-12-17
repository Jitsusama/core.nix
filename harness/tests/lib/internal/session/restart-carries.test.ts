/**
 * What goes with a session rather than holding it, by what carries it:
 * a bash call within its watch by a park that keeps calls and by a
 * start again, a wait for word by a start again alone, and nothing
 * where nothing carries. And the mark a plain pi's park watch leaves,
 * by which a wait is written without what it had read.
 */

import { describe, expect, it } from "vitest";
import {
	goesAlong,
	quitsToStartAgain,
	startsAgainOn,
	startsAnew,
} from "../../../../lib/internal/session/restart-carries.ts";
import { CALLS_WATCHED_MS } from "../../../../lib/internal/shell/carried.ts";
import { SENSE_WAIT_WORK } from "../../../../lib/mesh/sense.ts";

/** Now, on the asker's clock: past a day, so a call can be a day old. */
const NOW = 2 * CALLS_WATCHED_MS;

/** A bash call's carry, begun a minute ago. */
const CALL = {
	kind: "shell",
	keep: "/kept/a-call",
	pid: 2 ** 22 + 1,
	mark: "a-mark",
	startedAt: NOW - 60_000,
};

/** A wait for word's carry. */
const WAIT = { kind: SENSE_WAIT_WORK, until: NOW + 60_000, cell: "5GV2AH" };

describe("what goes with a session rather than holding it", () => {
	it("is nothing where nothing carries", () => {
		expect(goesAlong(CALL, false, NOW), "a call").toBe(false);
		expect(goesAlong(WAIT, false, NOW), "a wait").toBe(false);
	});

	it("is a call within its watch, and no wait, by a park that keeps calls", () => {
		expect(goesAlong(CALL, "calls", NOW), "a call").toBe(true);
		expect(goesAlong(WAIT, "calls", NOW), "a wait").toBe(false);
	});

	it("is a call within its watch and a wait for word, by a start again", () => {
		expect(goesAlong(CALL, "start", NOW), "a call").toBe(true);
		expect(goesAlong(WAIT, "start", NOW), "a wait").toBe(true);
	});

	it("is no call a day old or past its time limit, by either", () => {
		const old = { ...CALL, startedAt: NOW - CALLS_WATCHED_MS };
		const late = { ...CALL, deadline: NOW - 1 };

		for (const by of ["calls", "start"] as const) {
			expect(goesAlong(old, by, NOW), `a day old, by ${by}`).toBe(false);
			expect(goesAlong(late, by, NOW), `past its limit, by ${by}`).toBe(false);
		}
	});

	it("is no fleet's or review round's carry, by a start again", () => {
		expect(goesAlong({ kind: "subagent" }, "start", NOW), "a fleet").toBe(
			false,
		);
		expect(goesAlong({ kind: "review-round" }, "start", NOW), "a round").toBe(
			false,
		);
	});
});

describe("the mark a start again leaves on its process", () => {
	it("says its node takes its senses anew only where a plain pi's park watch armed it", () => {
		const seat = startsAgainOn("/logs/a-seat.jsonl");
		expect(startsAnew(), "armed as a seat's").toBe(false);

		const plain = startsAgainOn("/logs/a-plain-pi.jsonl", true);
		expect(startsAnew(), "armed by a park watch").toBe(true);
		expect(quitsToStartAgain("/logs/a-plain-pi.jsonl"), "its quit").toBe(true);

		plain();
		seat();
		expect(startsAnew(), "taken back").toBe(false);
		expect(quitsToStartAgain("/logs/a-plain-pi.jsonl"), "its quit").toBe(false);
	});

	it("keeps a mark that stood before one armed again on the same log", () => {
		const first = startsAgainOn("/logs/twice.jsonl", true);
		const second = startsAgainOn("/logs/twice.jsonl", true);

		second();
		expect(startsAnew(), "the first still stands").toBe(true);

		first();
		expect(startsAnew(), "taken back").toBe(false);
	});
});
