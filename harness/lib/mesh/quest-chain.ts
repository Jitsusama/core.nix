/**
 * A cell's quest chain: the quests above its own and its own, as the
 * quest group its work puts it in spells them. A fact of where its
 * work sits, read for who is kin to a session (own-flow.ts); it names
 * nobody a cell answers to.
 */

import { questAddress } from "./address.ts";
import type { Presence } from "./presence.ts";

/** The group prefix every quest chain is said under (see scope.ts). */
const QUEST_GROUP = "#quest/";

/**
 * A cell's quest chain, root first, as the quest group its work puts it
 * in spells it. Where it says its quest, the chain is the group ending
 * in it, the one it works in over one it joined, since a group joined
 * before the quest was loaded stays joined, as may one joined before a
 * move, and one joined only to hear ends in another's quest.
 * Where it doesn't, it is its one quest group not joined to hear. An
 * older presence that lists no joined groups had joined every group it
 * is in, as the peer reads it (peer.ts), so it then has no chain.
 */
export function questChainOf(
	one: Pick<Presence, "groups" | "joined" | "quest">,
): string[] {
	const chainOf = (group: string) =>
		group.slice(QUEST_GROUP.length).split("/").filter(Boolean);
	if (one.joined === undefined) return [];
	const quests = one.groups.filter((group) => group.startsWith(QUEST_GROUP));
	const joined = new Set(one.joined);
	if (one.quest) {
		const own = questAddress(one.quest).toLowerCase();
		const ending = quests.filter((group) => chainOf(group).at(-1) === own);
		const chosen = ending.find((group) => !joined.has(group)) ?? ending[0];
		return chosen === undefined ? [] : chainOf(chosen);
	}
	const worked = quests.filter((group) => !joined.has(group));
	return worked.length === 1 ? chainOf(worked[0] ?? "") : [];
}
