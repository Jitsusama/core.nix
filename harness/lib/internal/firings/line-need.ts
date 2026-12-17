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
 * by its sum keyed under the machine's secret (`line-ref.ts`), so a
 * count of the lines the record keeps
 * (`lib/internal/session/own-lines.ts`) against the lines judged and
 * carried needs no session's log, keeps no word of his here, and
 * tells a copy of the file nothing of what he typed.
 *
 * A third count is the node's word of a line: whether the machine's
 * node, asked, holds its mark as typed at a pi's own terminal
 * (`lib/mesh/typed-mark.ts`). Its condition holds at every line the
 * road asks the node of, and it fires where the node holds the line's
 * own mark; where it doesn't, the row says why. No notice is worded
 * for its silence: a machine whose node is from before marks would
 * raise one on every day until its node is replaced.
 *
 * A fourth is the node's word of a carried line: whether the message
 * a line typed on this machine came in may leave the machine
 * (`lib/mesh/may-leave.ts`). Its condition holds at every carried
 * line a session asks its node of before keeping it, and it fires
 * where the node says the message may leave; where it doesn't, the
 * line is kept by nothing and the row says why. No notice is worded
 * for its silence either: a line the node keeps home is the node
 * doing its work.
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

/** The node's word's name in the machine's file. */
export const LINE_MARK = "line-mark";

/** The node's word of a carried line's name in the machine's file. */
export const LINE_LEAVES = "line-leaves";

/** The mechanisms whose holdings are said here. */
const COUNTED: readonly string[] = [
	LINE_JUDGE,
	LINE_NEED,
	LINE_MARK,
	LINE_LEAVES,
];

/** The channel a line's counts are said on. */
const LINE_COUNTED = "agentic-harness.pi/firings/line-counted";

/**
 * Say a holding of either mechanism, for whatever keeps the count.
 * Resolves once every keeper that heard it has kept it, so a line's
 * road ends only when its count is written: a session's end waits on
 * the road, and a row said during that wait is not lost with the
 * process. With no keeper it resolves at once.
 */
export function sayLineCounted(
	bus: Pick<EventBus, "emit">,
	row: Held,
): Promise<void> {
	const keeping: Promise<void>[] = [];
	bus.emit(LINE_COUNTED, {
		...row,
		kept: (done: Promise<void>) => {
			keeping.push(done);
		},
	});
	return Promise.all(keeping).then(() => undefined);
}

/**
 * Hear each holding said of a line; returns a disposer. What the
 * listener returns is handed back to whoever said the row, to wait on.
 */
export function onLineCounted(
	bus: EventBus,
	listener: (row: Held) => Promise<void>,
): () => void {
	return bus.on(LINE_COUNTED, (data) => {
		if (!isRecord(data)) return;
		const { at, mechanism, fired, session, why, ref, kept } = data;
		if (typeof mechanism !== "string" || !COUNTED.includes(mechanism)) return;
		if (typeof at !== "string" || typeof session !== "string") return;
		if (typeof fired !== "number") return;
		const done = listener({
			at,
			mechanism,
			fired,
			session,
			...(typeof why === "string" && { why }),
			...(typeof ref === "string" && { ref }),
		});
		if (typeof kept === "function") kept(done);
	});
}
