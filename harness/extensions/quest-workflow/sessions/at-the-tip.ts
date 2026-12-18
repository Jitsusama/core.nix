/**
 * Who is live at a hypha's tip: the one judge every reader asks, the
 * verbs that refuse a second session there (one-at-the-tip.ts) and
 * the launcher's start, which is told who holds a hypha before it
 * opens anything (starts/held-start.ts).
 *
 * Only a session shown live counts: one its record reads live here
 * (session-liveness.ts), or a cell whose presence says it extends the
 * hypha and whose machine or node says it is there, running or parked
 * (lib/mesh/on-quest.ts). A presence outlives its session, so one
 * that says it ended, one whose process is gone and one that can't be
 * told count for nothing, as a record nothing can probe does: none of
 * them locks a hypha.
 *
 * A session that retracts holds the tip no longer, and says so in
 * both things read here. The hypha's list says it detached, so its
 * record there reads live no longer though its process runs. Its own
 * record is moved off the hypha (put-down.ts), and its presence says
 * the hypha that record names, so it says none from then on: here at
 * once, and on another machine once its node brings that presence.
 * Until 18 December 2026 a retract wrote neither, so a session that
 * had retracted said its hypha as before: five starts of one hypha
 * were refused in a day for a session that had let it go on a machine
 * about to stop. A session that still extends the hypha says so and
 * holds it.
 *
 * It loads no pi and none of the verbs, so a script the launcher
 * waits on reads a tip as a session does.
 */

import type { SessionView } from "../../../lib/internal/quest/sessions/session-liveness.ts";
import {
	asMachineSays,
	type LivenessAsked,
} from "../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { presencesHere } from "./presences-here.ts";

/**
 * A cell present on the mesh, as far as a tip is read from it: its
 * machine is said only of one on another machine, as its node brought it.
 */
export type PresentCell = Pick<Presence, "session" | "quest" | "machine">;

/**
 * The cells a tip is read from, among the presences this machine
 * holds: each that says it extends `hypha` and is surely there, as
 * the machine or its node says, and each that says another hypha or
 * none, which shows a session moved on. One that says `hypha` and has
 * ended, is gone or can't be told is left out. None where the
 * presences can't be read, which shows nobody live.
 */
export async function presentCells(
	hypha: string,
	everyone: () => readonly Presence[] = presencesHere,
	asked: LivenessAsked = asMachineSays(),
): Promise<readonly PresentCell[]> {
	try {
		const all = everyone();
		const here = all.filter((one) => one.quest === hypha && !one.ended);
		const sure = new Set<string>();
		if (here.length > 0) {
			const { present } = await asked.census(all);
			const there = new Set(present.map((one) => one.session));
			for (const one of here)
				if (there.has(one.session) && (await asked.liveness(one)) === "present")
					sure.add(one.session);
		}
		return all.filter((one) => one.quest !== hypha || sure.has(one.session));
	} catch {
		// An unreadable presence shows no cell live, so the hypha is not locked.
		return [];
	}
}

/**
 * The sessions live at `hypha`'s tip, by id, those its records name
 * first: each of `sessions` that reads live, and each cell `present`
 * that extends the hypha. A record that reads live counts for nothing
 * where its session's own presence says it extends another hypha or
 * none: it left, and the hypha's list was not written, or not yet
 * read. A live record with no presence at all still counts, since its
 * process runs.
 */
export function liveAtTip(
	hypha: string,
	sessions: readonly Pick<SessionView, "id" | "liveness">[],
	present: readonly PresentCell[],
): string[] {
	const left = new Set(
		present.filter((one) => one.quest !== hypha).map((one) => one.session),
	);
	return [
		...new Set([
			...sessions
				.filter((one) => one.liveness === "live" && !left.has(one.id))
				.map((one) => one.id),
			...present.filter((one) => one.quest === hypha).map((one) => one.session),
		]),
	];
}
