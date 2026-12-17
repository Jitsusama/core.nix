/**
 * Opens one folder its owner closed to itself, for a shed that must
 * look through an ended hypha's scratch before it takes it.
 *
 * A killed test leaves fixtures of mode 0, and the account that made
 * them can then neither list nor remove what they hold. Its owner may
 * set a folder's mode whatever the mode is, so the folder is given its
 * owner's read, write and search back, that one folder and nothing
 * under it. The mode is set on the folder itself and never by its
 * path: a path is read again by each call, and a folder on the way to
 * it swapped for a link between two calls would lead the second to
 * another folder of the same account's.
 */

import {
	chmodSync,
	closeSync,
	constants,
	fstatSync,
	openSync,
	readlinkSync,
} from "node:fs";
import { join } from "node:path";
import { OPEN_FILES } from "./held-folder.ts";

/** The owner's read, write and search, without which a folder is closed to it. */
export const OWNER_ALL = 0o700;

/**
 * The flag Linux calls O_PATH, missing from node's own: what it opens
 * is named and never read, so a folder of mode 0 can be opened by it.
 */
const NAMED_UNREAD = 0o10000000;

/**
 * Gives the folder at `folder` back its owner's read, write and
 * search, and answers whether it did, never throwing. It is opened
 * without following a link, and its mode is set through that open
 * file, only where the open file's own path is `folder`, so no link on
 * the way led it elsewhere, and where the folder is `account`'s. Where
 * the system names no open files (`open`), as a Mac, nothing is opened.
 */
export function openedOwn(
	folder: string,
	account: number | undefined,
	open: string | null = OPEN_FILES,
): boolean {
	if (open === null) return false;
	let file: number;
	try {
		file = openSync(
			folder,
			NAMED_UNREAD | constants.O_NOFOLLOW | constants.O_DIRECTORY,
		);
	} catch {
		// A link, no folder, or nothing there: none of them is opened.
		return false;
	}
	try {
		const at = join(open, String(file));
		if (readlinkSync(at) !== folder) return false;
		const found = fstatSync(file);
		if (!found.isDirectory() || found.uid !== account) return false;
		chmodSync(at, (found.mode & 0o7777) | OWNER_ALL);
		return true;
	} catch {
		// Its mode couldn't be read or set: it stays as it was.
		return false;
	} finally {
		closeSync(file);
	}
}
