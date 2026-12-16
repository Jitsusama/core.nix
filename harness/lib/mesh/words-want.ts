/**
 * A want that offers no answer and takes the person's own words.
 *
 * An ask a session puts by the line its reply closes on, and a run
 * ended blocked, said a line and no choices, so a launcher could show
 * the ask and offer nothing for it: the person had to go to the
 * session's window to answer. On 10 December Joel said that nothing
 * may wait on him that he can't act on where he is. Such a want now
 * says an ask of no choices that takes their own words, which is what
 * a launcher reads to offer them a place to write. An older harness
 * says no ask on such a want, so a reader that offers words only
 * where the want says so never writes to a session that refuses them.
 *
 * The mesh says it, and not the session's own wants, because the mesh
 * is what takes the words: only the steerer knows who wrote an answer,
 * and only the person's own are a line of theirs (see
 * `extensions/mesh-workflow/peer/steerer.ts`).
 */

import { isPersonsTalk, type Steer } from "./steer.ts";
import type { Want, WantAsk } from "./want.ts";

/** The ask of a want that offers no answer and takes words. */
const WORDS_ALONE: WantAsk = { choices: [], allowOther: true };

/** Whether `ask` offers no answer and takes the person's own words. */
export function takesWordsAlone(ask: WantAsk | undefined): boolean {
	return (
		ask !== undefined &&
		ask.choices.length === 0 &&
		ask.allowOther === true &&
		ask.look === undefined
	);
}

/**
 * `want` as a presence says it: a question or a run ended blocked
 * that says no ask of its own says the ask of no choices that takes
 * words. An answer kept to be read asks nothing, a held call waits
 * for the person to be back, and an approval or a secret ask is
 * answered by its own panel or machine, so each is said as it is.
 */
export function sayingItTakesWords(want: Want): Want {
	const asks = want.kind === "question" || want.kind === "blocked";
	if (!asks || want.ask !== undefined) return want;
	if (want.held === true || want.answer === true) return want;
	return { ...want, ask: WORDS_ALONE };
}

/**
 * The words `answer` gives where they are the person's own, written to
 * a want among `wants`, by kind as a session's mesh holds them, that
 * offers no answer and takes words; nothing
 * for a pick, blank words, a peer's or the machine's, a program's
 * under the person's name, or a want the session doesn't say. The want
 * is found by its id alone: a session parks with such an ask standing
 * and numbers its raisings anew when it starts, while the id, its kind
 * and when it began, is kept.
 */
export function ownWordsTo(
	answer: Pick<Steer, "want" | "given" | "from">,
	wants: ReadonlyMap<unknown, Want>,
): string | undefined {
	const { given, from } = answer;
	if (given === undefined || !("other" in given)) return undefined;
	if (!isPersonsTalk({ text: given.other, ...(from ? { from } : {}) })) {
		return undefined;
	}
	for (const want of wants.values()) {
		if (want.id === answer.want && takesWordsAlone(want.ask)) {
			return given.other;
		}
	}
	return undefined;
}
