/**
 * Every presence this machine holds, read from the mesh's folder of
 * them. Apart from window-place.ts, which draws what a presence says
 * and so loads pi's terminal, so a reader that loads no pi, as the
 * judge of a hypha's tip is for the launcher's start (at-the-tip.ts),
 * lists who is present.
 */

import { join } from "node:path";
import { stateDir } from "../../../lib/internal/paths.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";

/** Every peer's presence on this machine, as the mesh last wrote it. */
export function presencesHere(): Presence[] {
	return createPresences(join(stateDir("mesh-workflow"), "presence")).all();
}
