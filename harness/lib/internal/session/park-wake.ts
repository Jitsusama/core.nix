/**
 * The wake a parking session names in its marker, and whether its
 * room's node keeps its hold: asked by the session's own pi as it
 * watches for its park (extensions/park-workflow/watch.ts), and by a
 * carry's landing that parks a session it laid with no pi started
 * (../carry/parked-lands.ts), so the two name one the same way.
 */

import { heldDirectly, WAKE_ENV } from "./park.ts";

/**
 * Whether its room's node keeps the hold the process `pid` runs in:
 * its node names what a wake starts and marks the hold parked when
 * asked (lib/mesh/own-hold.ts). So for one `seated` on a room, unless
 * a holder named a wake file and runs this very process itself. A
 * room's hold names one too, and runs its seat through the room's
 * fence program, in a pid space of its own, where the holder's record
 * can never name it and may not be readable: on 7 December no seat on
 * a proof room could park for that.
 */
export function keptByNode(
	env: NodeJS.ProcessEnv,
	pid: number,
	seated: boolean,
): boolean {
	const wake = env[WAKE_ENV];
	return seated && !(wake && heldDirectly(wake, pid));
}

/**
 * The wake file the process `pid` names in its park's marker: the one
 * its holder said, or none where its room's node keeps its hold, since
 * the wake file a room's hold names is not the session's to write or
 * to name, or where no holder said one.
 */
export function wakeNamed(
	env: NodeJS.ProcessEnv,
	pid: number,
	seated: boolean,
): string {
	return keptByNode(env, pid, seated) ? "" : (env[WAKE_ENV] ?? "");
}
