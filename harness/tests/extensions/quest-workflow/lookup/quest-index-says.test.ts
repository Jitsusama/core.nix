/**
 * What the list of open quests says of each beyond what the desktop
 * shows: what its cell is for and what ends it, and who asked for it,
 * so a reader of the list can say them where no session holds it.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { endedQuestsIn } from "../../../../extensions/quest-workflow/quest-index.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	CHILD,
	listedIn,
	MIDDLE,
	MISSION,
	OLD,
	questAt,
} from "./listed-quests.ts";

let root: string;

/** A quest's README in this case's folder. */
const quest = (id: string, head: string, body: string): void =>
	questAt(root, id, head, body);

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-index-says-"));
	clearDiscoveryCache();
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearDiscoveryCache();
});

describe("the quests the desktop lists", () => {
	it("say what a quest's cell is for and what ends it, where its README states both", () => {
		quest(
			MISSION,
			[
				"status: active",
				"purpose: Make osprey the machine he works at",
				"done-when: he works a day on it",
				"mission-by: cell",
				"mission-at: 2026-01-01T02:00:00Z",
				"mission-changes: 0",
			].join("\n"),
			"# Bootstrap osprey",
		);
		quest(
			CHILD,
			"status: active\npurpose: A purpose with no end stated",
			"# A child",
		);

		const listed = listedIn(root);
		const stated = listed.find((entry) => entry.id === MISSION);
		const unstated = listed.find((entry) => entry.id === CHILD);

		expect(stated?.mission).toEqual({
			purpose: "Make osprey the machine he works at",
			end: { when: "he works a day on it" },
			by: "cell",
			at: "2026-01-01T02:00:00.000Z",
			changes: 0,
		});
		expect(unstated).toBeDefined();
		expect(unstated).not.toHaveProperty("mission");
	});

	it("say who asked for a quest: its own record, the cell it split from, or the quest that leads it", () => {
		quest(MISSION, "status: active\nasker: person", "# Bootstrap osprey");
		quest(
			CHILD,
			`kind: subquest\nstatus: active\nparent: ${MISSION}`,
			"# A child",
		);
		quest(MIDDLE, "status: active\nsplit-from: misson", "# Split off");
		quest(OLD, "status: active", "# Asked by nobody it names");

		const listed = listedIn(root);
		const asker = (id: string) =>
			listed.find((entry) => entry.id === id)?.asker;

		expect(asker(MISSION)).toBe("person");
		expect(asker(CHILD)).toBe("MISSON");
		expect(asker(MIDDLE)).toBe("MISSON");
		expect(listed.find((entry) => entry.id === OLD)).not.toHaveProperty(
			"asker",
		);
	});

	it("say who asked for a quest that has ended too, so what it was a part of counts it", () => {
		quest(MISSION, "status: active\nasker: person", "# Bootstrap osprey");
		quest(MIDDLE, "status: concluded\nsplit-from: misson", "# Split off");
		quest(OLD, "status: retired", "# Asked by nobody it names");

		const ended = endedQuestsIn(discoverQuests(root).index, root);

		expect(ended.map((entry) => entry.id)).toEqual([MIDDLE, OLD]);
		expect(ended[0]?.asker).toBe("MISSON");
		expect(ended[1]).not.toHaveProperty("asker");
	});
});
