/**
 * What a session's log says of a question and the looks beside it.
 *
 * A run that lays a look its person can answer and ends on a line
 * asking the same thing asks once: the question is kept under the
 * look and said by nothing while the look asks (here.ts), so their
 * list holds one row, the look's. The question's own row would have
 * shown which choice the session would take, and the look's words may
 * not: so each fold is written to the log, saying where only the
 * question named a choice, and so is each question said beside a look
 * that asks and was not folded with it, to be counted (VV0WMB, 16
 * December 2026). A line left to a gate's go is written here too.
 */

import type { KeptLook } from "../../lib/internal/session/kept-wants.ts";
import type { Look } from "../../lib/mesh/looks/looks.ts";
import { askPartsIn } from "./asking.ts";

/** The log entry that says a question was folded under a look, or stood beside some. */
export const FOLDED_ENTRY = "away-ask-folded";

/** What {@link FOLDED_ENTRY} says. */
export interface Folded {
	/** The question's line. */
	readonly asked: string;
	/** The look it is kept under, where it was folded. */
	readonly look?: KeptLook;
	/**
	 * Set where the reply named the choice its session would take and
	 * the look's own words name none of its choices: what the fold
	 * took from their list with the question's row.
	 */
	readonly choiceNamedOnlyInQuestion?: true;
	/**
	 * Where it was said by itself beside looks that ask: how many of
	 * the session's own, whichever run laid them, and how many another
	 * session of its hypha laid. Two rows for what may be one ask.
	 */
	readonly beside?: { readonly own: number; readonly others: number };
	/**
	 * Where it was left to a go a gate asked already (go-asked.ts):
	 * when that approval began to stand, as an ISO time. Counted each
	 * time a reply ends on it so, whether or not it is said later.
	 */
	readonly go?: string;
}

/** Whether `words` hold `label` as words of their own, in any case. */
function names(words: string, label: string): boolean {
	const letters = label.trim().replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
	if (letters === "") return false;
	return new RegExp(
		`(?<![\\p{L}\\p{N}])${letters}(?![\\p{L}\\p{N}])`,
		"iu",
	).test(words);
}

/**
 * Whether `text` names the choice its session would take while the
 * words of `look` name none of the look's own choices, each read as
 * words of its own: a label inside another word names nothing. A
 * guess, counted to be read by eye: words that only list the choices
 * read as naming one, and a look answered in words offers none to
 * name.
 */
export function choiceOnlyInQuestion(text: string, look: Look): boolean {
	if (askPartsIn(text)?.recommended === undefined) return false;
	const words = `${look.why} ${look.matters ?? ""}`;
	return !(look.choices ?? []).some((one) => names(words, one.label));
}
