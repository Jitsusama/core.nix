/**
 * The heavy work the queue's cases tell it: a made-up place's build
 * tool, the tool that makes its environments and its one heavy
 * checkout, in the shape a machine's config tells its own
 * (`lib/internal/workplace/heavy.ts`).
 *
 * What reads a command is handed these lists, as it is handed a
 * machine's. So a case leans on no list the package still holds for a
 * config that tells none (`told-before.ts`), and goes on passing once
 * that file is gone; only the cases of that fallback itself read it.
 */

import type { Heavy } from "../../../../lib/internal/workplace/heavy.ts";

/** A place as its config would tell it, both keys told. */
export const PLACE_TOLD: Required<Heavy> = {
	heavyBuilders: [
		{
			program: "tex",
			builds: ["build", "install"],
			tests: ["test"],
			evaluates: { verb: "run", target: ":evalTests" },
		},
		{ program: "dex", environments: ["up"] },
	],
	heavyCheckouts: [
		{
			home: "wharf",
			git: "git",
			roots: ["trees/*/src", "src"],
			apart: "/wharf/home/wharf",
		},
	],
};
