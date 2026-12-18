/**
 * One read as asked a folder, for every reader of a kind's files there
 * in the process.
 *
 * A folder read as asked (`folderRead`, folder-mirror.ts) keeps each
 * file's parse while the file is the one it was read from, and what it
 * keeps was its maker's alone. Most readers of the mesh's presence are
 * made where one is wanted and let go, so each parsed every file for
 * itself: on 18 December a session started on a cloud machine holding
 * 522 presences parsed them three times before its first answer, 146,
 * 167 and 111 ms of its thread, for the mesh's own reader, the one that
 * asks what the realm's machines run and the one that names who is on a
 * hypha as each prompt is built.
 *
 * So a kind's readers ask here for their folder's read, made on the
 * first ask and kept for the life of the module, as a host's mirrors
 * are (`folderMirrors`). Each file is still stat'd at each ask, so what
 * a reader is answered is what it would have read for itself; only the
 * parse is shared. The folders are few, one a realm, so none is let go.
 */

import { type FolderMirror, folderRead } from "./folder-mirror.ts";
import type { MirroredFiles } from "./mirrored-files.ts";

/** The one read as asked of each folder of `kind`'s files, by its path. */
export function folderReads<T>(
	kind: MirroredFiles<T>,
): (dir: string) => FolderMirror<T> {
	const reads = new Map<string, FolderMirror<T>>();
	return (dir) => {
		let read = reads.get(dir);
		if (read === undefined) {
			read = folderRead(dir, kind);
			reads.set(dir, read);
		}
		return read;
	};
}
