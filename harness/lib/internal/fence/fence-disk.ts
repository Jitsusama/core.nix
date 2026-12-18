/**
 * The disk as the fence reads it: what a path is, what a folder holds
 * and where a link ends. The fence's arguments are worked out from it,
 * and a test hands in a disk of its own.
 */

import {
	lstatSync,
	opendirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	statSync,
} from "node:fs";
import { questLockFolder } from "../quest/lock-folder.ts";

/** What the fence needs to know of the disk: what a path is, and what a folder holds. */
export interface Disk {
	kind(path: string): "folder" | "file" | "link" | undefined;
	entries(folder: string): readonly string[];
	/**
	 * The entries of a folder that are folders themselves, never a link to
	 * one, as the folder's own listing says them where it can: a walk of
	 * many folders then asks nothing of each file it passes. Where a disk
	 * has none, a walk asks each entry's kind instead.
	 */
	folders?(folder: string): readonly string[];
	/**
	 * Which folder `folder` is and when an entry of it last came, went or
	 * was renamed, as one mark (its device, inode and change time, which
	 * no command can set back), and whether that was long enough ago
	 * that a later change must show a later time: a walk keeps what it
	 * read of a settled folder, and reads it again only once its mark
	 * moves. Nothing for what is no folder, and on a disk that has none
	 * a walk keeps nothing.
	 */
	changed?(
		folder: string,
	): { readonly mark: string; readonly settled: boolean } | undefined;
	/** Where a path ends once its links are followed, if it ends anywhere. */
	real?(path: string): string | undefined;
	/**
	 * The machine's mount table as Linux writes it, a line a mount, which
	 * a folder's other names are read from (`fence-home-names.ts`).
	 * Nothing on a machine that has no such table, as a Mac has none.
	 */
	mounts?(): string | undefined;
	/**
	 * Which file or folder `path` is, as one mark (its device and inode),
	 * the same by every name the path has; nothing where it isn't there.
	 */
	identity?(path: string): string | undefined;
	/**
	 * The quest lock folder in a login's runtime folder, judged as every
	 * writer outside judges it, and whether it may be bound: undefined
	 * where there is none, so writers outside lock in `.writing` too.
	 */
	questLocks?(
		runtimeDir: string,
	): { readonly folder: string; readonly ours: boolean } | undefined;
}

/**
 * How long ago a folder must have changed for its mark to be kept by:
 * two seconds, far past the tick a kernel stamps a change with, so two
 * changes never share the time a kept read was made at.
 */
const SETTLED_MS = 2000;

/** How many entries a listing read as it goes asks the disk for at a time. */
const LISTED_AT_ONCE = 1024;

/** Where Linux says what this process has mounted, a line a mount. */
const MOUNT_TABLE = "/proc/self/mountinfo";

/** The disk as it is. */
export const DISK: Disk = {
	kind(path) {
		try {
			// Asked without a throw for a path not there, which a walk asks of
			// most folders it passes, at a fraction of a throw's cost.
			const stat = lstatSync(path, { throwIfNoEntry: false });
			if (!stat) return undefined;
			if (stat.isSymbolicLink()) return "link";
			return stat.isDirectory() ? "folder" : "file";
		} catch {
			// Past a file or a folder that can't be searched, so nothing to bind.
			return undefined;
		}
	},
	entries(folder) {
		try {
			return readdirSync(folder);
		} catch {
			// No folder to read, so nothing in it to bind.
			return [];
		}
	},
	folders(folder) {
		const found: string[] = [];
		try {
			// Read as it goes, keeping only the folders: listed whole, a
			// folder of a million files is a million entries held at once,
			// and takes twice as long.
			const listing = opendirSync(folder, { bufferSize: LISTED_AT_ONCE });
			try {
				for (
					let entry = listing.readSync();
					entry !== null;
					entry = listing.readSync()
				) {
					if (entry.isDirectory()) found.push(entry.name);
				}
			} finally {
				listing.closeSync();
			}
		} catch {
			// No folder to read, or one that stopped listing: what was
			// found stands, and the rest holds no folder to walk.
		}
		return found;
	},
	changed(folder) {
		try {
			const stat = lstatSync(folder, { throwIfNoEntry: false });
			if (!stat?.isDirectory()) return undefined;
			return {
				mark: `${stat.dev}:${stat.ino}:${stat.ctimeMs}`,
				settled: Date.now() - stat.ctimeMs > SETTLED_MS,
			};
		} catch {
			// A folder that can't be looked at has no mark to keep a read by.
			return undefined;
		}
	},
	real(path) {
		try {
			return realpathSync(path);
		} catch {
			// A link to nothing: there is no file to bind over.
			return undefined;
		}
	},
	mounts() {
		try {
			return readFileSync(MOUNT_TABLE, "utf8");
		} catch {
			// No table here, as on a Mac, so no folder has another name by it.
			return undefined;
		}
	},
	identity(path) {
		try {
			const stat = statSync(path, { throwIfNoEntry: false });
			return stat && `${stat.dev}:${stat.ino}`;
		} catch {
			// Past a folder that can't be searched, so no file to tell apart.
			return undefined;
		}
	},
	questLocks(runtimeDir) {
		const { folder, stands } = questLockFolder(runtimeDir);
		return stands === "absent"
			? undefined
			: { folder, ours: stands === "ours" };
	},
};
