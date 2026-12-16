/**
 * Whether a quest is finished, asked of every realm's quests: what a
 * machine keeps for a quest, a scratch folder's clones or the tree a
 * parked session's folder lies in, it need keep no more once the quest
 * is concluded or retired.
 */

import { join } from "node:path";
import { everyRealmsDir } from "../../paths.ts";
import { isSealedStatus } from "../status.ts";
import { discoverQuests } from "./discovery.ts";

/**
 * Whether the quest with this id is concluded or retired, in the first
 * realm that knows it. A quest no realm knows is not: nothing says it
 * is finished, so what is kept for it stays.
 */
export function questSealed(id: string): boolean {
	// A quest's folders are the machine's, and it may be any realm's.
	for (const dir of everyRealmsDir("data", "quest-workflow")) {
		const { index } = discoverQuests(join(dir, "quests"));
		const status = index.quests.get(id)?.doc.frontMatter.status;
		if (status !== undefined) return isSealedStatus(status);
	}
	return false;
}
