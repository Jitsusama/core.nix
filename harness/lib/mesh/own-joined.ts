/**
 * Whether a window is joined to the hold a worker machine's session
 * runs in.
 *
 * A person reads a worker machine's session from a window joined to
 * its hold, and its node counts the joins that stand. Off a worker
 * machine the idle clock parks nothing in sight, since the person may
 * be reading it and would wait out its wake at their next key; this
 * is the same rule where the only sight there is a join. A session
 * asks `mycelium holds`, which answers a fenced session with its own
 * hold's record alone.
 */

import { isRecord } from "../internal/record.ts";
import { byName, type Runs } from "./node-wakes.ts";

/** What keeps a session a window is joined to awake. */
export const WINDOW_JOINED =
	"a window is joined to it, so its person may be reading it";

/**
 * {@link WINDOW_JOINED} where the session's own hold says a join
 * stands, and nothing otherwise: a node that doesn't answer, answers
 * for several holds or keeps no count says of no join, which leaves
 * the park to whatever else holds it.
 */
export function ownJoined(runs: Runs = byName): string | undefined {
	try {
		const ran = runs("mycelium", ["holds", "-o", "json"]);
		if (ran.status !== 0) return undefined;
		const lines = ran.stdout.split("\n").filter((line) => line.trim() !== "");
		if (lines.length !== 1) return undefined;
		const held: unknown = JSON.parse(lines[0] ?? "");
		const joined = isRecord(held) ? held.joined : undefined;
		return typeof joined === "number" && joined > 0 ? WINDOW_JOINED : undefined;
	} catch {
		// What its node printed is no record of a hold: no join is said.
		return undefined;
	}
}
