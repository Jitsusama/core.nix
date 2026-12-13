/**
 * A quest's mission as a presence says it and as one is read back from
 * a presence's file. A README's mission is held to one line and its
 * bound by the quest's own reading (lib/internal/quest/fields/
 * mission.ts), which looks for no credential and lets a direction
 * mark, a zero-width or a tag character stand: enough for a quest's
 * own session, which quotes it. A presence is read by every peer and
 * carried by the node to other machines, so here its two texts are
 * held as every other text a presence says is: on one line as a
 * listing reads one (one-line.ts), a credential said as its kind.
 */

import {
	MISSION_MOST_BYTES,
	type Mission,
	type MissionEnd,
} from "../internal/quest/fields/mission.ts";
import { scrubSecrets } from "../internal/secrets/secrets.ts";
import { oneLine } from "./one-line.ts";

/**
 * One of a mission's texts as every peer may read it, or nothing where
 * it then says nothing or runs past the bound a node reads.
 */
function shown(text: string): string | undefined {
	const line = oneLine(scrubSecrets(oneLine(text)).text);
	return line === "" || Buffer.byteLength(line, "utf8") > MISSION_MOST_BYTES
		? undefined
		: line;
}

/** What ends a cell as every peer may read it, or nothing as above. */
function endShown(end: MissionEnd): MissionEnd | undefined {
	if ("standing" in end) return end;
	const when = shown(end.when);
	return when === undefined ? undefined : { when };
}

/**
 * A mission as a presence says it: the key left out, never null, where
 * there is none, and where a text of it would say nothing once held
 * as above, since a mission is said whole or not at all.
 */
export function missionKey(mission: Mission | undefined): {
	mission?: Mission;
} {
	if (mission === undefined) return {};
	const purpose = shown(mission.purpose);
	const end = endShown(mission.end);
	return purpose === undefined || end === undefined
		? {}
		: { mission: { ...mission, purpose, end } };
}
