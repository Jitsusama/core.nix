/**
 * Whether the person wrote in a session on a hypha, as it closes.
 *
 * A hypha a cell asked for is held as the person's where a line of
 * their own stands in a log of its sessions, and one whose record
 * names nobody is held only by such a line (../verbs/seal-asked.ts).
 * This is that reading, for the session that closes the hypha: its
 * own log first, which pi holds, and then the logs of the sessions
 * the hypha's record lists
 * (lib/internal/quest/sessions/wrote-in-another.ts). A line that
 * only answered what its session asked them is no such line
 * (lib/internal/quest/sessions/only-answered.ts).
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { withoutAnswers } from "../../../lib/internal/quest/sessions/only-answered.ts";
import { wroteInAnother } from "../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId } from "../verbs/shared.ts";

/**
 * How the hypha `quest` is the person's by what they wrote, as
 * `session` closes it: `wrote`, where a line of their own stands in
 * its log, or in the log of another session on the hypha; `unread`,
 * where one of those sessions has no log this machine can read, which
 * may hold one. Nothing where every session on it can be read and
 * none holds a line of theirs. The other sessions' logs are read
 * only where its own holds none. Where `onIt` is false the session
 * is none of the hypha's own, as one that closes it by id is
 * (./held-by-id.ts): its log is then no log of the hypha's
 * and is read only where the hypha's record lists it, with the rest.
 */
export function wroteOnHypha(
	state: QuestState,
	quest: string,
	session: ExtensionContext,
	onIt: boolean,
): "wrote" | "unread" | undefined {
	if (onIt && personWroteIn(withoutAnswers(logOf(session)))) return "wrote";
	if (!state.questDir) return undefined;
	const listed =
		discoverQuests(state.questsRoot).index.quests.get(quest)?.doc.frontMatter
			.sessions ?? [];
	return wroteInAnother(
		state.questDir,
		listed,
		onIt ? currentSessionId(session, undefined) : undefined,
	);
}
