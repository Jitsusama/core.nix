/**
 * The two acts a steer may give in the machine's name: how a secret
 * ask sent home ended, and what the to-do program found of a to-do.
 * Every other act is the person's, or a cell's hold (steer.ts).
 */

import { HOME_ASK_WANT } from "../internal/session/wants.ts";
import { TO_DO_PROGRAM, TO_DO_WANT } from "./steer-laid.ts";
import { FROM_MACHINE } from "./steer-who.ts";

/** How the id of a want that is a secret ask sent home opens. */
const SECRET_ASK_WANT = `${HOME_ASK_WANT}@`;

/** Whether a steer answers a want whose id opens with `opening`. */
function answersA(parsed: object, opening: string): boolean {
	return (
		"act" in parsed &&
		parsed.act === "answer" &&
		"want" in parsed &&
		typeof parsed.want === "string" &&
		parsed.want.startsWith(opening)
	);
}

/** Whether a steer answers a want that is a secret ask sent home. */
export function answersSecretAsk(parsed: object): boolean {
	return answersA(parsed, SECRET_ASK_WANT);
}

/**
 * Whether a steer is the machine's own finding of a to-do, that it is
 * done or ready: the other act a machine may give.
 */
export function findsToDo(parsed: object, from: string): boolean {
	return (
		from === FROM_MACHINE &&
		answersA(parsed, TO_DO_WANT) &&
		"by" in parsed &&
		parsed.by === TO_DO_PROGRAM
	);
}

/**
 * Whether a steer is the machine's answer, in words, to a want that is
 * a secret ask sent home: one of the two acts a machine may give.
 */
export function endsSecretAsk(parsed: object, from: string): boolean {
	return (
		from === FROM_MACHINE &&
		answersSecretAsk(parsed) &&
		"other" in parsed &&
		!("value" in parsed)
	);
}
