/**
 * The heavy work only a place knows is told by its machine's config,
 * since the package holds no build tool's name and no repository's: a
 * machine told none is told none, an empty list is told, and one told
 * wrongly says which key failed and how, in fixed words. Each key is
 * settled on its own, beside the section's other keys, in one read.
 */

import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	type SettledHeavy,
	settledHeavy,
	settledPlace,
	whyNoHeavy,
} from "../../../../lib/internal/workplace/heavy.ts";

const PATH = "/home/someone/.config/pi/agentic-harness.pi/config.json";

/** A config that loaded, holding `sections`. */
function loaded(sections: Record<string, unknown>): ConfigLoadResult {
	return { ok: true, path: PATH, config: { version: 1, sections } };
}

/** What a config whose `workplace` section is `section` settles. */
const settledBy = (section: unknown): SettledHeavy =>
	settledHeavy(loaded({ workplace: section }));

/** A builder told every way one can be, of no place's own name. */
const FORGE = {
	program: "forge",
	builds: ["make", "ship"],
	tests: ["prove"],
	environments: ["pitch"],
	evaluates: { verb: "run", target: ":grades" },
};

/** A checkout told every way one can be. */
const DEPOT = {
	home: "depot",
	git: "store/git",
	roots: ["trees/*/work", "work"],
	apart: "/mnt/depot",
};

const many = <One>(count: number, one: (at: number) => One): One[] =>
	Array.from({ length: count }, (_, at) => one(at));

describe("the heavy builders a machine's config tells", () => {
	it("are each a program and what its verbs do, as written", () => {
		const builders = [FORGE, { program: "camp", environments: ["pitch"] }];

		expect(settledBy({ heavyBuilders: builders })).toEqual({
			heavyBuilders: builders,
		});
	});

	it("are none where the section tells none, and an empty list is told", () => {
		expect(settledBy({ ownMachine: "tern" })).toEqual({});
		expect(settledHeavy(loaded({}))).toEqual({});
		expect(settledBy({ heavyBuilders: [] })).toEqual({ heavyBuilders: [] });
	});

	it.each([
		["only tests", { program: "forge", tests: ["prove"] }],
		[
			"only its run of evaluation tests",
			{ program: "forge", evaluates: { verb: "run", target: "//a:grades" } },
		],
		["a name with a dot and a plus", { program: "g++.12", builds: ["all"] }],
		["a verb with a hyphen", { program: "forge", builds: ["make-all"] }],
	])("take a builder that tells %s", (_what, builder) => {
		expect(settledBy({ heavyBuilders: [builder] })).toEqual({
			heavyBuilders: [builder],
		});
	});

	// Every word is put into a pattern a command is read by, so none is
	// taken that a pattern would read as more than its letters, and a
	// slip in one builder tells none: half a list would pass for whole.
	it.each([
		["is no list", FORGE],
		["holds what is no builder", ["forge"]],
		["names no program", [{ builds: ["make"] }]],
		["names a program by a path", [{ program: "bin/forge", builds: ["make"] }]],
		["names a program led by a hyphen", [{ program: "-forge", builds: ["x"] }]],
		["names a program with a space", [{ program: "for ge", builds: ["make"] }]],
		["names a program as a pattern", [{ program: "f.*", builds: ["make"] }]],
		["tells a builder no verb", [{ program: "forge" }]],
		["tells an empty list of verbs", [{ program: "forge", builds: [] }]],
		["tells a verb that is an option", [{ program: "forge", builds: ["-x"] }]],
		["tells a verb of two words", [{ program: "forge", builds: ["make it"] }]],
		["tells verbs as one word", [{ program: "forge", builds: "make" }]],
		[
			"tells more verbs than a reading stays quick over",
			[{ program: "forge", builds: many(9, (at) => `v${at}`) }],
		],
		[
			"tells evaluation tests no target",
			[{ program: "forge", evaluates: { verb: "run" } }],
		],
		[
			"tells evaluation tests a target with a space",
			[{ program: "forge", evaluates: { verb: "run", target: "a b" } }],
		],
		[
			"tells evaluation tests a key nothing reads",
			[{ program: "forge", evaluates: { verb: "run", target: ":g", on: 1 } }],
		],
		[
			"spells a builder's key another way",
			[{ program: "forge", build: ["make"] }],
		],
		[
			"tells more builders than a reading stays quick over",
			many(9, (at) => ({ program: `forge${at}`, builds: ["make"] })),
		],
		// A reader goes by a program's one entry, so the second would be
		// told and never read.
		[
			"tells one program twice",
			[
				{ program: "forge", builds: ["make"] },
				{ program: "forge", environments: ["pitch"] },
			],
		],
	])("are unread, as out of shape, where the list %s", (_how, builders) => {
		expect(settledBy({ heavyBuilders: builders })).toEqual({
			unread: { heavyBuilders: "shape" },
		});
	});
});

describe("the heavy checkouts a machine's config tells", () => {
	it("are each a folder of the home and what it holds, as written", () => {
		const checkouts = [DEPOT, { home: "src/annex" }];

		expect(settledBy({ heavyCheckouts: checkouts })).toEqual({
			heavyCheckouts: checkouts,
		});
	});

	it("take an empty list as told, and empty roots", () => {
		expect(settledBy({ heavyCheckouts: [] })).toEqual({ heavyCheckouts: [] });
		expect(
			settledBy({ heavyCheckouts: [{ home: "depot", roots: [] }] }),
		).toEqual({ heavyCheckouts: [{ home: "depot", roots: [] }] });
	});

	// A folder is joined to the home and put into a pattern, so one
	// that climbs, starts at the root or holds a pattern's marks is no
	// folder here.
	it.each([
		["is no list", DEPOT],
		["names no home", [{ git: "git" }]],
		["names a home from the root", [{ home: "/depot" }]],
		["names a home that climbs", [{ home: "../depot" }]],
		["names a home by the home's own mark", [{ home: "~/depot" }]],
		["names a home with a star", [{ home: "dep*" }]],
		["names a home ending in a slash", [{ home: "depot/" }]],
		["names a home with a space", [{ home: "my depot" }]],
		[
			"names a home deeper than a path is read",
			[{ home: many(9, () => "a").join("/") }],
		],
		["names a git that climbs", [{ home: "depot", git: "../git" }]],
		["names a git with a star", [{ home: "depot", git: "*" }]],
		["tells roots as one folder", [{ home: "depot", roots: "work" }]],
		["tells a root that climbs", [{ home: "depot", roots: ["trees/.."] }]],
		["tells a root of two stars", [{ home: "depot", roots: ["**"] }]],
		[
			"tells more roots than a reading stays quick over",
			[{ home: "depot", roots: many(9, (at) => `r${at}`) }],
		],
		["tells a folder apart within the home", [{ home: "d", apart: "mnt/d" }]],
		["tells a folder apart that climbs", [{ home: "d", apart: "/mnt/../d" }]],
		["tells a folder apart with a star", [{ home: "d", apart: "/mnt/*" }]],
		["spells a checkout's key another way", [{ home: "depot", root: ["a"] }]],
		[
			"tells more checkouts than a reading stays quick over",
			many(9, (at) => ({ home: `depot${at}` })),
		],
	])("are unread, as out of shape, where the list %s", (_how, checkouts) => {
		expect(settledBy({ heavyCheckouts: checkouts })).toEqual({
			unread: { heavyCheckouts: "shape" },
		});
	});
});

describe("each key of the heavy work, settled on its own", () => {
	it("leaves one told where the other is out of shape", () => {
		expect(
			settledBy({ heavyBuilders: [FORGE], heavyCheckouts: [{ home: "/x" }] }),
		).toEqual({
			heavyBuilders: [FORGE],
			unread: { heavyCheckouts: "shape" },
		});
	});

	// A key spelt another way would be passed over, and the machine
	// read as told none: it is refused instead, as its section's other
	// keys are.
	it.each([
		["heavyBuilders", "heavyBuilder"],
		["heavyBuilders", "heavybuilders"],
		["heavyBuilders", "heavy_builders"],
		["heavyBuilders", "heavy-builder"],
		["heavyCheckouts", "heavyCheckout"],
		["heavyCheckouts", "HeavyCheckouts"],
		["heavyCheckouts", "heavy_checkouts"],
	] as const)("leaves %s unread where it is spelt %s", (key, spelt) => {
		expect(settledBy({ [spelt]: [] })).toEqual({ unread: { [key]: "shape" } });
	});

	it("leaves both unread where the section is no object, or the config didn't load", () => {
		expect(settledBy(["heavyBuilders"])).toEqual({
			unread: { heavyBuilders: "section", heavyCheckouts: "section" },
		});
		expect(
			settledHeavy({ ok: false, path: PATH, error: "not JSON", how: "parse" }),
		).toEqual({
			unread: { heavyBuilders: "config", heavyCheckouts: "config" },
		});
	});

	it("is told with the machine and its timed projects, in one read of the config", async () => {
		let read = 0;
		const place = await settledPlace(async () => {
			read += 1;
			return loaded({
				workplace: {
					ownMachine: "tern",
					timedProjects: ["tideline"],
					heavyBuilders: [FORGE],
					heavyCheckouts: [DEPOT],
				},
			});
		});

		expect(place).toEqual({
			ownMachine: "tern",
			timedProjects: ["tideline"],
			heavyBuilders: [FORGE],
			heavyCheckouts: [DEPOT],
		});
		expect(read).toBe(1);
	});

	it("says each key's fault beside the other keys', none undoing another", async () => {
		const place = await settledPlace(async () =>
			loaded({
				workplace: {
					ownMachine: "tern",
					timedProjects: "tideline",
					heavyBuilders: [{ program: "forge" }],
					heavyCheckouts: [DEPOT],
				},
			}),
		);

		expect(place).toEqual({
			ownMachine: "tern",
			heavyCheckouts: [DEPOT],
			unread: { timedProjects: "shape", heavyBuilders: "shape" },
		});
	});
});

describe("why a key of the heavy work went unread, in fixed words", () => {
	it("names the key and the shape it is read in, where it was out of shape", () => {
		expect(whyNoHeavy("shape", "heavyBuilders")).toBe(
			"the workplace section of this machine's package config isn't in the shape read, where heavyBuilders, spelt so, is a list of at most 8 builders, each a program (a bare name of letters, digits and . _ + -) with at least one of builds, tests and environments (lists of at most 8 verbs, each a word led by a letter) or evaluates (a verb and a target, how a target's name ends)",
		);
		expect(whyNoHeavy("shape", "heavyCheckouts")).toBe(
			"the workplace section of this machine's package config isn't in the shape read, where heavyCheckouts, spelt so, is a list of at most 8 checkouts, each a home (a folder from the home folder, its parts of letters, digits and . _ -), with git (a folder within it), roots (at most 8 folders within it, a part of one may be *) and apart (a folder from the root) where it has them",
		);
	});

	it("says the section's own fault where the key had none of its own", () => {
		expect(whyNoHeavy("config", "heavyBuilders")).toBe(
			"this machine's package config couldn't be read",
		);
		expect(whyNoHeavy("beside", "heavyCheckouts")).toBe(
			'workplace is written beside "sections" in this machine\'s package config, not in it, where nothing reads it',
		);
	});
});
