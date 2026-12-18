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

/**
 * Change the loaded quest's kind (quest, subquest or sidequest). A
 * call for a subquest that names a parent moves the quest under it
 * first, by the reparent verb's own plan and refusals, so a top-level
 * quest becomes a subquest in one call: on 18 December 2026 five
 * sprouted sessions on one machine named both, and each was refused
 * for having no parent. The move and the kind are journalled as one
 * operation, which undo takes back whole.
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
	const from = state.questKind;
	const parent = kind === "subquest" ? parentNamed(params.parent) : undefined;
	const move = parent ? movedUnder(state, id, parent) : { written: [] };
	if (move.refused !== undefined) {
		return refuse(
			`Nothing was changed: ${move.refused} Name as \`leading\` a hypha this machine holds that is neither ${tag} nor under it.`,
		);
	}
	const written: JournalChange[] = [...move.written];
	const set =
		move.failed === undefined
			? setLoadedKind(state, kind)
			: { ok: false as const, guidance: move.failed };
	const changed = set.ok && set.changed;
	if (changed) {
		state.questKind = kind;
		if (from) written.push({ id, field: "kind", old: from, new: kind });
	}
	// Journalled as one operation, so undo reverses a misclassification
	// and the move made for it together, the same way it reverses a
	// status or priority change.
	if (written.length > 0) {
		recordStructuralOp(state.questsRoot, "reclassify", written);
	}
	if (!set.ok) {
		return refuse(
			written.length > 0
				? `${set.guidance} Applied ${count(written.length, "change")} before the failure; recorded for undo.`
				: set.guidance,
		);
	}
	const under = move.written.length > 0 && parent ? saidId(parent) : undefined;
	const details = { from, to: kind, ...(under ? { leading: parent } : {}) };
	if (!changed) {
		return ok(
			under
				? `${tag} is already ${aKind(kind)}, and now branches from ${under}.`
				: `${tag} is already ${aKind(kind)}.`,
			details,
		);
	}
	const was = from ? saidKind(from) : "?";
	appendJourneyEntry(state, `Reclassified from ${was} to ${saidKind(kind)}.`);
	return ok(
		`${tag} is now ${aKind(kind)} (was ${was})${under ? `, branching from ${under}` : ""}.`,
		details,
	);
}
