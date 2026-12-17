/**
 * A session with a quest loaded and a to-do of its own: what the cases
 * of the to-dos a presence says, and of those it says it still holds,
 * both start from.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { WaitingItem } from "../../../../../lib/mesh/waiting.ts";
import { session } from "./presences.ts";

/** The quest this session has loaded. */
export const QUEST = "QEST-20261025-QCXZEB";

/** Lay under `root` this session's record, which says it has the quest loaded, and the quest's own. */
export function loadQuest(root: string): void {
	mkdirSync(join(root, "sessions"), { recursive: true });
	writeFileSync(
		join(root, "sessions", `${session}.json`),
		JSON.stringify({ quest: QUEST }),
	);
	mkdirSync(join(root, "quests", QUEST), { recursive: true });
	writeFileSync(
		join(root, "quests", QUEST, "README.md"),
		`---\nid: ${QUEST}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-25\nupdated: 2026-10-25\n---\n# ${QUEST}\n`,
	);
}

/** An item this session raised, as its quest's file keeps it. */
export function item(over: Partial<WaitingItem> = {}): WaitingItem {
	return {
		id: "eero-login",
		title: "Log in to eero",
		why: "Only he has the account",
		minutes: 2,
		window: null,
		quest: QUEST,
		ready: true,
		doneWhen: { by: "person" },
		owner: { session, address: "QCXZEB" },
		said: 1,
		...over,
	};
}
