/**
 * A kind of file a folder's mirror keeps (folder-mirror.ts): which
 * files they are, how one is parsed, what already follows their folder
 * for every process, and what a reader may take for granted of how
 * they are written and of what their parse goes by.
 *
 * The last two are for a folder read as asked, the way a process with
 * one conversation reads it. A node vouches for a far session by
 * moving its presence file's time alone: on a laptop on 16 December
 * 130 of 333 such files had a new time inside 65 s and the bytes they
 * had, and each pi opened, read and digested every one to find that
 * out. On a copy of that laptop's load (393 presences, four in five
 * touched a minute) a resting pi allocated 97 MB over three of its
 * minute's looks with those reads and 66 MB without, and was busy
 * 1.08 s against 0.79 s. A kind whose writers only ever lay a file
 * whole says so, and one that is the very file it was is then
 * answered unread (stamped-read.ts).
 *
 * Known wrong: a file of such a kind written in place at the size it
 * had, by a writer that does not rename, reads as what it said before
 * until it is next laid whole.
 */

/** The files a mirror keeps, and how it parses one. */
export interface MirroredFiles<T> {
	/** The ending of a file the mirror keeps, such as `.json`. */
	readonly suffix: string;
	/**
	 * A path's file parsed on the thread, handed what it read as
	 * (reread.ts) and, by a folder read as asked, what `by` said at
	 * that ask; none unreadable.
	 */
	read(path: string, was?: T, by?: string): T | undefined;
	/** A path's file parsed off the thread, handed what `read` is; none when unreadable. */
	readOff(path: string, was?: T, by?: string): Promise<T | undefined>;
	/**
	 * Follow the folder `dir` through what already follows it once for
	 * every process, telling `events` each file; none when nothing does,
	 * and then none is asked again.
	 */
	feed?(dir: string, events: FeedEvents<T>): Feed | undefined;
	/**
	 * Whether every writer lays a file whole, by a rename, and none
	 * writes one in place: a folder read as asked then answers a file
	 * that is the one it was, at the size it was, with no read.
	 */
	readonly laidWhole?: boolean;
	/**
	 * What a parse goes by besides its file's text, in a few bytes, as
	 * one that scrubs goes by the credentials known. A folder read as
	 * asked asks it before it answers anything it kept, and where it
	 * says other than it did lets go all of it, so what a file reads as
	 * is never older than what its parse goes by. What it says is handed
	 * to each read of that ask, so a parse need not work it out again.
	 */
	by?(): string;
}

/** What a feed tells its mirror, as it hears it. */
export interface FeedEvents<T> {
	/** The file of this name holds this, first or changed; none when unreadable. */
	put(name: string, value: T | undefined): void;
	/** The file of this name is gone. */
	gone(name: string): void;
	/** Every file the folder held has been put: changes follow. */
	ready(): void;
	/** The feed ended, to be asked again later. */
	ended(): void;
}

/** A feed, to end once its mirror no longer wants it. */
export interface Feed {
	close(): void;
}
