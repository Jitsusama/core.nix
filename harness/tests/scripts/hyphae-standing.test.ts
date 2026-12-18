/**
 * The measure's count of the hyphae that stand with no end: each
 * hypha a cell is on once, by what its mission says ends it, as a
 * cell's presence says it or, where it says none, as the hypha's
 * README here states it; the section; and the rows offered where a
 * run from another machine reads them.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Mission } from "../../lib/internal/quest/fields/mission.ts";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	formatStanding,
	hyphaeStanding,
	STANDING_COUNT,
	standingCounted,
	standingOfDay,
} from "../../scripts/hyphae-standing.ts";

const DAY = "2026-12-16";
const NOW = Date.parse("2026-12-17T11:10:00.000Z");
const AT = "2026-12-15T08:13:36.181Z";

let minted = 0;
// Each case mints its sessions from one, so none means what it does
// only because of the cases before it.
beforeEach(() => {
	minted = 0;
});

/** A presence as its file gives one, on a session of its own. */
function presence(
	given: Record<string, unknown> = {},
): Record<string, unknown> {
	minted += 1;
	const tail = String(minted).padStart(12, "0");
	return {
		session: `019a0000-0000-7000-8000-${tail}`,
		addresses: [`CELL${String(minted).padStart(2, "0")}`],
		groups: [],
		...given,
	};
}

/** A mission that stands as `standing`, or ends on `when`. */
function mission(end: Mission["end"]): Mission {
	return {
		purpose: "Keep the kestrel's cache within its bound.",
		end,
		by: "cell",
		at: AT,
		changes: 0,
	};
}

const KEEPS = "QEST-20261201-KESTRL";
const OWNS = "QEST-20261202-OSPREY";
const ENDS = "QEST-20261203-SKIFF1";
const SILENT = "QEST-20261204-TERN00";

/** A day's cells: two on one keeper's hypha, one parked. */
const cells = () => [
	presence({ quest: KEEPS, mission: mission({ standing: "keeper" }) }),
	presence({
		quest: KEEPS,
		state: "parked",
		mission: mission({ standing: "keeper" }),
	}),
	// Its own machine holds no README of its hypha, so it says none.
	presence({ quest: OWNS, machine: "osprey" }),
	presence({ quest: ENDS, mission: mission({ when: "The cache holds." }) }),
	presence({ quest: SILENT }),
	presence({}),
];

/** The README this machine keeps of the one hypha its cell says none of. */
const kept = (quest: string) =>
	quest === OWNS ? mission({ standing: "owner" }) : undefined;

describe("hyphaeStanding", () => {
	it("counts each hypha a cell is on once, by what ends it", () => {
		const counted = hyphaeStanding(cells(), new Set(), kept, NOW);

		expect(counted).toEqual({
			at: "2026-12-17T11:10:00.000Z",
			hyphae: 4,
			ends: 1,
			unstated: 1,
			onNone: 1,
			standing: [
				{ hypha: "KESTRL", as: "keeper", cells: 2, parked: 1 },
				{ hypha: "OSPREY", as: "owner", cells: 1, parked: 0 },
			],
		});
	});

	it("leaves out a session that ended or is gone, and reads a session's newest presence", () => {
		const gone = presence({
			quest: OWNS,
			mission: mission({ standing: "lead" }),
		});
		const moved = presence({
			quest: ENDS,
			at: "2026-12-16T01:00:00.000Z",
			mission: mission({ when: "The cache holds." }),
		});
		const counted = hyphaeStanding(
			[
				presence({
					quest: KEEPS,
					ended: "2026-12-16T02:00:00.000Z",
					mission: mission({ standing: "keeper" }),
				}),
				gone,
				moved,
				{
					...moved,
					at: "2026-12-16T03:00:00.000Z",
					mission: mission({ standing: "lead" }),
				},
			],
			new Set([String(gone.session)]),
			() => undefined,
			NOW,
		);

		expect([counted.hyphae, counted.standing]).toEqual([
			1,
			[{ hypha: "SKIFF1", as: "lead", cells: 1, parked: 0 }],
		]);
	});

	it("lists keepers, then owners, then leads, each by its hypha's address", () => {
		const one = (quest: string, standing: "keeper" | "owner" | "lead") =>
			presence({ quest, mission: mission({ standing }) });
		const counted = hyphaeStanding(
			[
				one(SILENT, "lead"),
				one(OWNS, "owner"),
				one(ENDS, "keeper"),
				one(KEEPS, "keeper"),
			],
			new Set(),
			() => undefined,
			NOW,
		);

		expect(counted.standing.map((row) => `${row.as} ${row.hypha}`)).toEqual([
			"keeper KESTRL",
			"keeper SKIFF1",
			"owner OSPREY",
			"lead TERN00",
		]);
	});
});

describe("formatStanding", () => {
	it("is a section that names hyphae and counts, and no purpose's words", () => {
		const section = formatStanding(
			hyphaeStanding(cells(), new Set(), kept, NOW),
		);

		expect(section).toContain("## Hyphae That Stand With No End");
		expect(section).toContain(
			"Of 4 hyphae with a cell on this machine's mesh, 1 states what ends it, 2 stand with no end by design (1 keeper, 1 owner, 0 leads) and 1 states no mission this machine can read.",
		);
		expect(section).toContain("1 more cell is on no hypha");
		expect(section).toContain("\n| KESTRL | keeper | 2 | 1 |\n");
		expect(section).toContain("\n| OSPREY | owner | 1 | 0 |\n");
		expect(section).not.toContain("cache");
	});

	it("says so where the mesh holds no cell on a hypha", () => {
		expect(formatStanding(hyphaeStanding([], new Set(), kept, NOW))).toContain(
			"This machine's mesh holds no cell on a hypha.",
		);
	});
});

describe("standingCounted", () => {
	const counted = () => hyphaeStanding(cells(), new Set(), kept, NOW);

	it("offers rows the folder of counts holds", () => {
		const offered = standingCounted(DAY, counted(), () => "work");

		expect(offered).toEqual({
			name: STANDING_COUNT,
			day: DAY,
			rows: [
				{
					kind: "day",
					day: DAY,
					hyphae: 4,
					ends: 1,
					standing: 2,
					unstated: 1,
					"on-none": 1,
					keeper: 1,
					owner: 1,
					lead: 0,
				},
				{ kind: "hypha", hypha: "KESTRL", as: "keeper", cells: 2, parked: 1 },
				{ kind: "hypha", hypha: "OSPREY", as: "owner", cells: 1, parked: 0 },
			],
		});
		expect(
			"rows" in offered
				? notHeld(offered.rows, wordsOf(STANDING_COUNT) ?? [], undefined)
				: "no rows",
			"the folder's own check takes every row",
		).toBeUndefined();
	});

	it("offers none where the mesh read is not the work realm's", () => {
		expect(standingCounted(DAY, counted(), () => undefined)).toEqual({
			name: STANDING_COUNT,
			leftOut: "this machine's mesh is not the work realm's",
		});
	});
});

describe("standingOfDay", () => {
	const made: string[] = [];
	afterEach(() => {
		for (const one of made.splice(0)) {
			rmSync(one, { recursive: true, force: true });
		}
	});

	const readme = (id: string, extra: string) =>
		`---\nid: ${id}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-12-12\nupdated: 2026-12-12\n${extra}---\n# ${id}\n`;

	it("reads the cells from the mesh's folder and a silent cell's mission from its README", async () => {
		const root = mkdtempSync(join(tmpdir(), "hyphae-standing-"));
		made.push(root);
		mkdirSync(join(root, "mesh", "presence"), { recursive: true });
		mkdirSync(join(root, "quests", OWNS), { recursive: true });
		for (const [at, one] of cells().entries()) {
			writeFileSync(
				join(root, "mesh", "presence", `${at}.json`),
				JSON.stringify(one),
			);
		}
		writeFileSync(join(root, "mesh", "presence", "torn.json"), "{");
		writeFileSync(
			join(root, "quests", OWNS, "README.md"),
			readme(
				OWNS,
				`purpose: Own the osprey's nest.\nstanding: owner\nmission-by: cell\nmission-at: ${AT}\nmission-changes: 0\n`,
			),
		);

		const day = await standingOfDay(DAY, {
			now: NOW,
			mesh: join(root, "mesh"),
			quests: join(root, "quests"),
			realm: () => "work",
			gone: async () => new Set(),
		});

		expect(day.section).toContain("\n| OSPREY | owner | 1 | 0 |\n");
		expect(day.counted).toMatchObject({ name: STANDING_COUNT, day: DAY });
	});

	it("says a failure in the section's place and leaves its rows out in fixed words", async () => {
		const day = await standingOfDay(DAY, {
			now: NOW,
			mesh: join(tmpdir(), "no-such-mesh"),
			quests: join(tmpdir(), "no-such-quests"),
			realm: () => "work",
			gone: async () => {
				throw new Error("the node at /run/secret did not answer");
			},
		});

		expect(day.section).toContain("Not counted this time:");
		expect(day.counted).toEqual({
			name: STANDING_COUNT,
			leftOut: "it wasn't counted this time",
		});
	});
});
