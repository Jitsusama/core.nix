/**
 * Whether a quest is finished, asked of every realm's quests: what a
 * machine keeps for a quest, a scratch folder's clones or the tree a
 * parked session's folder lies in, it need keep no more once the quest
 * is concluded or retired.
 */

import { join } from "node:path";
import { everyRealmsDir } from "../../paths.ts";
import { isSealedStatus } from "../status.ts";
import { discoverQuests, type QuestIndex } from "./discovery.ts";

/**
 * Whether the quest with this id is concluded or retired, in the first
 * realm that knows it. A quest no realm knows is not: nothing says it
 * is finished, so what is kept for it stays.
 */
export function questSealed(id: string): boolean {
	return sealedReader()(id);
}

/**
 * {@link questSealed} for whoever asks of many quests in one piece of
 * work: each realm's quests are read once, at the first ask that
 * reaches the realm, and every answer is kept, so its asks cost a
 * reading a realm and not one a quest. In a process that is no host
 * each reading signs the realm's whole tree, a listing a folder and a
 * stat a file, about 40 ms over 800 quests. What it answers is the
 * quests as they stood at those readings: one concluded or opened
 * again since reads as it did, so a reader is kept no longer than the
 * work it was made for.
 */
export function sealedReader(
	read: (questsRoot: string) => QuestIndex = (root) =>
		discoverQuests(root).index,
): (id: string) => boolean {
	const realms = new Map<string, QuestIndex>();
	const known = new Map<string, boolean>();
	const sealed = (id: string): boolean => {
		// A quest's folders are the machine's, and it may be any realm's.
		for (const dir of everyRealmsDir("data", "quest-workflow")) {
			const root = join(dir, "quests");
			const index = realms.get(root) ?? read(root);
			realms.set(root, index);
			const status = index.quests.get(id)?.doc.frontMatter.status;
			if (status !== undefined) return isSealedStatus(status);
		}
		return false;
	};
	return (id) => {
		const answer = known.get(id) ?? sealed(id);
		known.set(id, answer);
		return answer;
	};
}
