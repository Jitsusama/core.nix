/**
 * What holds the idle clock's park of a session on a worker machine,
 * beyond what holds any park.
 *
 * Its person's Park there is their own choice at the moment they make
 * it. The clock parks unasked, with nobody at the machine, so it parks
 * only a session whose wake is shown to come back as itself: in a
 * folder that still stands, in the tree its worker machine cut for
 * it, where its conversation was made.
 * A wake that begins elsewhere stops at pi's own question of whether
 * to fork the conversation, at a terminal nobody is at, and the asker
 * sees a peer that woke and never answers (a session sat deaf so for
 * 32 minutes on 16 December). A start made again is held to the same
 * (reload-workflow's room.ts), and a wake is begun the same way.
 *
 * The flags pi runs with are not asked after. A wake names the
 * session by its id with its model flags alone (laid.ts's
 * `againCommand`), and the machine's launcher adds the rest as it did
 * at the start: the harness's extensions, the session folder, the
 * skills, the tools, the fence. Read as a plain pi's are, where a
 * restart drops what it isn't given, those flags held every park: on
 * 16 December the first worker machine switched on parked none of 50
 * idle sessions, each kept awake as one whose wake «would drop
 * --no-extensions, --no-approve, --session-dir, -e», all the
 * launcher's own. A start made again there asks nothing of them
 * either, and came back whole each time a harness was laid that day.
 */

import { beginsElsewhere } from "../../lib/internal/reload/begins-held.ts";
import {
	type BeginsCarried,
	folderMisses,
} from "../../lib/internal/reload/laid.ts";
import { treeMoved } from "../../lib/internal/reload/sprout-tree.ts";

/** Why the clock parks no session nothing vouches the wake's folder of. */
export const WAKE_BEGINS_UNTOLD =
	"nothing says its wake would begin in the folder its conversation was made in, and one begun elsewhere stops at a question nobody answers";

/** A session the clock would park, as its wake would be begun. */
export interface Woken {
	/** The folder the session runs in. */
	readonly folder: string | undefined;
	/** Its conversation's record. */
	readonly record: string | undefined;
	/** The folder a worker machine's start reads records from. */
	readonly reads: string;
	/** The launcher's own asking of where a carried session begins. */
	readonly begins?: BeginsCarried;
}

/**
 * Why a wake of `seat` would not come back as the session it is, or
 * nothing where everything read here says it would. Read from the
 * machine alone, starting no program, so a look asks it each minute.
 */
export function wakeAstray(
	seat: Woken,
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	const nowhere = folderMisses(seat.folder);
	if (nowhere !== undefined) return nowhere;
	const moved = treeMoved(seat.folder, env);
	if (moved !== undefined) return moved;
	return beginsElsewhere(seat, env) === undefined
		? undefined
		: WAKE_BEGINS_UNTOLD;
}

/**
 * `asks`, whose answer is kept for `forMs` while it holds the park and
 * asked afresh once it doesn't: each ask starts a program, and only an
 * answer that lets the park go has to be the moment's own.
 */
export function keptWhileHeld(
	asks: () => string | undefined,
	forMs: number,
	now: () => number = Date.now,
): () => string | undefined {
	let held: { at: number; why: string } | undefined;
	return () => {
		if (held !== undefined && now() - held.at < forMs) return held.why;
		const why = asks();
		held = why === undefined ? undefined : { at: now(), why };
		return why;
	};
}
