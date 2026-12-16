/**
 * Whose words an answer to an ask of no choices holds.
 *
 * An ask a session puts by the line its reply closes on takes no
 * answer itself and leaves the words given it to be handed on as a
 * line of the person's (`lib/internal/session/line-ask.ts`). Whoever
 * can write to a session's inbox can write an answer there, so the
 * words are the person's only by the rule their talk from the launcher
 * passes: written under their name, said outright, and opening with no
 * header of a program's. Anything else is nobody's line.
 */

import { isPersonsTalk, type Steer } from "./steer.ts";

/**
 * The words `answer` gives where they are the person's own; nothing
 * for a pick, blank words, a peer's or the machine's, words naming
 * nobody, or a program's under the person's name.
 */
export function ownWordsIn(
	answer: Pick<Steer, "given" | "from">,
): string | undefined {
	const { given, from } = answer;
	if (given === undefined || !("other" in given)) return undefined;
	const theirs = isPersonsTalk({
		text: given.other,
		...(from ? { from } : {}),
	});
	return theirs ? given.other : undefined;
}
