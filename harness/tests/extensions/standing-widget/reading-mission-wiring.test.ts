/**
 * A session's own reading, of a hypha that states a mission: the line
 * the record keeps says when that mission was stated, as the hypha's
 * record holds the time, so a day's measure can tell landings counted
 * anew under a mission stated anew from landings gone missing. It is
 * read here from a README on disk through the reading's own road, not
 * from a reading made by hand.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type LandingPlaces,
	readingAtLanding,
} from "../../../extensions/standing-widget/reading.ts";
import { withMission } from "../../../lib/internal/quest/fields/mission.ts";
import {
	isOwnOnMeshAsk,
	OWN_ON_MESH_ASK,
} from "../../../lib/internal/session/own-on-mesh.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";

const SESSION = "the-session";
const HYPHA = "QEST-20261215-ABC123";
const NOON = Date.parse("2026-12-15T12:00:00Z");
const STATED = "2026-12-15T09:39:29.371Z";

const questState = useQuestsRoot();
let base: string;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "reading-mission-"));
});
afterEach(() => rmSync(base, { recursive: true, force: true }));

/** Where a reading is counted from, with no node and no host to ask. */
const places = (): LandingPlaces => ({
	readings: join(base, "readings"),
	ownChanges: join(base, "own-changes"),
	waiting: join(base, "waiting"),
	trunkHeld: join(base, "trunk-held"),
	built: async () => undefined,
	gh: async () => undefined,
	questOf: async () => HYPHA,
	questsOf: async () => questState().questsRoot,
});

/** A bus on which the mesh names the session's address and nothing put to it. */
const bus = {
	emit(channel: string, data: unknown): void {
		if (channel !== OWN_ON_MESH_ASK || !isOwnOnMeshAsk(data)) return;
		data.cell = "HRDLLP";
		data.unanswered = [];
		data.waits = 0;
	},
};

/** The reading said at noon to the session on the hypha, and its line. */
const read = () =>
	readingAtLanding(places(), bus, SESSION, undefined, NOON, 2000);

describe("the time a mission was stated, in a session's own reading", () => {
	it("is kept in the reading's line as the hypha's record holds it", async () => {
		const stated = {
			purpose: "Keep the osprey's ledger within a day",
			end: { when: "the ledger closes daily for a week" },
		};
		seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: withMission({ asker: "person" }, stated, "cell", STATED),
		});

		const said = await read();

		expect(said?.said.split("\n")[3]).toBe(
			"Mission: stated 15 Dec by its cell; what ends it is a condition.",
		);
		expect([said?.line.mission, said?.line.mission_at]).toEqual([
			"stated",
			STATED,
		]);
	});

	it("is kept as none where the hypha states no mission", async () => {
		seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: { asker: "person" },
		});

		const said = await read();

		expect([said?.line.mission, said?.line.mission_at]).toEqual([
			"unstated",
			null,
		]);
	});
});
