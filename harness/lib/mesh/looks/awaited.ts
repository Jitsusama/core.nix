/**
 * Keeping that a conclude was held by an undelivered merge alone, so
 * delivery may give the conclude its session asked for.
 *
 * A hypha the person asked for does not conclude while what it
 * merged is on no machine of theirs (undelivered.ts), and no word of
 * theirs or the session's delivers it. A session so refused had only
 * to wait, idle, for an update it could not see. So the refusal is
 * kept beside the hypha's record of what it proposed, and the
 * machine's turn at hyphae nobody is on concludes it once the merge
 * is on their machines and its session has gone
 * (extensions/mesh-workflow/peer/delivery-closes.ts).
 *
 * It is kept only where nothing else is open, read by the function
 * the seal counts with (../open-on-quest.ts): a session that
 * was refused with an item of its plan unchecked asked for something
 * delivery can't complete. A cell's hypha needs no such mark, since
 * its conclude is its cell's to give, and a cell that ends without
 * one leaves it to delivery.
 */

import { stateDir } from "../../internal/paths.ts";
import { openCount, openOnQuest, questsListed } from "../open-on-quest.ts";
import { waitingFolder } from "../waiting.ts";
import { keepConcludeAwaits } from "./delivered.ts";
import { ownChangesBeside } from "./own-changes.ts";
import type { Undelivered } from "./undelivered.ts";

/** The hypha a session has loaded, as its session's state says it. */
interface Loaded {
	readonly questId?: string | null;
	readonly questDir?: string | null;
	readonly questsRoot: string;
}

/**
 * Keep that the conclude of the hypha `state` has loaded was `held`
 * with nothing open but what it merged that is `undelivered`. Nothing
 * is kept for a retire, a conclude that went on, one held with
 * anything else open, or one with every merge delivered.
 */
export function keepAwaitedAtSeal(
	state: Loaded,
	action: "conclude" | "retire",
	held: { readonly ok: boolean } | undefined,
	undelivered: Undelivered | undefined,
): void {
	const quest = state.questId;
	if (action !== "conclude" || !quest || held === undefined || held.ok) return;
	if ((undelivered?.notOn.length ?? 0) === 0) return;
	const ownChanges = ownChangesBeside(stateDir("looks"));
	const beside = openOnQuest(
		{
			questDir: state.questDir ?? undefined,
			index: questsListed(state.questsRoot),
			ownChanges,
			waiting: waitingFolder(),
		},
		quest,
	);
	if (openCount(beside) > 0) return;
	try {
		keepConcludeAwaits(ownChanges, quest, Date.now());
	} catch {
		// Unwritable now: the hypha stays open until a session concludes
		// it, as it did before this was kept.
	}
}
