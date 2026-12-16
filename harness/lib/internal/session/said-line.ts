/**
 * Whether words a session read as a user's are a line the person said.
 *
 * The standing's strip counts the person's absence from such a line,
 * the record of their lines keeps it (own-lines.ts), and what carries
 * a line as a need judges it (extensions/line-needs-workflow), so the
 * rule is said once, here.
 */

import { RESUMED_TEXT } from "../../mesh/steer.ts";
import { isOwnWordsAsk } from "../quest/sessions/necromass.ts";
import { isPersonsOwnText } from "./driven.ts";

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
