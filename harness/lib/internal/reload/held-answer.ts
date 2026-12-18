/**
 * What a node answers the ask for the record of the hold a process
 * runs in (`HeldOwn`, which laid.ts's `askHeld` puts), read from its
 * one line back: the words the hold was started with, and what the
 * node says of that hold beside them.
 *
 * The node answers from its own record, so what is read here is the
 * node's word, where everything a move brings is text a fenced
 * command could have written. Each key beside the command is said
 * only where it holds, and a node from before a key says nothing of
 * it: a reader takes a key left out as not said, never as no.
 */

import { isRecord } from "../record.ts";

/**
 * What the node answered an ask for the record of the hold a process
 * runs in: the command it starts with and, where the node says one,
 * the session it holds as that hold's own (`own_session`). A node
 * from before that word says none, as does one that holds none so.
 * And, only where its node says so ({@link FROM_MADE_ALIKE}), that
 * the machine the hold's session left was made by the machine that
 * made this one.
 */
export type HeldAnswer =
	| {
			readonly ok: true;
			readonly command: readonly string[];
			readonly ownSession?: string;
			readonly madeAlike?: true;
	  }
	| { readonly ok: false; readonly why: string };

/**
 * The key by which a node says, of a hold whose start landed a
 * carried session parked, that the machine the session left was made
 * by the machine that made this one: by its own book of starts and
 * its own record of that machine, never by the words the hold was
 * started with. It says the key only where that is so, and true;
 * anything else, and a node from before the key, reads as not said.
 * It vouches for the two machines and for nothing they share: what a
 * reader takes from it is that reader's own rule (as the cache
 * carry's, ../carry/parked-warm.ts).
 */
const FROM_MADE_ALIKE = "from_made_alike";

const field = (value: unknown, name: string): unknown =>
	isRecord(value) ? value[name] : undefined;

/**
 * What `line`, a node's one line back to `HeldOwn`, says of the hold:
 * its record as read, the node's refusal in its own words, or that
 * the line doesn't read.
 */
export function heldAnswerIn(line: string): HeldAnswer {
	const unread: HeldAnswer = {
		ok: false,
		why: "its node answered what doesn't read",
	};
	let heard: unknown;
	try {
		heard = JSON.parse(line);
	} catch {
		// No JSON is no answer.
		return unread;
	}
	const record = field(field(heard, "Ok"), "HeldOwn");
	const command = field(record, "command");
	if (
		Array.isArray(command) &&
		command.every((word) => typeof word === "string")
	) {
		const own = field(record, "own_session");
		return {
			ok: true,
			command,
			...(typeof own === "string" ? { ownSession: own } : {}),
			...(field(record, FROM_MADE_ALIKE) === true ? { madeAlike: true } : {}),
		};
	}
	const why = field(heard, "Err");
	return typeof why === "string" ? { ok: false, why } : unread;
}
