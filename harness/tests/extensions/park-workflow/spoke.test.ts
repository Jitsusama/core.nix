/**
 * When its person last wrote to a session, as its log says, and how
 * long that keeps the idle clock from parking it.
 */

import { describe, expect, it } from "vitest";
import {
	judgedEntry,
	KEPT_BY_LINE,
	keptByLine,
	PERSON_HOLDS_MS,
	PERSON_SPOKE,
	spokeAtIn,
	spokeEntry,
	wroteLately,
} from "../../../extensions/park-workflow/spoke.ts";
import type { IdleWait } from "../../../lib/internal/session/idle-wait.ts";
import { NAMED_PARK_AFTER_MS } from "../../../lib/internal/session/park.ts";

const NOW = Date.parse("2026-12-05T05:00:00.000Z");
const MINUTE = 60 * 1000;
const HOUR = 60 * MINUTE;
const iso = (at: number) => new Date(at).toISOString();
const spoke = (at: number, written = at) => ({
	type: "custom",
	customType: PERSON_SPOKE,
	timestamp: iso(written),
	data: spokeEntry(at),
});
const message = (at: number) => ({ type: "message", timestamp: iso(at) });
const judged = (at: number) => ({
	type: "custom",
	customType: PERSON_SPOKE,
	timestamp: iso(at),
	data: judgedEntry(at),
});

describe("when its person last wrote to a session", () => {
	it("is the latest line its log says, past whatever came after", () => {
		const log = [
			spoke(NOW - 20 * HOUR),
			spoke(NOW - 7 * HOUR),
			message(NOW - 6 * HOUR),
			{ type: "custom", customType: "another", timestamp: iso(NOW) },
		];

		expect(spokeAtIn(log, NOW)).toBe(NOW - 7 * HOUR);
	});

	it("is the latest time written, not the entry logged last", () => {
		// Words sent from the launcher to a parked session are logged as
		// it wakes, after a line typed since.
		const log = [
			spoke(NOW - 3 * MINUTE),
			spoke(NOW - 40 * MINUTE, NOW - 2 * MINUTE),
		];

		expect(spokeAtIn(log, NOW)).toBe(NOW - 3 * MINUTE);
	});

	it("is none where the log says none within the day a line holds for", () => {
		expect(spokeAtIn([], NOW), "an empty log").toBeUndefined();
		expect(
			spokeAtIn([spoke(NOW - PERSON_HOLDS_MS), message(NOW)], NOW),
			"a line a day old",
		).toBeUndefined();
		expect(
			spokeAtIn(
				[
					{ ...spoke(NOW), data: { at: "no time" } },
					{ ...spoke(NOW), data: undefined },
				],
				NOW,
			),
			"entries that say no time",
		).toBeUndefined();
	});

	it("is none once a park has judged it, until a line written since", () => {
		const parked = [
			spoke(NOW - 20 * MINUTE),
			judged(NOW - 10 * MINUTE),
			message(NOW - MINUTE),
		];

		expect(spokeAtIn(parked, NOW), "judged").toBeUndefined();
		expect(
			spokeAtIn([...parked, spoke(NOW - MINUTE)], NOW),
			"a line since",
		).toBe(NOW - MINUTE);
		expect(judgedEntry(NOW - 10 * MINUTE), "what the log holds").toEqual({
			ended: iso(NOW - 10 * MINUTE),
		});
	});

	it("is none where an entry's own time can't be read, since nothing says how old it is", () => {
		expect(
			spokeAtIn(
				[
					{ ...spoke(NOW - MINUTE), timestamp: undefined },
					{ ...spoke(NOW - MINUTE), timestamp: "no time" },
				],
				NOW,
			),
		).toBeUndefined();
	});

	it("is never after its entry was logged, whatever a clock ahead wrote", () => {
		expect(spokeAtIn([spoke(NOW + MINUTE, NOW)], NOW), "logged now").toBe(NOW);
		expect(
			spokeAtIn([spoke(NOW + 90 * MINUTE, NOW - 30 * MINUTE)], NOW),
			"logged half an hour ago, its day ends half an hour sooner",
		).toBe(NOW - 30 * MINUTE);
	});

	// A log from before every session kept an entry holds their line
	// only as the message it was.
	it("is their own last line where the log kept no entry for it", () => {
		expect(
			spokeAtIn([message(NOW - 3 * HOUR)], NOW, NOW - 3 * HOUR),
			"a line and no entry",
		).toBe(NOW - 3 * HOUR);
		expect(
			spokeAtIn([spoke(NOW - 2 * HOUR)], NOW, NOW - 3 * HOUR),
			"an entry written since",
		).toBe(NOW - 2 * HOUR);
		expect(
			spokeAtIn([spoke(NOW - 5 * HOUR)], NOW, NOW - 3 * HOUR),
			"a line written since the last entry",
		).toBe(NOW - 3 * HOUR);
		expect(spokeAtIn([], NOW, NOW + HOUR), "never after now").toBe(NOW);
		expect(
			spokeAtIn([], NOW, NOW - PERSON_HOLDS_MS),
			"a line a day old",
		).toBeUndefined();
		expect(spokeAtIn([], NOW, Number.NaN), "no time").toBeUndefined();
	});

	it("is none where a park judged their own last line, until one written since", () => {
		const parked = [message(NOW - 20 * MINUTE), judged(NOW - 10 * MINUTE)];

		expect(
			spokeAtIn(parked, NOW, NOW - 20 * MINUTE),
			"written before the park",
		).toBeUndefined();
		expect(
			spokeAtIn(parked, NOW, NOW - 10 * MINUTE),
			"written as it parked",
		).toBeUndefined();
		expect(
			spokeAtIn([...parked, message(NOW - MINUTE)], NOW, NOW - MINUTE),
			"written since",
		).toBe(NOW - MINUTE);
	});
});

describe("whether its person wrote to a session lately", () => {
	it("is so for a day past their line, and not where they wrote none", () => {
		expect(wroteLately(undefined, NOW), "no line").toBe(false);
		expect(wroteLately(NOW, NOW), "just now").toBe(true);
		expect(
			wroteLately(NOW - PERSON_HOLDS_MS + 1, NOW),
			"a moment short of the day",
		).toBe(true);
		expect(wroteLately(NOW - PERSON_HOLDS_MS, NOW), "a day ago").toBe(false);
		expect(PERSON_HOLDS_MS, "a day").toBe(24 * HOUR);
	});
});

describe("the idle wait of a session its person wrote to", () => {
	const HALF_HOUR = 30 * MINUTE;
	/** A wait of half an hour, kept from the clock for `why` if any. */
	const usual = (why?: string): IdleWait => ({
		due: (asked = false) =>
			asked || why === undefined ? HALF_HOUR : undefined,
		kept: () => why,
	});
	const at = (line: number | undefined, wait = usual()) =>
		keptByLine(
			wait,
			() => line,
			() => NOW,
		);

	it("is none for the day after their line, and the usual one outside it", () => {
		expect(at(NOW - MINUTE).due(), "a minute after").toBeUndefined();
		expect(
			at(NOW - PERSON_HOLDS_MS + 1).due(),
			"a moment short of the day",
		).toBeUndefined();
		expect(at(NOW - PERSON_HOLDS_MS).due(), "a day after").toBe(HALF_HOUR);
		expect(at(undefined).due(), "no line").toBe(HALF_HOUR);
	});

	it("reads their line at each ask, so one written keeps a running session", () => {
		let line: number | undefined;
		const wait = keptByLine(
			usual(),
			() => line,
			() => NOW,
		);

		expect(wait.due(), "before the line").toBe(HALF_HOUR);
		line = NOW;
		expect(wait.due(), "after it").toBeUndefined();
		line = undefined;
		expect(wait.due(), "a park judged it").toBe(HALF_HOUR);
	});

	it("answers their own Park by the usual wait all the same", () => {
		expect(at(NOW - MINUTE).due(true)).toBe(HALF_HOUR);
	});

	it("says their line keeps it, after whatever else keeps it from the clock", () => {
		expect(at(NOW - MINUTE).kept(), "their line").toBe(KEPT_BY_LINE);
		expect(KEPT_BY_LINE).toBe("its person wrote to it in the last day");
		expect(at(undefined).kept(), "no line").toBeUndefined();
		expect(at(NOW - PERSON_HOLDS_MS).kept(), "a day after").toBeUndefined();
		expect(
			at(NOW - MINUTE, usual("the switch keeps it awake")).kept(),
			"kept by its switch too",
		).toBe("the switch keeps it awake");
	});

	// The host's own tests prove parking so: they name a conversation
	// in the switch and type to it as its person.
	it("leaves one the switch names its two minutes, which whoever named it chose", () => {
		const named = at(NOW - MINUTE, {
			due: () => NAMED_PARK_AFTER_MS,
			kept: () => undefined,
		});

		expect(named.due()).toBe(NAMED_PARK_AFTER_MS);
		expect(named.due(true)).toBe(NAMED_PARK_AFTER_MS);
		expect(named.kept()).toBeUndefined();
	});

	it("says nothing keeps it where parking is off", () => {
		const off = at(NOW - MINUTE, {
			due: () => undefined,
			kept: () => undefined,
		});

		expect(off.kept()).toBeUndefined();
		expect(off.due()).toBeUndefined();
		expect(off.due(true)).toBeUndefined();
	});
});
