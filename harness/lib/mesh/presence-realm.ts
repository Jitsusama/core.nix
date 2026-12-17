/**
 * What a presence says of how its session came to its realm: that a
 * starter chose it, and which, or nothing where the session only took
 * the realm its environment already held.
 *
 * Every login shell names the machine's first realm, so a session
 * begun with no realm named lands on that realm's node like one begun
 * there on purpose, and its presence alone tells nobody which it was.
 * A starter that names a realm for the pi it starts says so with one
 * word, its own kind (`inoculate`, `reopen`, `sprout`, `carry`,
 * `regrow`, `launcher`), in that pi's environment, and the session
 * says the word in its presence, so a judge can tell a realm named
 * from one defaulted to.
 *
 * The word is of one session. A session takes it out of its
 * environment as it reads it, so no shell or command begun inside a
 * chosen session starts a pi that reads as chosen. It says the word
 * through a reload, which is no start, and through every way back
 * into itself on its machine, a park and a wake, a restart in place, a
 * reopen or a newer harness taken, since each finds the environment
 * empty and the realm as it was chosen; a later start that leaves a
 * word of its own says that one. A starter that only hands on its own
 * session's realm hands the choice on with it, under its own word, and
 * hands on none where its own session's realm was never chosen.
 */

import type { Owner } from "../core/process/process.ts";
import { sameRun } from "./presence-run.ts";

/** The variable a starter says its word in, on the pi it starts alone. */
export const REALM_CHOSEN_VARIABLE = "PI_REALM_CHOSEN_BY";

/** What a starter's word may be: one short lowercase word. */
const WORD = /^[a-z][a-z0-9-]{0,31}$/;

/** What a presence says of how its session came to its realm. */
export interface RealmChoice {
	/**
	 * The kind of starter that chose the session's realm, as one word:
	 * the same through a reload and each way back into the session on
	 * its machine, until a later start leaves its own. Missing where the
	 * session only took the realm its environment held, and from a peer
	 * whose harness says none; never empty, and never a realm's name.
	 */
	readonly realmChosenBy?: string;
}

/** `value` as a starter's word, or nothing where it isn't one. */
function wordOf(value: unknown): string | undefined {
	return typeof value === "string" && WORD.test(value) ? value : undefined;
}

/** What a presence read from disk says of its realm, held to its shape. */
export function realmChosenSaid(one: Record<string, unknown>): RealmChoice {
	const word = wordOf(one.realmChosenBy);
	return word === undefined ? {} : { realmChosenBy: word };
}

/** A session's own environment, as a start reads and changes it. */
interface StartEnvironment {
	get(name: string): string | undefined;
	delete(name: string): void;
}

/**
 * The word the starter of this run left in `env`, taken out of it so
 * nothing the session starts inherits it, or nothing where none was
 * left. One out of shape reads as none and is told to `misshapen`,
 * once, since it is gone from `env` after.
 */
export function takeRealmChosen(
	env: StartEnvironment,
	misshapen?: (said: string) => void,
): string | undefined {
	const said = env.get(REALM_CHOSEN_VARIABLE);
	if (said === undefined) return undefined;
	env.delete(REALM_CHOSEN_VARIABLE);
	const word = wordOf(said);
	if (word === undefined) misshapen?.(said);
	return word;
}

/** What of the presence a start finds says how its session came to its realm. */
interface Before extends RealmChoice {
	readonly session?: string;
	readonly machine?: string;
	readonly state?: string;
	readonly ended?: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/** The session a peer is made for, its process, and the word its start took. */
interface Starting extends RealmChoice {
	readonly session: string;
	readonly owner?: Pick<Owner, "pid" | "startedAt">;
}

/**
 * The word a peer made for `at` says: what this start took, where it
 * took one, and otherwise what `before`, the presence it starts from,
 * said, where that presence is this session's own.
 *
 * A session comes back into itself with nothing in its environment:
 * a reload, a wake from a park, a restart in place, a reopen by hand
 * and a newer harness taken in a new process all find the word taken
 * out by its first start. Kept through a reload alone, the word of a
 * session the launcher started was lost at its first park, within the
 * hour, and the session read as defaulted from then on.
 *
 * A stale presence hands the word to no other session. Presences are
 * kept by session id, and `before` is the one found under this
 * session's own, which pi gives one conversation and no other: a
 * spawn, a sprout, a fork and a launcher's window each start a
 * session under a fresh id and find none. They are kept apart for
 * each realm on each machine, so it is this machine's word of this
 * realm. One its node wrote of the session on another machine names
 * that machine and is not its own: a carry's arrival says only what
 * the carry left it. The session a log rolled over from has another
 * id, and hands on only in the process that rolled it, as before.
 */
export function realmChosenKept(
	before: Before | undefined,
	at: Starting,
): string | undefined {
	const own = before?.session === at.session && before.machine === undefined;
	const rolled = before?.ended === undefined && sameRun(before, at.owner);
	return (
		at.realmChosenBy ??
		(own || rolled ? wordOf(before?.realmChosenBy) : undefined)
	);
}

/**
 * What a starter of kind `by` puts in the environment of the pi it
 * starts in its own session's realm: its word, where `own`, its own
 * session's presence, says that realm was chosen, and nothing where it
 * wasn't, so a session begun by default has no chosen children.
 */
export function realmHandedOn(
	by: string,
	own: RealmChoice | undefined,
): Readonly<Record<string, string>> {
	return wordOf(own?.realmChosenBy) !== undefined && wordOf(by) !== undefined
		? { [REALM_CHOSEN_VARIABLE]: by }
		: {};
}
