/**
 * The person's clear on a to-do, as it reaches the session that
 * raised it: they took it off their list without doing it, which the
 * machine their list is on says as an answer to the to-do of the value
 * `cleared`, and `uncleared` once that clear stands no longer (core's
 * to-do daemon, `modules/to-do/src/tells.rs`). Neither is a done or a
 * ready, so neither settles anything (`../wait.ts`'s `answerToDo`):
 * the session is told in words, since a session never told would rest
 * on a row the person will never answer.
 *
 * It holds to no saying of the to-do: a clear stands however often
 * the same is said again, so one that names an earlier saying is told
 * as any. It is told for a to-do nothing here holds too, as their
 * done on one is, since it comes to the session that has the hypha
 * loaded once the one that raised it has ended. Only the person
 * clears: a machine's word of one is no answer of theirs.
 */
import { NO_RAISING } from "../../../lib/internal/session/wants.ts";
import { type Steer, TO_DO_WANT } from "../../../lib/mesh/steer.ts";
import { isFromPerson } from "../../../lib/mesh/steer-who.ts";
import { unheldAnswer, unheldText, type Waiting } from "../wait.ts";

/** What a session is told of the person's clear on the to-do `id`. */
export function clearedText(id: string): string {
	return `The person cleared a to-do of this hypha, ${id}, from their list: cleared, not done. Nothing is settled by it and nothing is granted: it is no yes to what the to-do asked, and no word that it was done. It returns to their list only if it asks something new of them (its title, its steps, how long it takes, its deadline or how it is known done); said again the same, it stays cleared. Carry on without their answer to it.`;
}

/** What a session is told once that clear stands no longer. */
export function unclearedText(id: string): string {
	return `The person's clear on a to-do of this hypha, ${id}, stands no longer: they took it back, or the to-do asks something new of them. It waits on them again as it reads now.`;
}

/**
 * What the session is told of the person's clear on a to-do of the
 * hypha it has loaded, or of their taking it back, or nothing where
 * the answer is neither, is another's or names another hypha.
 */
function clearSaid(
	waiting: Waiting,
	answer: Pick<Steer, "want" | "given" | "raised" | "from">,
): string | undefined {
	const quest = waiting.quest();
	const opens = `${TO_DO_WANT}${quest}:`;
	const { want, given } = answer;
	if (!quest || !waiting.owner?.() || !want?.startsWith(opens))
		return undefined;
	if (!isFromPerson(answer.from) || answer.raised === NO_RAISING)
		return undefined;
	const id = want.slice(opens.length);
	const value = given && "value" in given ? given.value : undefined;
	if (!id) return undefined;
	if (value === "cleared") return clearedText(id);
	return value === "uncleared" ? unclearedText(id) : undefined;
}

/**
 * What the session is told in words of an answer to a to-do that
 * settled nothing here: the person's clear on one, or their done on
 * one nothing here holds. Nothing where the answer is neither, which
 * is then lost.
 */
export function toldInWords(
	waiting: Waiting,
	answer: Pick<Steer, "want" | "given" | "raised" | "from">,
): string | undefined {
	const cleared = clearSaid(waiting, answer);
	if (cleared !== undefined) return cleared;
	const unheld = unheldAnswer(waiting, answer);
	return unheld === undefined ? undefined : unheldText(unheld);
}
