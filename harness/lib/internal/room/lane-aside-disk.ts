/**
 * The room a disk has for the keep of a set-aside folder's git work.
 *
 * A keep is written beside what it keeps, on the same disk, so that
 * no folder's work leaves the machine and a keep costs no carry. That
 * makes the keep itself a thing that can fill the disk: a folder set
 * aside for holding much is kept as a second copy of what no remote
 * has. So a keep's file is written, and the keep left standing once
 * made, only while the disk it lies on would be under
 * {@link KEPT_UNDER} full with that file on it; past that the folder
 * stays aside unkept, said with how full the disk is, and a pass
 * after room is made keeps it. The disk is asked only where a file
 * is about to be written: a folder whose repositories hold nothing
 * to keep goes whatever the disk says, since its going is what
 * makes room. The figure is the disk owner's (18 December 2026): a
 * keep is small beside its folder, and between four fifths and nine
 * tenths full is where a folder's going is most wanted.
 *
 * How full is what `df` says: the blocks used against those used
 * and those the account may still write, which leaves out the
 * blocks a disk holds back for root.
 */

import { mkdirSync, statfsSync } from "node:fs";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";

/** How full the disk the keeps lie on may be for a keep to be made, or to stand once made. */
export const KEPT_UNDER = 0.9;

/** A disk as the system says it: its blocks, those free, those the account may write, and a block's bytes. */
export interface DiskSaid {
	readonly blocks: number;
	readonly bfree: number;
	readonly bavail: number;
	readonly bsize: number;
}

/**
 * Why the disk `place` lies on has no room for `more` bytes of a
 * keep now, or nothing. The place is made first, since a disk is
 * asked by a path on it. A disk that can't be asked has none.
 */
export function noRoomAt(
	place: string,
	more = 0,
	disk: (path: string) => DiskSaid = statfsSync,
): string | undefined {
	try {
		mkdirSync(place, { recursive: true });
		const { blocks, bfree, bavail, bsize } = disk(place);
		const used = blocks - bfree;
		const whole = used + bavail;
		const now = whole > 0 ? used / whole : 1;
		const then =
			whole > 0 && bsize > 0 ? (used + Math.ceil(more / bsize)) / whole : 1;
		if (then < KEPT_UNDER) return undefined;
		return `the disk ${place} lies on is ${Math.floor(now * 100)}% full${more > 0 ? `, ${Math.floor(then * 100)}% with the ${more} bytes a keep would write` : ""}, and a keep is made only under ${KEPT_UNDER * 100}%`;
	} catch (error) {
		return `how full the disk ${place} lies on is couldn't be asked (${oneLine(messageOf(error))})`;
	}
}
