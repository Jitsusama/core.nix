/**
 * Whether a window is joined to the hold a worker machine's session
 * runs in.
 *
 * A person reads a worker machine's session from a window joined to
 * its hold, and its holder counts the joins that stand. Off a worker
 * machine the idle clock parks nothing in sight, since the person may
 * be reading it and would wait out its wake at their next key; this
 * is the same rule where the only sight there is a join.
 *
 * A session asks `mycelium holds`, which on a worker machine prints
 * the record of the hold the asker runs in first, as its node answers
 * it, and after it any hold the session's own account holds. Where the
 * node gave no such record the command says so aside and the first
 * line is another hold's, so nothing is read of it. A holder from
 * before the count says none, which mycelium reads as not known and
 * never as nobody; so does this, and a session nothing is known of
 * stays awake, as one on a node that says no build does.
 */

import { isRecord } from "../internal/record.ts";
import { byName, type Runs } from "../internal/reload/begins-asked.ts";
import { nodesMycelium } from "./nodes-program.ts";

/** What keeps a session a window is joined to awake. */
export const WINDOW_JOINED =
	"a window is joined to it, so its person may be reading it";

/** What keeps a session awake whose joins its node didn't say. */
export const JOINS_UNSAID =
	"its node doesn't say whether a window is joined to it, and one its person may be reading stays awake";

/** What `mycelium holds` says aside where its node gave no own hold. */
const OWN_UNREAD = "wasn't read of its node";

/**
 * {@link WINDOW_JOINED} where the session's own hold says a join
 * stands, {@link JOINS_UNSAID} where nothing says how many do, and
 * nothing where it says none does.
 */
export function ownJoined(runs: Runs = byName): string | undefined {
	try {
		const ran = runs(nodesMycelium(), ["holds", "-o", "json"]);
		if (ran.failed !== undefined) return JOINS_UNSAID;
		if ((ran.stderr ?? "").includes(OWN_UNREAD)) return JOINS_UNSAID;
		const own = ran.stdout.split("\n").find((line) => line.trim() !== "");
		const held: unknown = JSON.parse(own ?? "");
		const joined = isRecord(held) ? held.joined : undefined;
		if (typeof joined !== "number") return JOINS_UNSAID;
		return joined > 0 ? WINDOW_JOINED : undefined;
	} catch {
		// What its node printed is no record of a hold, or nothing ran.
		return JOINS_UNSAID;
	}
}
