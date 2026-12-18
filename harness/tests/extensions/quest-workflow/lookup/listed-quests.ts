/**
 * Quests written to a folder as the harness keeps them, for the tests
 * of what the list the desktop reads says of each.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
	type QuestIndexEntry,
	questsIn,
} from "../../../../extensions/quest-workflow/quest-index.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { LivenessSnapshot } from "../../../../lib/internal/quest/sessions/session-liveness.ts";

/** A quest that leads, one under it, and two that stand alone. */
export const MISSION = "QEST-20260101-MISSON";
export const CHILD = "QEST-20260101-CHILDQ";
export const OLD = "QEST-20260101-OLDONE";
export const MIDDLE = "QEST-20260101-MIDDLE";

/** What is known of the sessions where none was ever seen. */
export const nothingKnown: LivenessSnapshot = {
	now: new Date("2026-01-02T00:00:00Z"),
	activity: new Map(),
	observations: new Map(),
	conflicted: new Set(),
};

/** What the list says of the quests under `root`, with no session known. */
export function listedIn(root: string): QuestIndexEntry[] {
	return questsIn(discoverQuests(root).index, nothingKnown, root);
}

/** Writes a quest's README under `root`; a quest unless its head says another kind. */
export function questAt(
	root: string,
	id: string,
	head: string,
	body: string,
): void {
	mkdirSync(join(root, id), { recursive: true });
	const kind = /^kind: /m.test(head) ? "" : "kind: quest\n";
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\n${kind}priority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01T03:00:00Z\n${head}\n---\n\n${body}\n`,
	);
}
