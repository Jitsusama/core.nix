/**
 * Who asked for a hypha, as it is made: what its record says of it
 * from then on (lib/internal/quest/fields/asker.ts), and what its
 * close is held or let go by (../verbs/seal-asked.ts).
 *
 * A hypha said the person asked for it wherever a line of theirs
 * stood anywhere in the log of the session that made it. So every
 * hypha made by a session they had ever typed to was theirs, a
 * ramus the session germinated by its own judgement among them: on
 * 18 December a session's regress of one was held for their word on
 * a row, and the end of a trial ramus's session stood on their list
 * 31 minutes.
 *
 * So a session on a hypha makes one of theirs only in a run on a
 * line of theirs (lib/internal/session/run-on-their-line.ts). In any
 * other run it makes work of the hypha it is on, which that hypha's
 * session closes on its own word: their say stays on the hypha that
 * leads it. A session on no hypha is read as before, by any line of
 * theirs in its log, since it has no hypha whose work this could be.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { ASKER } from "../../../lib/internal/quest/fields/asker.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { runOnTheirLine } from "../../../lib/internal/session/run-on-their-line.ts";
import { FROM_PERSON, questAddress } from "../../../lib/mesh/address.ts";
import { logOf } from "../lifecycle.ts";
import { cellAskedAtBirth, cellSeededAtBirth } from "./cell-asked-at-birth.ts";

/**
 * What a quest made now in `session`, whose loaded quest is `loaded`,
 * says of who asked for it: the person, where the run under way is
 * on a line of theirs; else the quest the session is on, by its
 * address, since a session at work on one makes another for that
 * work; else, in a session on none, the person where a line of
 * theirs stands anywhere in its log; else the cell its node says
 * asked the session's start, since a hypha such a session makes with
 * none loaded is that start's work (./cell-asked-at-birth.ts), and
 * never where the node may say the person asked it; else, on a
 * machine with no node to ask, the cell its sprout's seed says it
 * came from. Nothing where none of them says, which is read as the
 * person's: unsure is theirs.
 */
export async function askerAtBirth(
	session: ExtensionContext,
	loaded: string | null | undefined,
): Promise<Readonly<Record<string, string>>> {
	const log = logOf(session);
	if (runOnTheirLine(log)) return { [ASKER]: FROM_PERSON };
	if (loaded) return { [ASKER]: questAddress(loaded) };
	if (personWroteIn(log)) return { [ASKER]: FROM_PERSON };
	const cell = (await cellAskedAtBirth()) ?? cellSeededAtBirth(session);
	return cell === undefined ? {} : { [ASKER]: cell };
}
