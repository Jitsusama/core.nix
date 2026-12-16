/**
 * The heavy builders and checkouts as a machine's queue and guards ask
 * them: what its config tells, an empty list as told, and for a key
 * the config doesn't tell or can't be read, what the queue knew before
 * a config could tell it, so a machine whose config is older than its
 * harness orders its work as it did. A key that can't be read is said
 * to the person once, with what is read in its place.
 */

import { describe, expect, it } from "vitest";
import { kindOf } from "../../../../lib/internal/priority/queue.ts";
import { BEFORE_TOLD } from "../../../../lib/internal/priority/told-before.ts";
import {
	heavyOf,
	toldByConfig,
	toldWorkplace,
} from "../../../../lib/internal/priority/told-workplace.ts";
import {
	type SettledPlace,
	settledHeavy,
} from "../../../../lib/internal/workplace/heavy.ts";
import type { AsideContext } from "../../../../lib/ui/aside.ts";

/** A session that keeps what its person is warned of on its screen. */
function session(): AsideContext & { warned: string[] } {
	const warned: string[] = [];
	const ui = {
		notify: (said: string, level?: string) => {
			warned.push(`${level}: ${said}`);
		},
	} as AsideContext["ui"];
	return { warned, hasUI: true, ui };
}

const BUILDERS = [{ program: "forge", builds: ["make"] }];
const CHECKOUTS = [{ home: "depot", git: "store" }];
const home = "/home/someone";

const AS_BEFORE = (what: string) =>
	`This machine's heavy ${what} are read as the queue knew them before a config told any`;
const SHAPE =
	"the workplace section of this machine's package config isn't in the shape read, where";
const NAMES = "`quest config` names the file.";

describe("the heavy work a machine's queue reads", () => {
	it("is what its config tells, and nothing the queue knew before", async () => {
		const settled = { heavyBuilders: BUILDERS, heavyCheckouts: CHECKOUTS };
		const here = session();

		expect(heavyOf(settled)).toEqual(settled);
		expect(await toldWorkplace(async () => settled)(here)).toEqual(settled);
		expect(await toldByConfig(async () => settled)).toEqual(settled);
		expect(here.warned).toEqual([]);
	});

	// A place with no builder of its own says so, and is told none:
	// only a key left out is read as before.
	it("is none for a key told an empty list", async () => {
		const none = { heavyBuilders: [], heavyCheckouts: [] };
		const [known] = BEFORE_TOLD.heavyBuilders;
		const build = `${known?.program} ${known?.builds?.[0]} //a:b`;

		expect(heavyOf(none)).toEqual(none);
		expect(kindOf(build, { ...heavyOf(none), home })).toBeUndefined();
		expect(kindOf(build, { ...heavyOf({}), home })).toBe("build");
	});

	it("is what the queue knew before, for each key its config doesn't tell", async () => {
		const here = session();

		expect(heavyOf({})).toEqual(BEFORE_TOLD);
		expect(heavyOf({ heavyBuilders: BUILDERS })).toEqual({
			heavyBuilders: BUILDERS,
			heavyCheckouts: BEFORE_TOLD.heavyCheckouts,
		});
		expect(heavyOf({ heavyCheckouts: CHECKOUTS })).toEqual({
			heavyBuilders: BEFORE_TOLD.heavyBuilders,
			heavyCheckouts: CHECKOUTS,
		});
		expect(
			await toldWorkplace(async () => ({ ownMachine: "tern" }))(here),
		).toEqual({ ownMachine: "tern", ...BEFORE_TOLD });
		expect(here.warned, "a key left out is no fault").toEqual([]);
	});

	// What the queue knew is written as a config would tell it, so the
	// config that takes its place can say the same lists word for word.
	it("knew before only what a config can tell", () => {
		const loaded = {
			ok: true,
			path: "/config.json",
			config: { version: 1, sections: { workplace: BEFORE_TOLD } },
		} as const;

		expect(settledHeavy(loaded)).toEqual(BEFORE_TOLD);
	});
});

describe("a key of the heavy work that can't be read", () => {
	it.each([
		[
			"its builders are out of shape",
			{ unread: { heavyBuilders: "shape" }, heavyCheckouts: CHECKOUTS },
			{ heavyBuilders: BEFORE_TOLD.heavyBuilders, heavyCheckouts: CHECKOUTS },
			new RegExp(
				`^${AS_BEFORE("builders")}: ${SHAPE} heavyBuilders, spelt so, is a list of at most 8 builders, .*\\. ${NAMES}$`,
				"u",
			),
		],
		[
			"its checkouts are out of shape",
			{ unread: { heavyCheckouts: "shape" }, heavyBuilders: BUILDERS },
			{ heavyBuilders: BUILDERS, heavyCheckouts: BEFORE_TOLD.heavyCheckouts },
			new RegExp(
				`^${AS_BEFORE("checkouts")}: ${SHAPE} heavyCheckouts, spelt so, is a list of at most 8 checkouts, .*\\. ${NAMES}$`,
				"u",
			),
		],
		// Each key's shape is its own to say.
		[
			"both are out of shape",
			{ unread: { heavyBuilders: "shape", heavyCheckouts: "shape" } },
			BEFORE_TOLD,
			new RegExp(
				`^${AS_BEFORE("builders")}: ${SHAPE} heavyBuilders, .*\\. ${AS_BEFORE("checkouts")}: ${SHAPE} heavyCheckouts, .*\\. ${NAMES}$`,
				"u",
			),
		],
		// One fault took both, so it is said once for the two.
		[
			"both are written beside the sections",
			{ unread: { heavyBuilders: "beside", heavyCheckouts: "beside" } },
			BEFORE_TOLD,
			new RegExp(
				`^${AS_BEFORE("builders and checkouts")}: workplace is written beside "sections" in this machine's package config, not in it, where nothing reads it\\. ${NAMES}$`,
				"u",
			),
		],
	] as const)(
		"is read as before where %s, said once with why",
		async (_how, settled: SettledPlace, read, warning) => {
			const told = toldWorkplace(async () => settled);
			const here = session();

			expect([await told(here), await told(here)]).toEqual([read, read]);
			expect(here.warned).toHaveLength(1);
			expect(here.warned[0]?.replace(/^warning: /u, "")).toMatch(warning);
			expect(await toldByConfig(async () => settled)).toEqual(read);
		},
	);

	it("is said after what the same fault undoes of the machine and its timed runs", async () => {
		const unread = {
			ownMachine: "config",
			timedProjects: "config",
			heavyBuilders: "config",
			heavyCheckouts: "config",
		} as const;
		const here = session();

		expect(await toldWorkplace(async () => ({ unread }))(here)).toEqual(
			BEFORE_TOLD,
		);
		expect(here.warned).toEqual([
			`warning: No heavy build and no elsewhere run is refused on this machine, and none of its runs is timed: this machine's package config couldn't be read, so nothing says whether it is the person's own or which projects are timed. ${AS_BEFORE("builders and checkouts")}: this machine's package config couldn't be read. ${NAMES}`,
		]);
	});

	it("is read as before where the config's reader throws, the person told", async () => {
		const here = session();
		const told = toldWorkplace(async () => {
			throw new Error("no leave");
		});

		expect(await told(here)).toEqual(BEFORE_TOLD);
		expect(here.warned).toHaveLength(1);
		expect(here.warned[0]).toContain(AS_BEFORE("builders and checkouts"));
	});
});
