/**
 * Lays the archive of a carried scratch into the quest's scratch
 * where its session lands, and says what was laid and what stayed.
 * Nothing is laid yet: the cases that hold it to what it is to do
 * stand first.
 */

import type { Handover } from "./handover.ts";
import type { Bounds, StayedSaid } from "./scratch-goes.ts";

/** What an arrival records of its scratch: what was laid, what stayed. */
export interface ScratchLaid extends StayedSaid {
	/** Whether the archive was read to its end and laid. */
	readonly laid: boolean;
	/** How many files stand as they came, and their bytes. */
	readonly files: number;
	readonly bytes: number;
}

/** What laying an archive needs. */
export interface Laying {
	/** The archive, beside the done file that names it. */
	readonly archive: string;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** The bounds it is held to; a test names smaller. */
	readonly bounds?: Bounds;
}

/** The name of the archive `handover` says its scratch came in. */
export function archiveNamedIn(_handover: Handover): string | undefined {
	return undefined;
}

/** What an arrival says on its own streams of `laid`. */
export function laidSaid(_laid: ScratchLaid): string | undefined {
	return undefined;
}

/** Lays the archive into the scratch. */
export function layScratch(_laying: Laying): ScratchLaid {
	return { laid: false, files: 0, bytes: 0, stayed: [] };
}
