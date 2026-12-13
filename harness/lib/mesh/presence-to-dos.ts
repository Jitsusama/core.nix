/**
 * The to-dos a presence holds: what its session has waiting on the
 * person for its quest, so a launcher on another machine lists them
 * without reading the folder of the machine that keeps them
 * (waiting.ts says what an item is).
 *
 * They are said on every machine alike, the person's own too, and are
 * no want: none rings and none takes a session's place for one. A
 * session that ended says them still, since what waits on him still
 * waits, until one carries its quest on and says them as its own.
 *
 * How an item will be known done, and ready, is said in one word
 * each: `person`, `check`, or `signal:` and a signal's name. A
 * check's command is never said: it is its session's to run, on its
 * own machine, and a presence is read by every peer and crosses a
 * link whole. `said` counts how often its session has said the item
 * anew, which an answer names, so one about an earlier saying is
 * passed over.
 *
 * An item's words are its session's own, so each is held, as it is
 * said and again as it is read, to one line of bounded length with
 * its credentials out of sight, and what names a thing (a quest, an
 * id, a machine, a signal) to itself whole or nothing. What reads
 * them reads a bounded count of bounded strings, and one item for
 * one quest and id.
 */

import type { WaitingItem } from "./waiting.ts";

/** One to-do as a presence holds it. */
export interface SaidToDo {
	/** The quest it waits for, and its own name within that quest. */
	readonly quest: string;
	readonly id: string;
	/** What he is to do, in a few words, and why it waits on him. */
	readonly title: string;
	readonly why?: string;
	readonly minutes: number;
	/** Whether he can do it now. */
	readonly ready: boolean;
	/** When he can do it, in his words. */
	readonly when?: string;
	/** The time it is for, and the time it must be done by. */
	readonly at?: string;
	readonly deadline?: string;
	/** The machine it is done at, by name. */
	readonly machine?: string;
	readonly steps?: readonly string[];
	readonly raisedAt?: string;
	readonly checkedAt?: string;
	/** Which saying of it this is: 0 from before sayings were counted. */
	readonly said: number;
	/** How it will be known done: `person`, `check` or `signal:NAME`. */
	readonly done: string;
	/** How it will be known ready, in the same words, when it isn't yet. */
	readonly readyBy?: string;
}

/** The to-dos a presence says for `items`: none, until the next commit. */
export function toDosToSay(
	_items: readonly WaitingItem[],
	_keptHome: (quest: string) => boolean = () => false,
): readonly SaidToDo[] {
	return [];
}

/** The to-dos a presence read from disk says: none, until the next commit. */
export function toDosSaid(_value: unknown): { toDos?: readonly SaidToDo[] } {
	return {};
}
