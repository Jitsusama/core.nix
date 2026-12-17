/**
 * What holds its person's own Park of a session on a worker machine,
 * beyond what holds any park.
 *
 * Their Park is their choice at the moment they make it, and no choice
 * of theirs is to lose the session. Its holder starts a wake as it
 * starts one made again, by the conversation's id in the folder the
 * hold was begun in, and pi stops at its own question of whether to
 * fork a conversation it finds among another folder's, at a terminal
 * nobody is at: the session they parked wakes and never answers (one
 * sat deaf so for 32 minutes on 16 December). So their Park is held
 * to the one proof a start made again is held to
 * (lib/internal/reload/begins-held.ts), the folder its hold was begun
 * in among what vouches for it, and where nothing vouches it parks
 * nothing and says what they can do instead.
 *
 * Not held to the rest of what holds the idle clock's park
 * (lib/internal/session/worker-clock.ts): a flag a wake drops and a
 * tree moved off its branch change what comes back, not whether
 * anything answers, and are theirs to weigh as they press.
 */

import {
	type Begun,
	beginsElsewhere,
	begunApart,
} from "../../lib/internal/reload/begins-held.ts";
import { launcherFile } from "../../lib/internal/reload/launcher-says.ts";

/**
 * What a refused Park says where its node named no folder, or the
 * session runs in another than both: in its person's words, who reads
 * it at the press, so not the clock's (session/worker-clock.ts).
 */
export const WAKES_UNTOLD =
	"nothing says it would wake in the folder its conversation was made in, and one that wakes elsewhere stops at a question nobody answers";

/**
 * What becomes of a session their Park was refused for, and what they
 * can do. A refused Park is not kept and tried again, so it says to
 * press again and promises no park by itself.
 */
export const PARK_AGAIN =
	"It stays awake and nothing is lost. Park it again once it has moved to a newer cloud machine";

/**
 * Why its person's Park of `seat` would lose it, with what they can do
 * instead, or nothing where its wake is vouched to begin in the folder
 * its conversation was made in. Read from what the seat was started
 * with and what its node said as it started, starting no program.
 * What its launcher says is read now, from the file at `saysAt` or,
 * where none is laid, from `env`.
 */
export function parkAstray(
	seat: Begun,
	env: NodeJS.ProcessEnv = process.env,
	saysAt: string = launcherFile(),
): string | undefined {
	if (beginsElsewhere(seat, env, saysAt) === undefined) return undefined;
	const apart = begunApart(seat);
	const why =
		apart === undefined
			? WAKES_UNTOLD
			: `it would wake in ${apart}, not the folder its conversation was made in, and stop at a question nobody answers`;
	return `${why}. ${PARK_AGAIN}`;
}
