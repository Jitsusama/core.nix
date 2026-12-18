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
 *
 * A ramus is never theirs by its making. It is a piece cut off a
 * hypha, and their say is on that hypha: on 18 December a session's
 * regress of a ramus under its own hypha, made and regressed in runs
 * their lines began, rang on their machine while their keys were in
 * another session. So a ramus their line would name them for names
 * the hypha that leads it, whether its maker is on that hypha or on
 * another, as its close reads one written before
 * (lib/internal/quest/fields/ramus-leading.ts). Only a hypha no other
 * leads, and an anastomosis, is theirs by a line of theirs.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { ASKER } from "../../../lib/internal/quest/fields/asker.ts";
import { RAMUS_KIND } from "../../../lib/internal/quest/fields/ramus-leading.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { runOnTheirLine } from "../../../lib/internal/session/run-on-their-line.ts";
import { FROM_PERSON, questAddress } from "../../../lib/mesh/address.ts";
import { logOf } from "../lifecycle.ts";
import { cellAskedAtBirth, cellSeededAtBirth } from "./cell-asked-at-birth.ts";

/** What is made: its kind, and the hypha that leads it, where one does. */
interface MadeNow {
	readonly kind: string;
	readonly leading: string | null;
}

/**
 * What the quest `made` now in `session`, whose loaded quest is
 * `loaded`, says of who asked for it: the person, where the run under
 * way is on a line of theirs; else the quest the session is on, by
 * its address, since a session at work on one makes another for that
 * work; else, in a session on none, the person where a line of
 * theirs stands anywhere in its log. A ramus names the hypha that
 * leads it, by its address, wherever any other would name the
 * person. Else the cell its node says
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
	made: MadeNow,
): Promise<Readonly<Record<string, string>>> {
	const log = logOf(session);
	const theirs =
		made.kind === RAMUS_KIND && made.leading
			? questAddress(made.leading)
			: FROM_PERSON;
	if (runOnTheirLine(log)) return { [ASKER]: theirs };
	if (loaded) return { [ASKER]: questAddress(loaded) };
	if (personWroteIn(log)) return { [ASKER]: theirs };
	const cell = (await cellAskedAtBirth()) ?? cellSeededAtBirth(session);
	return cell === undefined ? {} : { [ASKER]: cell };
}
