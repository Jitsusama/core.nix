/**
 * A session's last telling that its work has outgrown one cell, said
 * on the bus so its presence can hold it.
 *
 * The harness tells a session the signs in the answer to a `standing`
 * call and keeps each telling on its own machine (lib/mesh/outgrown.ts).
 * A cell that session then starts makes its hypha on whatever machine
 * its node chose, where that record is not. A presence crosses every
 * link whole, so the mesh keeps the last telling's time and signs in
 * the session's own presence, where the started session's harness
 * reads it as it makes its hypha
 * (extensions/quest-workflow/sessions/split-at-birth.ts).
 *
 * Whoever tells the session says it here and names the session, as a
 * footer is said (footer.ts): a mesh that hears one takes it only for
 * the session it speaks for. It carries a time and the signs' names,
 * never a count or a word the session read.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";

/** Said on the bus each time a session is told the signs. */
const SESSION_OUTGROWN_TOLD = "session:outgrown-told:v1";

/** One telling, as the bus carries it: whose it is, when, and by which signs. */
export interface OutgrownTold {
	readonly session: string;
	/** When it was told: a UTC ISO time, as its record's line holds it. */
	readonly toldAt: string;
	/** The signs that held, by name. */
	readonly signs: readonly string[];
}

/** Say that `told.session` was told the signs. */
export function sayOutgrownTold(
	bus: Pick<EventBus, "emit"> | undefined,
	told: OutgrownTold,
): void {
	try {
		bus?.emit(SESSION_OUTGROWN_TOLD, told);
	} catch {
		// A bus nobody can say on, after a reload: the machine's record
		// and the session's log hold the telling all the same.
	}
}

/** Hear each telling as it is said. Returns a disposer. */
export function onOutgrownTold(
	bus: EventBus,
	listener: (told: OutgrownTold) => void,
): () => void {
	return bus.on(SESSION_OUTGROWN_TOLD, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		const { toldAt, signs } = data;
		if (typeof toldAt !== "string" || !Array.isArray(signs)) return;
		listener({
			session: data.session,
			toldAt,
			signs: signs.filter((sign) => typeof sign === "string"),
		});
	});
}
