/**
 * What a start's own words say of its model and its effort.
 *
 * A role's table names an effort, and so may the start: `--thinking
 * low`, or `role/find:low`. The start's word is the caller's and wins;
 * the table's stands where the start named none. pi folds both into
 * one level before an extension runs, so which it was is read from the
 * words pi was started with.
 */

import { isThinkingLevel, type ThinkingLevel } from "../thinking/index.ts";
import { candidateFrom, ROLE_PROVIDER } from "./work.ts";

/**
 * The value of `flag` among `argv`, joined by `=` or as the next word:
 * its last saying, which is the one pi takes.
 */
function flagged(argv: readonly string[], flag: string): string | undefined {
	let value: string | undefined;
	for (const [at, word] of argv.entries()) {
		if (word === "--") break;
		if (word === flag) value = argv[at + 1];
		else if (word.startsWith(`${flag}=`)) value = word.slice(flag.length + 1);
	}
	return value;
}

/** Whether the start itself named a model, as `--model`. */
export function modelAsked(argv: readonly string[]): boolean {
	return flagged(argv, "--model") !== undefined;
}

/**
 * The effort the start itself named: `--thinking`'s, else the one
 * after the colon of the role `--model` names. A word that is no
 * effort names none.
 */
export function levelAsked(argv: readonly string[]): ThinkingLevel | undefined {
	const thinking = flagged(argv, "--thinking");
	if (thinking !== undefined) {
		return isThinkingLevel(thinking) ? thinking : undefined;
	}
	const model = flagged(argv, "--model");
	const named = model === undefined ? undefined : candidateFrom(model);
	return named?.provider === ROLE_PROVIDER ? named.level : undefined;
}
