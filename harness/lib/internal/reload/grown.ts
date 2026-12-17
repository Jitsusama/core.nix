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
 * Only a process that has reloaded in place counts. One that never has
 * holds what its own conversation and work need, much of which a start
 * reads back, so a pi that is large from its start takes a lay by
 * reload between any two starts rather than start again at each.
 */

import type { SessionRef } from "../../core/session/index.ts";
import { reloadedInPlace } from "./rest.ts";

/**
 * The resident size past which a process that has reloaded in place
 * starts again at its next lay: half again what the young pi of that
 * read held, and under the smaller of the two old ones.
 */
export const GROWN_BYTES = 600 * 1024 * 1024;

/** What a process says of itself. */
export interface Image {
	/** Its resident size, in bytes. */
	readonly resident: number;
	/** Whether it has reloaded in place since it began. */
	readonly reloadedInPlace: boolean;
}

/** This process, as the session `ref` names knows it. */
export function imageNow(ref: SessionRef): Image {
	return {
		resident: process.memoryUsage.rss(),
		reloadedInPlace: reloadedInPlace(ref),
	};
}

/** Whether `image` has grown past the bound by reloading in place. */
export function grown(image: Image): boolean {
	return image.reloadedInPlace && image.resident > GROWN_BYTES;
}
