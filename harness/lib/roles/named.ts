/**
 * Whether the person's words name a role.
 *
 * A fleet or a review round runs another model than its usual one only
 * where the person named it, and a model is named by its id or by a
 * word of it (lib/internal/session/asked-models.ts). A role's id is an
 * everyday word (find, build, list), which nearly any line holds. So a
 * role is named only by its whole word, `role/find`.
 */

import { candidateFrom, ROLE_PROVIDER } from "./work.ts";

/** A character that carries a word on, so a match beside it is part of a longer one. */
const WORD = /[\w/-]/u;

/** Whether `text` holds `word` standing by itself. */
function holds(text: string, word: string): boolean {
	const said = text.toLowerCase();
	for (let at = said.indexOf(word); at >= 0; at = said.indexOf(word, at + 1)) {
		const before = said[at - 1] ?? " ";
		const after = said[at + word.length] ?? " ";
		if (!WORD.test(before) && !WORD.test(after)) return true;
	}
	return false;
}

/**
 * Why the role `named` is refused for a fleet or a round whose usual
 * model is `usual`, or nothing: it is no role, it is the usual model,
 * nothing is usual, or the person named it by its whole word in `said`
 * or to the session's starter, which `carried` it.
 */
export function unnamedRole(
	named: string,
	usual: string | undefined,
	said: readonly string[],
	carried: readonly { readonly model: string }[] = [],
): string | undefined {
	const role = candidateFrom(named.toLowerCase());
	if (role?.provider !== ROLE_PROVIDER || usual === undefined) return undefined;
	const word = `${ROLE_PROVIDER}/${role.id}`;
	const heard = [usual, ...said, ...carried.map((one) => one.model)];
	if (heard.some((text) => holds(text, word))) return undefined;
	return `${named} is refused: a kind of work is named for a fleet or a review round only by its whole word, ${word}, in the person's own line, since its id alone is a word nearly any line holds. Leave the model out and give each job or reviewer a distinct persona instead.`;
}
