/**
 * The heavy work the queue knew by name before a config could tell
 * it, read only for a key a machine's config doesn't tell.
 *
 * Until December 2026 the queue held one place's build tool and
 * repository in its own code. They are a place's to tell now
 * (`lib/internal/workplace/heavy.ts`), and the config that tells them
 * reaches a machine apart from this package: a cloud machine keeps
 * the config it was made with and takes a newer harness later, and
 * about sixty of them were stopped that day, each to start again on
 * its old config (PUR3W9, 16 December). Read as told nothing, such a
 * machine would give no walk and no build of that place a turn. So a
 * key its config doesn't tell is read as these lists, which are what
 * the code held, word for word, and a machine's order of work is the
 * same before its config tells them and after.
 *
 * This file is the one place the package still names them, and it
 * goes whole, with what reads it (`told-workplace.ts`), once every
 * machine's config tells both keys: a machine told nothing is then
 * one with no heavy work of its own. Nothing is added here.
 */

import type { Heavy } from "../workplace/heavy.ts";

/** What the queue read before a config told it, key by key. */
export const BEFORE_TOLD: Required<Heavy> = {
	heavyBuilders: [
		{
			program: "tec",
			builds: ["build", "install"],
			tests: ["test"],
			evaluates: { verb: "run", target: ":evalTests" },
		},
		{ program: "dev", environments: ["up"] },
	],
	heavyCheckouts: [
		{
			home: "world",
			git: "git",
			roots: ["trees/*/src", "src"],
			apart: "/world/home/world",
		},
	],
};
