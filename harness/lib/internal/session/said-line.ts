/**
 * Whether words a session read as a user's are a line the person said.
 *
 * The standing's strip counts the person's absence from such a line,
 * the record of their lines keeps it (own-lines.ts), and what carries
 * a line as a need judges it (extensions/line-needs-workflow), so the
 * rule is said once, here. When they last wrote in a session, as its
 * presence says it, is the time of such a line too.
 */

import { RESUMED_TEXT } from "../../mesh/steer.ts";
import { zonedTimeOf } from "../../mesh/zoned-time.ts";
import { isOwnWordsAsk } from "../quest/sessions/necromass.ts";
import { isRecord } from "../record.ts";
import { isPersonsOwnText, userTextOf } from "./driven.ts";

/**
 * Whether a user message's words are a line the person said: their
 * own, and not the sentence the harness writes for a bare Resume from
 * the launcher, which is their act and holds no word of theirs, so it
 * neither is answered nor ends the stretch (council 000011, F39), nor
 * the ask a session is sent as its quest ends, which wants one line
 * back and nothing after it (council 000013, F80). An answer picked
 * from their look list is theirs: they chose its words.
 */
export function isSaidLine(words: string): boolean {
	return (
		isPersonsOwnText(words) && words !== RESUMED_TEXT && !isOwnWordsAsk(words)
	);
}

/**
 * When a log last holds a line the person said, as that entry is
 * dated; nothing where it holds none or the entry's date can't be
 * read. A steer a peer agent or the machine wrote is none of theirs,
 * though an old log holds one with no header, and neither is a line
 * the harness writes under none: a session's last hour would else
 * read as theirs for the ask its quest's end sent it. Pi has dated
 * entries by a count of milliseconds and by an ISO time, and a time
 * with no zone is none, since two machines would read it as
 * different instants.
 */
export function personLastWroteAt(
	entries: readonly unknown[],
): number | undefined {
	const wrote = entries.filter((entry) => {
		const text = userTextOf(entry);
		return text !== undefined && isSaidLine(text);
	});
	const last = wrote[wrote.length - 1];
	const dated = isRecord(last) ? last.timestamp : undefined;
	const at =
		typeof dated === "number" ? dated : Date.parse(zonedTimeOf(dated) ?? "");
	return Number.isFinite(at) ? at : undefined;
}
