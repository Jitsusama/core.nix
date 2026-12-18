/**
 * The word a session took that it stays on its machine, kept in its
 * own log so it outlasts its presence (presence-stays.ts says what
 * the word is).
 *
 * A start gives the word once, and after the session's first publish
 * its presence was the only place it stood. A presence is a file of
 * one machine, and it goes more often than a session does: an ended
 * session's is forgotten after a day, a hosted conversation's at each
 * close, and a harness from before the word writes it without one.
 * Each of those left a session that stays carried as any other, with
 * nothing said. So the session's log keeps the word it took, with
 * the machine it took it on, and each start reads the newest entry
 * of its own: one this machine kept is the word it had, taken up
 * again where the machine still has room for it.
 *
 * An entry is its session's alone, as what a log keeps of its senses
 * is (senses-kept.ts): a fork's log holds its parent's entries under
 * the parent's id, and a fork stays by nothing. One another machine
 * kept says nothing here, since the word is of one machine; carried
 * back to the machine that kept it, the session takes the word up
 * again there, counted as any start's.
 */

import { isRecord } from "../internal/record.ts";
import { isKeptMachine } from "./heard-kept.ts";
import { type Stays, staysSaid } from "./presence-stays.ts";

/** The log entry that keeps the word a session took that it stays. */
export const STAYS_KEPT = "mesh-stays-kept";

/** What a {@link STAYS_KEPT} entry holds. */
export interface KeptStays {
	/** The session that took the word, or let it go. */
	readonly session: string;
	/** The machine it stays on. */
	readonly machine: string;
	/** The word as its presence said it, or null once it stays no more. */
	readonly stays: Stays | null;
}

/** What `value` holds as an entry of `session`'s, or nothing. */
function keptOf(value: unknown, session: string): KeptStays | undefined {
	if (
		!isRecord(value) ||
		value.type !== "custom" ||
		value.customType !== STAYS_KEPT
	) {
		return undefined;
	}
	const data = value.data;
	if (
		!isRecord(data) ||
		data.session !== session ||
		!isKeptMachine(data.machine)
	) {
		return undefined;
	}
	const { stays } = staysSaid({ stays: data.stays });
	return { session, machine: data.machine, stays: stays ?? null };
}

/**
 * The word `session` last took on `machine`, as the newest
 * {@link STAYS_KEPT} entry of its own among `entries` says it.
 * Nothing where its log keeps none, where the newest says it stays
 * no more, or where another machine kept it.
 */
export function staysKeptIn(
	entries: readonly unknown[],
	session: string,
	machine: string,
): Stays | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const kept = keptOf(entries.at(at), session);
		if (kept === undefined) continue;
		return kept.machine === machine ? (kept.stays ?? undefined) : undefined;
	}
	return undefined;
}

/**
 * Keeps in the log, through `write`, the word `session` stays on
 * `machine` by each time it is handed one, or handed none, unless
 * the newest entry of its own among `entries` says the same of this
 * machine already. A session that never took a word writes nothing.
 * `entries` is the branch the session stands on, so a session whose
 * leaf moves makes its keeper again over the branch it moved to.
 */
export function staysKeeper(
	entries: readonly unknown[],
	session: string,
	machine: string,
	write: (kept: KeptStays) => void,
): (stays: Stays | undefined) => void {
	const keyOf = (stays: Stays | undefined) => JSON.stringify(stays ?? null);
	let last = keyOf(staysKeptIn(entries, session, machine));
	return (stays) => {
		const key = keyOf(stays);
		if (key === last) return;
		write({ session, machine, stays: stays ?? null });
		last = key;
	};
}
