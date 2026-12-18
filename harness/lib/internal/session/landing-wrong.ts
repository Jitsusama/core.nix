/**
 * What a merge says is known wrong with what it lands: what was not
 * run, not covered or left undone, worst first, or the one word that
 * says nothing is.
 *
 * A merge already tells its repository's network that it landed, by a
 * note the mesh writes itself (extensions/mesh-workflow/landing-notes.ts).
 * The note named the change and nothing a peer acts on, so each writer
 * wrote a second line by hand with the commit, what undoes it and what
 * is known wrong, and sent it to the cells that keep what the change
 * touches. On one cloud machine, from 00:00 to 06:45 UTC on 18 December
 * 2026, the mesh wrote 361 such notes and 129 sessions wrote 330 lines
 * of their own beside them, a median 1,252 characters each, to 1,114
 * addresses, for 219 changes of which the mesh had already noted 187;
 * 85 answers followed them. Five keepers heard a quarter to two fifths
 * of everything they were sent that way (QEST-20261217-SYUS7C, "No
 * Cell Is a Desk").
 *
 * So the merge is asked for it, as it is asked for its line for the
 * person (landing-line.ts), and the note carries it with the commit
 * and what undoes it: the landing is said once, by the program that
 * made it, and is kept with the landing where any cell reads it.
 */

import { oneLine as folded } from "../../mesh/one-line.ts";
import { scrubSecrets } from "../secrets/secrets.ts";

/** The one word a merge says where nothing is known wrong with what it lands. */
export const NONE_WRONG = "none";

/**
 * The longest it is kept at: about half the length of the lines
 * written by hand, which said the commit, the undo and the change's
 * name as well.
 */
export const WRONG_CHARS = 600;

/** Whether `said` is the one word that says nothing is known wrong. */
export function saysNoneWrong(said: unknown): boolean {
	return (
		typeof said === "string" &&
		said.trim().replace(/\.$/, "").toLowerCase() === NONE_WRONG
	);
}

/**
 * What is known wrong as it is kept: one line with no credential in
 * it, without its closing stop, cut at {@link WRONG_CHARS}; the one
 * word where it is that word in any case; nothing where none is said.
 */
export function wrongSaid(said: unknown): string | undefined {
	if (typeof said !== "string") return undefined;
	if (saysNoneWrong(said)) return NONE_WRONG;
	const line = folded(scrubSecrets(said).text).replace(/\.$/, "");
	if (line === "") return undefined;
	return line.length <= WRONG_CHARS
		? line
		: `${line.slice(0, WRONG_CHARS - 1).trimEnd()}\u2026`;
}
