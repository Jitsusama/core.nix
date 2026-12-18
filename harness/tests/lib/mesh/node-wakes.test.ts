/**
 * Whether a worker machine's node wakes a parked session for a
 * message, read from what the node says of its own build: only a row
 * for this machine whose revision is the build of 13 December or later
 * says it does, and everything short of that says why not. A later
 * build is asked of a session that rests on a sense, which an older
 * node let go of as the session parked.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Ran } from "../../../lib/internal/reload/begins-asked.ts";
import {
	nodeWakesNot,
	SENSES_WAKE_SINCE,
	sensesWakeNot,
	WAKES_SINCE,
} from "../../../lib/mesh/node-wakes.ts";

let state: string;
/** Each program asked, with its words. */
let asked: string[][];

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "node-wakes-"));
	mkdirSync(join(state, "mycelium"));
	writeFileSync(join(state, "mycelium", "machine"), "kestrel\n");
	asked = [];
});
afterEach(() => {
	rmSync(state, { recursive: true, force: true });
});

/** A day after the first build that wakes one, in milliseconds. */
const NOW = (WAKES_SINCE + 86_400) * 1000;

/** Why this machine's node wouldn't wake one, where the node answers `ran`. */
const unwoken = (ran: Ran): string | undefined =>
	nodeWakesNot(
		{ XDG_STATE_HOME: state },
		(program, words) => {
			asked.push([program, ...words]);
			return ran;
		},
		() => NOW,
	);

/** The node's answer for a machine's row holding `row`. */
const row = (machine: object): Ran => ({
	status: 0,
	stdout: JSON.stringify({ Ok: { Machine: { name: "kestrel", ...machine } } }),
});

describe("whether a worker machine's node wakes a parked session for a message", () => {
	it("asks the node for this machine's own row", () => {
		unwoken(row({ revision: WAKES_SINCE }));

		expect(asked).toEqual([["mycelium", "machines", "kestrel", "-o", "json"]]);
	});

	it.each([
		{ build: "the first build that does", revision: WAKES_SINCE },
		{ build: "a build of today", revision: NOW / 1000 },
		{ build: "one a clock a day ahead cut", revision: NOW / 1000 + 86_400 },
	])("is so on $build", ({ revision }) => {
		expect(unwoken(row({ revision }))).toBeUndefined();
	});

	it("is not so on a build from before it, which wakes for a steer alone", () => {
		expect(unwoken(row({ revision: WAKES_SINCE - 1 }))).toBe(
			"its worker machine's node is a build from before 13 December, which wakes a parked session for a steer alone and never for a message",
		);
	});

	it.each([
		{ said: "a row with no revision", ran: row({}) },
		{
			said: "a revision of 0, which mycelium reads as none",
			ran: row({ revision: 0 }),
		},
		{ said: "a revision that is no number", ran: row({ revision: "new" }) },
		{
			said: "a list of machines",
			ran: { status: 0, stdout: '{"Ok":{"Machines":[]}}' },
		},
	])("is not so where the node says $said", ({ ran }) => {
		expect(unwoken(ran)).toBe(
			"its node doesn't say what build it runs, so nothing shows it would wake a parked session for a message",
		);
	});

	it("is not so where the node refuses the ask, saying how it ended", () => {
		expect(unwoken({ status: 1, stdout: "" })).toBe(
			"its node didn't say what build it runs (exit 1), so nothing shows it would wake a parked session for a message",
		);
	});

	it("is not so where the node says a build of more than a day from now, which mycelium believes nothing of", () => {
		expect(unwoken(row({ revision: NOW / 1000 + 86_401 }))).toBe(
			"its node says a build committed more than a day from now, so nothing shows it would wake a parked session for a message",
		);
	});

	it.each([
		{ how: "didn't answer in time", failed: "ETIMEDOUT" },
		{ how: "is no program here", failed: "ENOENT" },
	])("is not so where mycelium $how, saying which", ({ failed }) => {
		expect(unwoken({ status: null, stdout: "", failed })).toBe(
			`its node didn't say what build it runs (${failed}), so nothing shows it would wake a parked session for a message`,
		);
	});

	it("is not so where what the node printed can't be read", () => {
		expect(unwoken({ status: 0, stdout: "mycelium: no such verb" })).toMatch(
			/^its node's build couldn't be read \(.+\), so nothing shows/u,
		);
	});

	it("is not so where this machine's name can't be read, asking nothing", () => {
		writeFileSync(join(state, "mycelium", "machine"), "\n");

		expect(unwoken(row({ revision: WAKES_SINCE }))).toBe(
			"its node's build couldn't be read (this machine's record of its name names no machine), so nothing shows it would wake a parked session for a message",
		);
		expect(asked).toEqual([]);
	});
});

describe("whether a worker machine's node wakes a parked session for what it senses", () => {
	/** Why this machine's node wouldn't wake one so, where it answers `ran`. */
	const unkept = (ran: Ran): string | undefined =>
		sensesWakeNot(
			{ XDG_STATE_HOME: state },
			(program, words) => {
				asked.push([program, ...words]);
				return ran;
			},
			() => (SENSES_WAKE_SINCE + 3600) * 1000,
		);

	it("is so from the first build that does, asking the node for this machine's own row", () => {
		expect(unkept(row({ revision: SENSES_WAKE_SINCE }))).toBeUndefined();
		expect(asked).toEqual([["mycelium", "machines", "kestrel", "-o", "json"]]);
	});

	it("is not so on a build from before it, though that one wakes a parked session for a message", () => {
		const before = row({ revision: SENSES_WAKE_SINCE - 1 });

		expect(unkept(before)).toBe(
			"its worker machine's node is a build from before it woke a parked session for what it senses, so what it rests on would move unheard",
		);
		expect(
			nodeWakesNot(
				{ XDG_STATE_HOME: state },
				() => before,
				() => SENSES_WAKE_SINCE * 1000,
			),
			"a message still wakes one there",
		).toBeUndefined();
	});

	it("is not so on the build that first kept a parked session's senses, which woke none for them", () => {
		// That build held a park for sensing only by the node's own mark,
		// and a session the idle clock parks marks its hold itself: twice
		// a made session slept there through its change's close.
		const keptUnwoken = 1_797_583_050;

		expect(unkept(row({ revision: keptUnwoken }))).toBe(
			"its worker machine's node is a build from before it woke a parked session for what it senses, so what it rests on would move unheard",
		);
	});

	it.each([
		{
			said: "says no build",
			ran: row({}),
			why: "its node doesn't say what build it runs",
		},
		{
			said: "is no program here",
			ran: { status: null, stdout: "", failed: "ENOENT" },
			why: "its node didn't say what build it runs (ENOENT)",
		},
	])("is not so where the node $said, saying which", ({ ran, why }) => {
		expect(unkept(ran)).toBe(
			`${why}, so nothing shows it would wake a parked session for what it senses`,
		);
	});
});
