/**
 * What the list of open quests says of the changes each proposed: how
 * many, how many are on trunk, and how far those came against the
 * builds the person's machines run, each said only where it is known.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { changesListed } from "../../../../extensions/quest-workflow/desktop/changes.ts";
import {
	keepDesktopListsCurrent,
	questIndexPath,
	questsIn,
} from "../../../../extensions/quest-workflow/quest-index.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../../lib/mesh/looks/trunk-held.ts";
import type { ReachKept } from "../../../../lib/mesh/own-record.ts";
import { MISSION, nothingKnown, OLD, questAt } from "./listed-quests.ts";

const NOON = Date.parse("2026-12-18T12:00:00Z");
const HOUR = 60 * 60_000;
const SKIFF = "5".repeat(40);

let root: string;
/** The folder of what each quest proposed. */
let looks: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-index-changes-"));
	looks = join(root, "looks");
	clearDiscoveryCache();
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearDiscoveryCache();
});

/** `quest` proposed two changes: one on trunk an hour before noon, one open. */
function oneLandedOneOpen(quest: string, dir = looks): void {
	const page = (number: number) =>
		`https://github.com/acme/widgets/pull/${number}`;
	keepProposed(dir, quest, [page(11), page(12)]);
	const [first, second] = ownChanges(dir, quest);
	if (!first || !second) throw new Error("the changes were not kept");
	const mergedAt = NOON - HOUR;
	keepStands(first, { state: "merged", onTrunk: true, mergedAt, readAt: NOON });
	keepStands(second, { state: "open", readAt: NOON });
}

/** Skiff's build, which holds the trunk as it was `ago` before noon. */
function skiffBuilt(ago: number): ReachKept {
	const trunkHeld = join(root, "trunk-held");
	keepOfCommit(trunkHeld, SKIFF, "github.com/acme/widgets", NOON - ago, NOON);
	return {
		trunkHeld,
		built: [{ machine: "skiff", commit: SKIFF, since: NOON }],
	};
}

describe("what the list says of a quest's changes", () => {
	it("says nothing of a quest that proposed none", () => {
		expect(changesListed(looks, undefined)(MISSION)).toBe(undefined);
	});

	it("says how many it proposed and how many are on trunk where no build is known", () => {
		oneLandedOneOpen(MISSION);

		expect(changesListed(looks, undefined)(MISSION)).toEqual({
			proposed: 2,
			onMain: 1,
		});
		const none = { trunkHeld: join(root, "trunk-held"), built: [] };
		expect(changesListed(looks, none)(MISSION)).toEqual({
			proposed: 2,
			onMain: 1,
		});
	});

	it("says a landing is not reached while the build is older than its merge, then reached", () => {
		oneLandedOneOpen(MISSION);

		expect(changesListed(looks, skiffBuilt(2 * HOUR))(MISSION)).toEqual({
			proposed: 2,
			onMain: 1,
			reached: 0,
			notReached: 1,
			notKnown: 0,
		});
		expect(changesListed(looks, skiffBuilt(HOUR / 2))(MISSION)).toMatchObject({
			reached: 1,
			notReached: 0,
			notKnown: 0,
		});
	});

	it("says a landing is not known where the build holds no point of its trunk", () => {
		oneLandedOneOpen(MISSION);
		const reach = {
			trunkHeld: join(root, "trunk-held"),
			built: [{ machine: "skiff", commit: SKIFF, since: NOON }],
		};

		expect(changesListed(looks, reach)(MISSION)).toMatchObject({
			reached: 0,
			notReached: 0,
			notKnown: 1,
		});
	});
});

describe("the list of open quests, of their changes", () => {
	it("carries them on the quest that proposed some, and no key on one that did not", () => {
		questAt(root, MISSION, "status: active", "# Proposed two");
		questAt(root, OLD, "status: active", "# Proposed none");
		oneLandedOneOpen(MISSION);
		const of = changesListed(looks, skiffBuilt(2 * HOUR));
		const { index } = discoverQuests(root);
		// Its home, its sessions' last quests and presences, and what the
		// node took up or the list held: none is known here.
		const no = undefined;

		const listed = questsIn(index, nothingKnown, root, no, no, no, no, no, of);

		const said = (id: string) => listed.find((entry) => entry.id === id);
		expect(said(MISSION)?.changes).toMatchObject({ onMain: 1, notReached: 1 });
		expect(said(OLD)).not.toHaveProperty("changes");
	});

	it("is written with how far they came, as the pass was told of the builds", async () => {
		questAt(root, MISSION, "status: active", "# Proposed two");
		oneLandedOneOpen(MISSION, ownChangesBeside(stateDir("looks")));
		const reach = skiffBuilt(HOUR / 2);

		await keepDesktopListsCurrent(
			root,
			async () => undefined,
			async () => reach,
		);

		const written = JSON.parse(readFileSync(questIndexPath(), "utf8"));
		expect(written.quests[0].changes).toEqual({
			proposed: 2,
			onMain: 1,
			reached: 1,
			notReached: 0,
			notKnown: 0,
		});
	});
});
