/**
 * What the list of open quests says of each beyond what the desktop
 * shows: what its cell is for and what ends it, and who asked for it,
 * so a reader of the list can say them where no session holds it.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { questsIn } from "../../../../extensions/quest-workflow/quest-index.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { LivenessSnapshot } from "../../../../lib/internal/quest/sessions/session-liveness.ts";

const MISSION = "QEST-20260101-MISSON";
const CHILD = "QEST-20260101-CHILDQ";
const OLD = "QEST-20260101-OLDONE";
const MIDDLE = "QEST-20260101-MIDDLE";

let root: string;

const nothingKnown: LivenessSnapshot = {
	now: new Date("2026-01-02T00:00:00Z"),
	activity: new Map(),
	observations: new Map(),
	conflicted: new Set(),
};

/** A quest's README; a quest unless its head says another kind. */
function quest(id: string, head: string, body: string): void {
	mkdirSync(join(root, id), { recursive: true });
	const kind = /^kind: /m.test(head) ? "" : "kind: quest\n";
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\n${kind}priority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01T03:00:00Z\n${head}\n---\n\n${body}\n`,
	);
}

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

		const listed = questsIn(discoverQuests(root).index, nothingKnown, root);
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

	it("say who asked for a quest: its own record, the cell it split from, or the quest above it", () => {
		quest(MISSION, "status: active\nasker: person", "# Bootstrap osprey");
		quest(
			CHILD,
			`kind: subquest\nstatus: active\nparent: ${MISSION}`,
			"# A child",
		);
		quest(MIDDLE, "status: active\nsplit-from: misson", "# Split off");
		quest(OLD, "status: active", "# Asked by nobody it names");

		const listed = questsIn(discoverQuests(root).index, nothingKnown, root);
		const asker = (id: string) =>
			listed.find((entry) => entry.id === id)?.asker;

		expect(asker(MISSION)).toBe("person");
		expect(asker(CHILD)).toBe("person");
		expect(asker(MIDDLE)).toBe("MISSON");
		expect(listed.find((entry) => entry.id === OLD)).not.toHaveProperty(
			"asker",
		);
	});
});
