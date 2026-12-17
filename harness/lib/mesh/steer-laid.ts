/**
 * The word `laid` in a steer inbox: the machine's to-do program saying
 * that an item a session wrote for its person now stands at their
 * side.
 *
 * A session on a worker machine writes what waits on its person where
 * no launcher reads it, and says it in its presence. The person's own
 * machine reads that presence, and its to-do daemon lays the item on
 * their list. Until that has happened nothing on the worker machine
 * can tell whether they can read it: on 17 December two sessions there
 * were each answered that a row held them, one for 75 minutes, and no
 * row stood at the person's side. So the daemon says so, once for each
 * key and saying as it first lays the item, and the node brings the
 * word to the session's inbox:
 *
 *     {"act": "laid", "want": "to-do:HYPHA:ID", "raised": N,
 *      "from": "machine", "by": "to-do"}
 *
 * `want` is the item's key, as its presence says it, and `raised` the
 * number of the saying the daemon read there (`said`,
 * lib/mesh/waiting.ts), so a word for an earlier saying confirms
 * nothing of a later one. It carries no words, look or answer, and
 * any written beside it are dropped.
 *
 * It is the machine's word alone, from its to-do program: a `laid`
 * naming the person, a cell, nobody or another program is no steer,
 * as is one without a to-do's key or a count of its saying. A session
 * that takes it starts no turn and is told nothing
 * (waiting-laid.ts), and a parked one is not woken
 * for it (parked.ts).
 */

import { isRaising } from "../internal/session/wants.ts";
import type { Steer } from "./steer.ts";
import { FROM_MACHINE } from "./steer-who.ts";

/**
 * How the id of a want that is a to-do opens: what a session has
 * waiting on its person, as its presence says it to other machines,
 * named `to-do:QUEST:ID`.
 */
export const TO_DO_WANT = "to-do:";

/** The machine's program that judges what waits on the person. */
export const TO_DO_PROGRAM = "to-do";

/** The act: an item is laid at the person's side. */
export const LAID = "laid";

/** Whether what a steer's file holds says the act `laid`, whoever wrote it. */
export function saysLaid(parsed: object): boolean {
	return "act" in parsed && parsed.act === LAID;
}

/**
 * The steer a `laid` in the file `file` is, where `from` is the
 * machine and `program` its to-do program, and it names a to-do's key
 * and the count of a saying; nothing otherwise.
 */
export function laidSteer(
	parsed: object,
	from: string,
	program: string | undefined,
	file: string,
): Steer | undefined {
	if (from !== FROM_MACHINE || program !== TO_DO_PROGRAM) return undefined;
	const want = "want" in parsed ? parsed.want : undefined;
	const raised = "raised" in parsed ? parsed.raised : undefined;
	if (typeof want !== "string" || !want.startsWith(TO_DO_WANT)) {
		return undefined;
	}
	if (want.length === TO_DO_WANT.length || !isRaising(raised)) {
		return undefined;
	}
	const at = "at" in parsed && typeof parsed.at === "string" ? parsed.at : "";
	return {
		text: "",
		act: LAID,
		...(at ? { at } : {}),
		from,
		by: program,
		want,
		raised,
		file,
	};
}
