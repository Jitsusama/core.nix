/**
 * What a hypha's record says of whose it is as it closes, a record
 * that names the person read again by its maker's log.
 *
 * A record made before 18 December 2026 names the person wherever
 * they had ever typed to the session that made it, and no session
 * can correct one (lib/internal/quest/sessions/made-aside.ts). So
 * the close of such a hypha (../verbs/seal-asked.ts) reads its
 * making: where the log of the session that made it is on this
 * machine and shows a session on a hypha made it in a run no line of
 * theirs began or came into, it is read as that hypha's work, a
 * cell's, and closes as any cell's does, held only by what holds
 * those. Its Journey then says it was read so, and from whose log.
 *
 * The logs read are the closing session's own and those of the
 * sessions listed on the hypha and on the one that leads it. The
 * record is left as it stands: only its close reads it so, and a
 * session's own end over the mesh reads the record alone.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { journeyLinesHolding } from "../../../lib/internal/quest/documents/journey.ts";
import {
	type MadeAside,
	madeAside,
} from "../../../lib/internal/quest/sessions/made-aside.ts";
import { sessionsOn } from "../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { questAddress } from "../../../lib/mesh/address.ts";
import { type RecordSays, recordSays } from "../../../lib/mesh/whose-work.ts";
import { appendJourneyEntry, logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId } from "../verbs/shared.ts";

/** What a record says as its hypha closes, and the making it was read by. */
export type SaysAtClose = RecordSays & { readonly made?: MadeAside };

/**
 * What the record of the hypha `quest` says of whose it is as
 * `session` closes it: as the record alone says, but for one that
 * names the person and was made aside, which is read as a cell's
 * with the making that says so.
 */
export function saysAtClose(
	state: QuestState,
	quest: string,
	session: ExtensionContext,
): SaysAtClose {
	const { index } = discoverQuests(state.questsRoot);
	const says = recordSays(index, quest);
	const entry = index.quests.get(quest);
	if (says.named !== "person" || entry === undefined) return says;
	const leads = entry.doc.frontMatter.parent;
	const above = leads ? index.quests.get(leads) : undefined;
	const made = madeAside(
		quest,
		{ session: currentSessionId(session, undefined), log: logOf(session) },
		[
			...(above ? sessionsOn(above.dir, above.doc.frontMatter.sessions) : []),
			...sessionsOn(entry.dir, entry.doc.frontMatter.sessions),
		],
	);
	return made === undefined ? says : { ...says, named: "cell", made };
}

/**
 * Write in the Journey of the hypha `state` has loaded, which closes
 * on its session's word, that its record was read by its making and
 * from whose log, where `says` holds one. Once: nothing where its
 * Journey says so already, as from a close that was then refused.
 */
export function journalMadeAside(state: QuestState, says: SaysAtClose): void {
	if (says.made === undefined || !state.questDir) return;
	const line = `Closed on its session's word as work of the hypha ${questAddress(says.made.on)}: its record names the person, and the log of the session that made it, ${says.made.session}, shows it was made in a run no line of theirs began.`;
	const holds = (kept: string) => kept.includes(line);
	if (journeyLinesHolding(state.questDir, holds).length > 0) return;
	appendJourneyEntry(state, line);
}
