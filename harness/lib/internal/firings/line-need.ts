/**
 * The two counts of a line the person typed: whether it was judged,
 * and, where it asks beyond its session's mission, whether it went to
 * the mesh as a need (`extensions/line-needs-workflow`).
 *
 * Two mechanisms, since two things can stop without a word. The judge:
 * its condition holds at every line the person typed to a session
 * whose lines may be carried, and it fires where both models answered.
 * The need: its condition holds at every line judged to ask beyond,
 * and it fires where the mesh took the need. A line's holding names it
 * by the sha256 of its words, so a count of the lines the record keeps
 * (`lib/internal/session/own-lines.ts`) against the lines judged and
 * carried needs no session's log and keeps no word of his here.
 *
 * What judged a line says what came of it on the session's bus, and
 * the firings workflow keeps it: neither imports the other.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";
import type { Held } from "./kept.ts";

/** The judge's name in the machine's file. */
export const LINE_JUDGE = "line-judge";

/** The need's name in the machine's file. */
export const LINE_NEED = "line-need";

/** The channel a line's counts are said on. */
const LINE_COUNTED = "agentic-harness.pi/firings/line-counted";

/** Say a holding of either mechanism, for whatever keeps the count. */
export function sayLineCounted(bus: Pick<EventBus, "emit">, row: Held): void {
	bus.emit(LINE_COUNTED, row);
}

/** Hear each holding said of a line; returns a disposer. */
export function onLineCounted(
	bus: EventBus,
	listener: (row: Held) => void,
): () => void {
	return bus.on(LINE_COUNTED, (data) => {
		if (!isRecord(data)) return;
		const { at, mechanism, fired, session, why, ref } = data;
		if (mechanism !== LINE_JUDGE && mechanism !== LINE_NEED) return;
		if (typeof at !== "string" || typeof session !== "string") return;
		if (typeof fired !== "number") return;
		listener({
			at,
			mechanism,
			fired,
			session,
			...(typeof why === "string" && { why }),
			...(typeof ref === "string" && { ref }),
		});
	});
}
