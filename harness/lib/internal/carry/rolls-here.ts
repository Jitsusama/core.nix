/**
 * How a session that carries itself has its log rolled: by its own
 * pi, which alone holds its branch and what each extension carries
 * across a roll.
 *
 * A carry stages a rolled log from a roll it is handed
 * (log-rolled.ts), and the roll is a rollover's
 * (../session/rollover.ts): the entries from the last compaction's
 * first kept one on, each extension's state before that, and a
 * record of what the extensions gathered for it on the session's
 * bus. The carry's own code runs in the mesh's extension, which
 * holds no bus, and under a host one process runs many sessions,
 * each with a bus of its own. So the extension that rolls a log
 * over says here, for each session it starts in, how that session's
 * log is rolled, and a carry asks here for the session it carries.
 *
 * A session rolls only for a machine that says it lays the whole
 * log that follows (arrival-takes.ts's `sessionParent`), and only
 * where its pi said how: a session no pi runs, carried by
 * `pi-carry`, and one whose pi is from before this, go with their
 * log as it is. A machine whose word is known and says no such
 * thing is named as one that lays none, so a log an earlier carry
 * rolled stays rather than land without its parent; of a machine
 * that gave no word, as a carry no order asked knows none, nothing
 * is said.
 */

import { type SessionCell, sessionCell } from "../../core/session/slot.ts";
import type { Rolled } from "../session/rollover.ts";
import { sessionParentSaid } from "./arrival-takes.ts";
import type { LogGoes } from "./log-rolled.ts";

/** What a roll reads of a session, as pi's session manager answers it. */
export interface RolledSession {
	getSessionId(): string;
}

/**
 * How one session's log is rolled: the fresh log a rollover would
 * write of `sessions`, its record naming `parent`, or nothing where
 * its branch holds no compaction.
 */
export type Roller<S extends RolledSession = RolledSession> = (
	sessions: S,
	parent: string,
) => Rolled | undefined;

/** How a session's pi said its log is rolled, with the session it said it of. */
interface Said {
	readonly id: string;
	readonly roller: Roller;
}

/**
 * What the pi of the session `id` said of rolling it: the session's
 * own under a host, and on a plain pi the one the process holds,
 * which names its session since a pi takes up another in its life.
 */
const saidOf = (id: string): SessionCell<Said> =>
	sessionCell<Said>("pi.carry.roller", id);

/**
 * Says how the session `id` is rolled for a carry, over any said
 * before; answers what takes that word back, where it still stands.
 */
export function rollsWith<S extends RolledSession>(
	id: string,
	roller: Roller<S>,
): () => void {
	const said: Said = { id, roller: roller as unknown as Roller };
	const cell = saidOf(id);
	cell.set(said);
	return () => {
		if (cell.get() === said) cell.clear();
	};
}

/**
 * What a carry of `sessions` to the machine `to` knows of how its
 * log goes, as `carryAway` takes it, by `takes`, that machine's word
 * as the carry's order holds it. Where the word says its arrival
 * lays the whole log that follows a rolled one: the roll, where a
 * pi here said how the session rolls. Where it says no such thing:
 * that the machine lays none. Where the carry holds no word: nothing.
 */
export function rollsFor(
	sessions: RolledSession,
	to: string,
	takes: string | undefined,
): LogGoes {
	if (takes === undefined) return {};
	if (!sessionParentSaid(takes)) return { laysNone: to };
	const id = sessions.getSessionId();
	const said = saidOf(id).get();
	if (said?.id !== id) return {};
	return { rolls: { roll: (parent) => said.roller(sessions, parent) } };
}
