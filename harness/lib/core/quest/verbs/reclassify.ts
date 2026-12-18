/**
 * The reclassify verb: change the loaded quest's kind in place, so a
 * kind chosen wrongly at create time is mended without making the
 * quest again. A subquest ranks within a parent, so a call for one may
 * name the parent it takes in the same act.
 */

import {
	type JournalChange,
	recordStructuralOp,
} from "../../../internal/quest/fields/structural-journal.ts";
import type { QuestKind } from "../../../quest/index.ts";
import { count } from "../../../ui/count.ts";
import { appendJourneyEntry, setLoadedKind } from "../lifecycle.ts";
import { aKind, KIND_WORDS, saidId, saidKind } from "../said.ts";
import type { QuestState } from "../state.ts";
import {
	ok,
	QUEST_KINDS_SET,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";
import { movedUnder } from "./structural.ts";

/** The parent a call names, or nothing where it names none. */
function parentNamed(said: string | undefined): string | undefined {
	const named = said?.trim();
	return named && named !== "null" ? named : undefined;
}

/** What an answer adds where a call named a parent its kind doesn't take. */
const PARENT_UNREAD =
	" Its `leading` was not read: only a ramus takes one in this call, and `hypha rebranch` moves a hypha of any kind.";

/**
 * Set the loaded quest's kind once its move is made, and journal the
 * two as one operation, answering what the kind's write came to. The
 * kind goes first in the journal: undo walks an operation's changes in
 * order, and a subquest put back to its old kind before its parent
 * goes is never left a subquest with none. What was written is
 * journalled even where the kind's write throws, so a move already on
 * disk is never one undo can't reach.
 */
function kindSetAfter(
	state: QuestState,
	id: string,
	kind: QuestKind,
	move: ReturnType<typeof movedUnder>,
): { set: ReturnType<typeof setLoadedKind>; written: JournalChange[] } {
	const written: JournalChange[] = [...move.written];
	try {
		const set =
			move.failed === undefined
				? setLoadedKind(state, kind)
				: { ok: false as const, guidance: move.failed };
		if (set.ok && set.changed) {
			state.questKind = kind;
			written.unshift({ id, field: "kind", old: set.from, new: kind });
		}
		return { set, written };
	} finally {
		if (written.length > 0) {
			recordStructuralOp(state.questsRoot, "reclassify", written);
		}
	}
}

/**
 * Change the loaded quest's kind (quest, subquest or sidequest). A
 * call for a subquest that names a parent moves the quest under it
 * first, by the reparent verb's own plan and refusals, so a top-level
 * quest becomes a subquest in one call: on 18 December 2026 five
 * sprouted sessions on one machine named both, and each was refused
 * for having no parent. The move and the kind are journalled as one
 * operation, which undo takes back whole. A parent named for another
 * kind is not read, and the answer says so.
 */
export function reclassify(
	state: QuestState,
	params: QuestToolParams,
): QuestResult {
	if (!state.questId) return refuse("Extend a hypha first.");
	const kind = params.kind as QuestKind | undefined;
	if (!kind || !QUEST_KINDS_SET.has(kind)) {
		return refuse(
			`Pass the new kind: ${KIND_WORDS} (got "${params.kind ?? ""}").`,
		);
	}
	const id = state.questId;
	const tag = saidId(id);
	const named = parentNamed(params.parent);
	const parent = kind === "subquest" ? named : undefined;
	const unread = named && !parent ? PARENT_UNREAD : "";
	const move = parent ? movedUnder(state, id, parent) : { written: [] };
	if (move.refused !== undefined) {
		return refuse(
			`Nothing was changed: ${move.refused} Name as \`leading\` a hypha this machine holds that is neither ${tag} nor under it.`,
		);
	}
	const { set, written } = kindSetAfter(state, id, kind, move);
	if (!set.ok) {
		return refuse(
			written.length > 0
				? `${set.guidance} Applied ${count(written.length, "change")} before the failure; recorded for undo.`
				: set.guidance,
		);
	}
	const under = move.written.length > 0 && parent ? saidId(parent) : undefined;
	const details = {
		from: set.from,
		to: kind,
		...(under ? { leading: parent } : {}),
	};
	if (!set.changed) {
		return ok(
			under
				? `${tag} is already ${aKind(kind)}, and now branches from ${under}.`
				: `${tag} is already ${aKind(kind)}.${unread}`,
			details,
		);
	}
	const was = saidKind(set.from);
	appendJourneyEntry(state, `Reclassified from ${was} to ${saidKind(kind)}.`);
	return ok(
		`${tag} is now ${aKind(kind)} (was ${was})${under ? `, branching from ${under}` : ""}.${unread}`,
		details,
	);
}
