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
 *
 * What is kept is the changes its record held at the refusal, and it
 * stands only while the record holds those and no others: a hypha
 * that proposed something since was not asked to conclude as it now
 * stands. Any later conclude or retire of it that is not so held
 * forgets it, so one concluded by its session and opened again is
 * not concluded on the older word.
 *
 * A conclude the person left undone on its row ("Keep It Open") is
 * kept too, as each conclude is asked: the seal asks anew once
 * their answer has waited half a day, and the row it then raises
 * says nothing of the answer before it. Kept beside the record, it
 * has delivery pass the hypha over whatever was asked since. A line
 * they typed lowered a row and forgot what it held, until one that
 * is no yes was kept as their answer (lib/guardian/wanted.ts), and
 * a row raised before that still goes so. So that a row stands is
 * kept as well, read from the sessions' kept rows once
 * the seal has answered and never from the call: one that stood
 * and stands no more as the next conclude is asked was answered,
 * and is kept as left. A row the seal itself lowers unanswered, as
 * it does where the merge alone is open, was not: that it stood is
 * forgotten. Both are forgotten once a conclude or a retire of the
 * hypha goes on.
 */

import { stateDir } from "../../internal/paths.ts";
import { openCount, openOnQuest, questsListed } from "../open-on-quest.ts";
import { waitingFolder } from "../waiting.ts";
import {
	askedOfThem,
	forgetAskedOfThem,
	forgetConcludeAwaits,
	forgetLeftOpen,
	keepAskedOfThem,
	keepConcludeAwaits,
	keepLeftOpen,
} from "./delivered.ts";
import { ownChangesBeside } from "./own-changes.ts";
import { ownChanges } from "./own-landed.ts";
import type { Undelivered } from "./undelivered.ts";

/** The hypha a session has loaded, as its session's state says it. */
interface Loaded {
	readonly questId?: string | null;
	readonly questDir?: string | null;
	readonly questsRoot: string;
}

/**
 * The act on `quest` that the seal holds for the person's word, as
 * it names one (extensions/quest-workflow/verbs/seal-asked.ts): what
 * the row of that act is kept under.
 */
export function sealActKey(
	action: "conclude" | "retire",
	quest: string,
): string {
	return `seal:${action}:${quest}`;
}

/**
 * Keep that the person left the conclude of the hypha `state` has
 * loaded undone, where the `row` of that conclude says so as this
 * conclude or retire is asked: it is `left`, or a row was raised
 * for it and none stands. Read before the seal is asked, which may
 * ask them anew and so forget it.
 */
export function keepLeftAtSeal(
	state: Loaded,
	row: "left" | "stands" | undefined,
): void {
	const quest = state.questId;
	if (!quest || row === "stands") return;
	const dir = ownChangesBeside(stateDir("looks"));
	if (row === "left" || askedOfThem(dir, quest)) keepLeftOpen(dir, quest);
}

/**
 * Keep whether a row stands for the conclude of the hypha `state`
 * has loaded, now that the seal has answered: `after` is how its
 * row is kept now, `before` how it was as the seal was asked. One
 * that stands is kept as asked of them; one that stood unanswered
 * and that the seal lowered is forgotten as asked.
 */
export function keepAskedAtSeal(
	state: Loaded,
	before: "left" | "stands" | undefined,
	after: "left" | "stands" | undefined,
): void {
	const quest = state.questId;
	if (!quest) return;
	const dir = ownChangesBeside(stateDir("looks"));
	try {
		if (after === "stands") keepAskedOfThem(dir, quest);
		else if (before === "stands" && after === undefined) {
			forgetAskedOfThem(dir, quest);
		}
	} catch {
		// Not to be kept now: read again as the next conclude is asked.
	}
}

/**
 * Forget what the person was asked and answered of the conclude of
 * the hypha `state` has loaded, where its conclude or retire went
 * on: `sealed` says it did.
 */
export function forgetLeftAtSeal(state: Loaded, sealed: boolean): void {
	if (!sealed || !state.questId) return;
	forgetLeftOpen(ownChangesBeside(stateDir("looks")), state.questId);
}

/** Whether nothing is open on the hypha `state` has loaded, as the seal counts. */
function nothingBeside(state: Loaded, quest: string, dir: string): boolean {
	const beside = openOnQuest(
		{
			questDir: state.questDir ?? undefined,
			index: questsListed(state.questsRoot),
			ownChanges: dir,
			waiting: waitingFolder(),
		},
		quest,
	);
	return openCount(beside) === 0;
}

/**
 * Keep that the conclude of the hypha `state` has loaded was `held`
 * with nothing open but what it merged that is `undelivered`, with
 * the changes its record holds now. A retire, a conclude that went
 * on, one held with anything else open and one with every merge
 * delivered keep nothing, and forget what an earlier refusal kept.
 */
export function keepAwaitedAtSeal(
	state: Loaded,
	action: "conclude" | "retire",
	held: { readonly ok: boolean } | undefined,
	undelivered: Undelivered | undefined,
): void {
	const quest = state.questId;
	if (!quest) return;
	const dir = ownChangesBeside(stateDir("looks"));
	const refused = action === "conclude" && held !== undefined && !held.ok;
	const merged = (undelivered?.notOn.length ?? 0) > 0;
	try {
		if (refused && merged && nothingBeside(state, quest, dir)) {
			const changes = ownChanges(dir, quest).map(({ url }) => url);
			keepConcludeAwaits(dir, quest, changes);
		} else {
			forgetConcludeAwaits(dir, quest);
		}
	} catch {
		// Not to be kept or read now: the hypha stays open until a session
		// concludes it, as it did before this was kept.
	}
}
