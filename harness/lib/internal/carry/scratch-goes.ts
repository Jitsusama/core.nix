/**
 * What of a quest's scratch goes with a session that is carried, and
 * what stays, by the rules both machines hold to. Only what a record
 * says of it stands here yet; the rules come with what packs and
 * lays one.
 */

/** How much of a scratch one archive holds. */
export interface Bounds {
	/** The most an archive holds, in its own bytes. */
	readonly archiveBytes: number;
	/** The largest file that goes. */
	readonly fileBytes: number;
	/** The most entries, files and folders, an archive holds. */
	readonly entries: number;
}

/** A path of the scratch that stayed, a folder's ending `/`, and why. */
interface Stayed {
	readonly path: string;
	readonly why: string;
}

/** What stayed, as a record says it: the first named, the rest counted. */
export interface StayedSaid {
	readonly stayed: readonly Stayed[];
	readonly more?: number;
}
