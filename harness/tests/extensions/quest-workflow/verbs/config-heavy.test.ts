/**
 * The heavy work `quest config` says the machine's config tells, a
 * line for its builders and one for its checkouts: what is told, that
 * none is, by the config's own word or by its silence, or why none
 * was read, with what the queue reads in a key's place where it reads
 * anything.
 */

import { describe, expect, it } from "vitest";
import { heavySaid } from "../../../../extensions/quest-workflow/verbs/config-heavy.ts";
import { BEFORE_TOLD } from "../../../../lib/internal/priority/told-before.ts";

const BUILDERS = [
	{
		program: "forge",
		builds: ["make", "ship"],
		tests: ["prove"],
		evaluates: { verb: "run", target: ":grades" },
	},
	{ program: "camp", environments: ["pitch"] },
];
const CHECKOUTS = [
	{
		home: "depot",
		git: "store",
		roots: ["trees/*/work", "work"],
		apart: "/mnt/depot",
	},
	{ home: "src/annex" },
];

/** What the queue reads for a key untold, of no place's own name. */
const READ = {
	heavyBuilders: [{ program: "anvil", builds: ["strike"] }],
	heavyCheckouts: [{ home: "yard" }],
};
const NOTHING = { heavyBuilders: [], heavyCheckouts: [] };

describe("the heavy work the config's report says", () => {
	it("is each builder with what its verbs do, and each checkout with what it holds", () => {
		expect(
			heavySaid({ heavyBuilders: BUILDERS, heavyCheckouts: CHECKOUTS }),
		).toEqual([
			"Heavy builders: forge (builds make, ship; tests prove; evaluates run of a target ending :grades), camp (environments pitch)",
			"Heavy checkouts: ~/depot (git store; roots trees/*/work, work; apart /mnt/depot), ~/src/annex",
		]);
	});

	it("is none, as told, for an empty list, with nothing read in its place", () => {
		expect(heavySaid(NOTHING)).toEqual([
			"Heavy builders: none, as told",
			"Heavy checkouts: none, as told",
		]);
	});

	it("says a key left out is told none, and what the queue reads in its place", () => {
		expect(heavySaid({ heavyBuilders: BUILDERS }, READ)).toEqual([
			"Heavy builders: forge (builds make, ship; tests prove; evaluates run of a target ending :grades), camp (environments pitch)",
			"Heavy checkouts: none told, so read as the queue knew them before a config told any: ~/yard",
		]);
		expect(heavySaid({}, NOTHING)).toEqual([
			"Heavy builders: none told",
			"Heavy checkouts: none told",
		]);
	});

	it("says why a key was not read, and what the queue reads in its place", () => {
		const [builders, checkouts] = heavySaid(
			{ unread: { heavyBuilders: "shape", heavyCheckouts: "beside" } },
			READ,
		);

		expect(builders).toMatch(
			/^Heavy builders: none read, since the workplace section of this machine's package config isn't in the shape read, where heavyBuilders, spelt so, is a list of at most 8 builders, .*, so read as the queue knew them before a config told any: anvil \(builds strike\)$/u,
		);
		expect(checkouts).toBe(
			'Heavy checkouts: none read, since workplace is written beside "sections" in this machine\'s package config, not in it, where nothing reads it, so read as the queue knew them before a config told any: ~/yard',
		);
	});

	// Left to itself it reads what the queue does (`heavyOf`), so the
	// report and the queue can't say two things.
	it("reads, for a key untold, what the queue reads", () => {
		const known = BEFORE_TOLD.heavyBuilders.map(({ program }) => program);
		const [builders, checkouts] = heavySaid({});

		for (const program of known) expect(builders).toContain(`${program} (`);
		expect(builders).toMatch(
			/^Heavy builders: none told, so read as the queue knew them before a config told any: /u,
		);
		expect(checkouts).toContain(`~/${BEFORE_TOLD.heavyCheckouts[0]?.home} (`);
	});
});
