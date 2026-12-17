/**
 * The harness code the living sessions on each machine run, read out
 * of their presences: a whole commit a living session says, with when
 * the first of them loaded it, and never a parked session's.
 */

import { describe, expect, it } from "vitest";
import {
	codeRunOn,
	type RunSaid,
	withCodeRun,
} from "../../../lib/mesh/code-run.ts";

const OLD = "1111111111111111111111111111111111111111";
const NEW = "2222222222222222222222222222222222222222";
const SYSTEM = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;

/** A time as a presence says one. */
const iso = (at: number) => new Date(at).toISOString();

/** A session's presence on `machine`, running `runs` since `loaded`. */
function session(
	machine: string | undefined,
	runs: string,
	loaded: number,
	state: RunSaid["state"] = "listening",
): RunSaid {
	return {
		state,
		...(machine === undefined ? {} : { machine }),
		code: { runs, since: iso(loaded + MINUTE), loaded: iso(loaded) },
	};
}

describe("the code a machine's living sessions run", () => {
	it("is each commit a living session says, with when the first of them loaded it", () => {
		const run = codeRunOn(
			[
				session("kestrel", NEW, NOON - 5 * MINUTE),
				session("kestrel", NEW, NOON - 20 * MINUTE, "busy"),
				session("kestrel", OLD, NOON - 90 * MINUTE, "waiting"),
				session("osprey", OLD, NOON - 30 * MINUTE, "paused"),
			],
			"skiff",
		);

		expect(
			Object.fromEntries(run),
			"each machine's commits and their first load",
		).toEqual({
			kestrel: [
				{ commit: NEW, loaded: NOON - 20 * MINUTE },
				{ commit: OLD, loaded: NOON - 90 * MINUTE },
			],
			osprey: [{ commit: OLD, loaded: NOON - 30 * MINUTE }],
		});
	});

	// A parked session runs nothing until it is woken, and loads then
	// what its install holds by then.
	it("counts nothing for a parked session, nor for one that says no whole commit", () => {
		const run = codeRunOn(
			[
				session("kestrel", NEW, NOON, "parked"),
				session("kestrel", "agentic-harness-pi-0.1.0-22222222", NOON),
				{ state: "listening", machine: "kestrel" },
				{
					state: "listening",
					machine: "kestrel",
					code: { runs: OLD, since: "no time" },
				},
			],
			"skiff",
		);

		expect([...run], "the machines with code run").toEqual([]);
	});

	it("takes a session with no machine named as this machine's, and a stub as its own machine's", () => {
		const run = codeRunOn(
			[
				session(undefined, NEW, NOON),
				{ ...session("kestrel", OLD, NOON), relayedFrom: "tern" },
			],
			"skiff",
		);

		expect([...run.keys()].sort(), "the machines with code run").toEqual([
			"skiff",
			"tern",
		]);
	});

	it("falls back on when it came to stand so, for a session that says no load", () => {
		const run = codeRunOn(
			[
				{
					state: "listening",
					machine: "kestrel",
					code: { runs: NEW, since: iso(NOON) },
				},
			],
			"skiff",
		);

		expect(run.get("kestrel"), "kestrel's code").toEqual([
			{ commit: NEW, loaded: NOON },
		]);
	});
});

describe("the machines the person works at, with the code run on each", () => {
	it("puts a machine's code beside its build, and none beside one with no living session", () => {
		const built = [
			{ machine: "kestrel", commit: SYSTEM, since: NOON },
			{ machine: "osprey", commit: SYSTEM, since: NOON },
		];

		expect(
			withCodeRun(built, [session("kestrel", NEW, NOON - MINUTE)], "skiff"),
			"each machine as built, with its code",
		).toEqual([
			{
				machine: "kestrel",
				commit: SYSTEM,
				since: NOON,
				code: [{ commit: NEW, loaded: NOON - MINUTE }],
			},
			{ machine: "osprey", commit: SYSTEM, since: NOON },
		]);
	});
});
