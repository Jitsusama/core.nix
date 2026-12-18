/**
 * A session that puts a quest down is recorded on none, and lowers the
 * row it raised for its close.
 *
 * Its record first: a retract clears what the session holds in memory,
 * and until 18 December 2026 nothing moved its record, which the mesh
 * reads its presence's quest from. A session that had retracted so
 * went on saying the hypha, and five starts of one hypha on another
 * machine were refused in a day for a session that had let it go
 * (`at-the-tip.ts`). So a verb that leaves the session on no quest,
 * and waiting to load none, moves its record off the one it had or
 * waited for, before the mesh is told and reads it again. One that
 * moves it onto another records it there itself, and a quest that is
 * sealed keeps its session's record, which what tells of its end
 * still reads.
 *
 * A close held for the person's word is held by its session
 * (../verbs/seal-asked.ts): their answer is told to that session, which
 * closes the quest by the same call. A session that put the quest
 * down holds nothing their answer would close, and on 16 December
 * such a row stood on in their launcher, to be answered into a
 * session that had moved on. So the row goes as the quest is put
 * down, by whichever verb leaves the session off it, and the session
 * is told so. A row they answered by keeping the quest open is their
 * answer, and stays.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import {
	dropWanted,
	heldOnRow,
	leftOnItsRow,
} from "../../../lib/guardian/wanted.ts";
import { sealActKey } from "../../../lib/mesh/looks/awaited.ts";
import { recordOffQuest } from "../session-registry.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId, type QuestResult } from "../verbs/shared.ts";
import { KEEP_IT_OPEN } from "./left-close.ts";

/**
 * Do `verb`, and where it leaves `session` off the quest `state` had
 * loaded or waited to load, record the session on none where it is
 * now on none, and let go what it held of a loaded quest's close for
 * the person's word: the answer says each row lowered, and each they
 * answered that stays. A verb that is refused, or that leaves the
 * quest loaded, lets nothing go.
 */
export async function lettingGo(
	state: QuestState,
	session: ExtensionContext,
	verb: () => QuestResult | Promise<QuestResult>,
): Promise<QuestResult> {
	const quest = state.questId;
	const had = quest ?? state.pendingQuest?.questId;
	const put = await verb();
	if (had && put.ok && !state.questId && !state.pendingQuest)
		recordOffQuest(currentSessionId(session, undefined));
	if (!quest || !put.ok || state.questId === quest) return put;
	const said = closesLetGo(session, quest);
	return said.length === 0
		? put
		: { ...put, message: `${put.message} ${said.join(" ")}` };
}

/**
 * Let go what `session` holds of a conclude and a retire of `quest`
 * for the person's word, and answer what it is told of each, a
 * sentence a row: nothing of an act held on no row, which only a yes
 * typed in its window would have taken.
 */
function closesLetGo(session: ExtensionContext, quest: string): string[] {
	const said: string[] = [];
	for (const action of ["conclude", "retire"] as const) {
		const key = sealActKey(action, quest);
		if (leftOnItsRow(session, key)) {
			said.push(
				`The person answered "${KEEP_IT_OPEN}" on the row for its ${action}: that stays their answer, and it stays open.`,
			);
			continue;
		}
		const row = heldOnRow(session, key);
		dropWanted(session, key);
		if (row) {
			said.push(
				`The row this session raised for the person's word on its ${action} is lowered, since a session that put it down holds nothing their answer would close. Nothing was closed; to ask again, extend it and ${action} it by the same call.`,
			);
		}
	}
	return said;
}
