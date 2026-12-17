/**
 * Whether a plain pi's process has grown past what a reload in place
 * gives back, so that it takes its next lay as a new process instead.
 *
 * A reload evaluates every extension again in the process it has, and
 * what the code before it held is not all given back. HUEZT2 read one
 * folder on one harness over the same minutes on 17 December 2026
 * [de2fe36e]: a pi begun that day held about 400 MB and rested at
 * 1.33% of a core, and two whose processes had taken a week of lays
 * held 782 and 987 MB and rested at 4.80 and 4.67%, since each heap
 * collection costs by what the process holds. Only a new process gives
 * that back, as a rollover's start does (lib/internal/session/park.ts).
 *
 * The measure is the process's own: its resident size, with whether it
 * has reloaded in place since it began. Not its age, since a start in
 * place keeps the pid and the time the process began, so neither says
 * when its image did. Resident size is one call to read, it is what
 * the cost was read against, and it is what a later read of the same
 * sessions shows. A count of reloads would cost as little, but the
 * pis of that read grew by 41 to 216 MB over the same seven hours of
 * lays, so a count says little of what is held.
 *
 * Only a process that has reloaded in place counts, and only one that
 * holds enough more than at the first lay it took. One that never
 * reloaded holds what its own conversation and work need, which a
 * start reads back: a pi large from its start would begin again past
 * the bound, and start again at every second lay with nothing given
 * back. So what a process holds at its first lay is kept with it, and
 * a start waits until it holds {@link GAIN_BYTES} more. A process that
 * had reloaded in place before any lay was read here, as each has that
 * this code first reached by a reload, has no such first lay, and the
 * bound alone decides it.
 */

import { type SessionRef, sessionCell } from "../../core/session/index.ts";
import { reloadedInPlace } from "./rest.ts";

/**
 * The resident size past which a process that has reloaded in place
 * starts again at its next lay: half again what the young pi of that
 * read held, and under the smaller of the two old ones.
 */
export const GROWN_BYTES = 600 * 1024 * 1024;

/**
 * How much more than at its first lay a process holds before a start
 * is worth its while: about what a hundredth of a core at rest cost
 * in that read.
 */
export const GAIN_BYTES = 128 * 1024 * 1024;

/** What a process says of itself at a lay. */
export interface Image {
	/** Its resident size, in bytes. */
	readonly resident: number;
	/** Whether it has reloaded in place since it began. */
	readonly reloadedInPlace: boolean;
	/** Its resident size at the first lay it took, where that was read. */
	readonly atFirstLay?: number;
}

/**
 * What a process held at the first lay it took, kept with the session
 * as its reloads are: on plain pi, with the process.
 */
const FIRST_LAY_CELL = "agentic-harness.reload.first-lay-held";

/**
 * This process at a lay, as the session `ref` names knows it, holding
 * `resident` bytes. Its first lay is noted as it is read, and only of
 * a process that hasn't reloaded in place: any later is no first.
 */
export function imageAtLay(
	ref: SessionRef,
	resident: number = process.memoryUsage.rss(),
): Image {
	const reloaded = reloadedInPlace(ref);
	const first = sessionCell<number>(FIRST_LAY_CELL, ref);
	const atFirstLay = first.get();
	if (!reloaded && atFirstLay === undefined) first.set(resident);
	return {
		resident,
		reloadedInPlace: reloaded,
		...(atFirstLay === undefined ? {} : { atFirstLay }),
	};
}

/**
 * Whether `image` has grown by reloading in place: past the bound,
 * and past what it held at its first lay by more than the gain.
 */
export function grown(image: Image): boolean {
	return (
		image.reloadedInPlace &&
		image.resident > GROWN_BYTES &&
		image.resident - (image.atFirstLay ?? 0) > GAIN_BYTES
	);
}
