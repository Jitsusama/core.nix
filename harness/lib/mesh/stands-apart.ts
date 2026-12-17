/**
 * Whether what listens at a socket stands apart from this account: a
 * listener none of the account's own commands can stand in for.
 *
 * A reader that asks a socket takes the answer as the node's word, and
 * checks nothing of who listens. Where the socket lies in a folder the
 * account can write, any command of that account can unlink it and
 * listen there itself. For most asks that is the account talking to
 * itself; for what the person bid of a post in their name it is a
 * session nobody is behind saying the person let a post go (our
 * security desk, 17 December, and the steward's term on it).
 *
 * No look at the listener itself settles it where the node runs as
 * the same account: its program is one the account can start on
 * records it wrote, and it can hold no key the account can't read.
 * So the one thing asked is whose the path is. A worker machine's
 * node runs as an account of its own and serves in a folder of its
 * own, which stands apart; a node at home serves in the person's own
 * runtime folder, which does not.
 */

import { lstatSync, realpathSync } from "node:fs";
import { dirname } from "node:path";

/** How a socket's path is read, and for which account. */
export interface PathReads {
	/** The number of the account that asks, where it has one. */
	readonly own: () => number | undefined;
	/** The path with every link on it followed. */
	readonly real: (path: string) => string;
	/** Whose `path` is and who may write it, a link read as itself. */
	readonly stat: (path: string) => {
		readonly uid: number;
		readonly mode: number;
	};
}

/**
 * This machine's own word: the process's account and its disk. An
 * object so a test, whose stand-in node listens in a folder of the
 * test's own account, can answer for that one path.
 */
export const MACHINE_PATHS: PathReads = {
	own: () => process.getuid?.(),
	real: realpathSync,
	stat: lstatSync,
};

/** Write for the group or for everyone, in a file's mode. */
const OTHERS_WRITE = 0o022;

/** The sticky bit: in such a folder nobody replaces another's entry. */
const STICKY = 0o1000;

/**
 * Whether the listener at `socket` stands apart from the account
 * that asks: the socket is another account's, and so is every
 * folder on the way to it, none of them written by its group or by
 * everyone unless sticky, with no link on the way. Not apart for
 * root, which can replace any file, where the account has no number
 * to tell it from another, and where any of it can't be read.
 */
export function standsApart(
	socket: string,
	reads: PathReads = MACHINE_PATHS,
): boolean {
	const own = reads.own();
	if (own === undefined || own === 0) return false;
	try {
		// A link on the way is somebody's to point elsewhere.
		if (reads.real(socket) !== socket) return false;
		if (reads.stat(socket).uid === own) return false;
		let folder = dirname(socket);
		for (;;) {
			const { uid, mode } = reads.stat(folder);
			if (uid === own) return false;
			if ((mode & OTHERS_WRITE) !== 0 && (mode & STICKY) === 0) return false;
			const above = dirname(folder);
			if (above === folder) return true;
			folder = above;
		}
	} catch {
		// What can't be read can't be shown to stand apart.
		return false;
	}
}
