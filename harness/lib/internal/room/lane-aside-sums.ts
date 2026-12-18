/**
 * The sums a keep's files are read back by: one file by its own, and
 * a folder of files copied as they lay by one sum over them all.
 *
 * A keep says of each file it wrote the sha256 and bytes read back
 * from the disk after the write was flushed to it, so a pass that
 * finds the keep again can tell the file from one cut short or
 * written over. A folder is kept the same way: every file in it by
 * its sum, every link by where it leads and every folder by its
 * name, as lines in one order under one sum, taken of the copy and
 * held to the same sum of what was copied.
 *
 * The folder kept so is the one a history guard moves never-added
 * files into before a forced clean removes them
 * (`extensions/history-guardian/aside.sh`): it lies in the
 * repository's git folder, where no status of the repository reads
 * it, so no patch of its changes holds those files.
 */

import { createHash } from "node:crypto";
import {
	closeSync,
	cpSync,
	fsyncSync,
	lstatSync,
	openSync,
	readdirSync,
	readlinkSync,
	readSync,
} from "node:fs";
import { join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { removeTree } from "../files/remove-tree.ts";

/**
 * Removes the folder at `path` that a keep wrote, a folder in it
 * that lets nothing be written included, since files moved aside are
 * copied with the modes they lay with. Answers why it was left, or
 * nothing once it is gone. It never throws.
 */
export function keepTidied(path: string): string | undefined {
	try {
		removeTree(path, undefined, { evenReadOnly: true });
		return undefined;
	} catch (error) {
		return messageOf(error);
	}
}

/**
 * The bytes the files under the folder `root` hold, by their sizes
 * as they lie, no file opened: what a keep of them would write,
 * asked before anything is. It throws where `root` is no real
 * folder or a folder under it can't be listed.
 */
export function folderBytes(root: string): number {
	if (!lstatSync(root).isDirectory()) {
		throw new Error(`${root} is no real folder`);
	}
	let bytes = 0;
	const ahead = [root];
	for (let at = ahead.pop(); at !== undefined; at = ahead.pop()) {
		for (const entry of readdirSync(at, { withFileTypes: true })) {
			const lies = join(at, entry.name);
			if (entry.isDirectory()) ahead.push(lies);
			else if (entry.isFile()) bytes += lstatSync(lies).size;
		}
	}
	return bytes;
}

/** A file of a keep, by its name there, its sum and its bytes. */
export interface KeptFile {
	readonly file: string;
	readonly sha256: string;
	readonly bytes: number;
}

/** A folder of a keep, by its name there, the files it holds and one sum over all of it. */
export interface KeptFolder {
	readonly folder: string;
	readonly files: number;
	readonly bytes: number;
	readonly sha256: string;
}

/** The sum and bytes of the file `name` in `into`, read back from the disk and flushed to it. */
export function keptFile(into: string, name: string): KeptFile {
	const hash = createHash("sha256");
	const part = Buffer.alloc(1024 * 1024);
	const fd = openSync(join(into, name), "r");
	let bytes = 0;
	try {
		fsyncSync(fd);
		for (let read = readSync(fd, part); read > 0; read = readSync(fd, part)) {
			hash.update(part.subarray(0, read));
			bytes += read;
		}
	} finally {
		closeSync(fd);
	}
	return { file: name, sha256: hash.digest("hex"), bytes };
}

/** Why the file `kept` names in `at` is not the one its keep wrote, or nothing. */
export function fileUnlike(at: string, kept: KeptFile): string | undefined {
	try {
		const now = keptFile(at, kept.file);
		return now.sha256 === kept.sha256 && now.bytes === kept.bytes
			? undefined
			: `${join(at, kept.file)} is no longer the ${kept.bytes} bytes its keep wrote`;
	} catch (error) {
		return `${join(at, kept.file)} doesn't read back (${oneLine(String(error))})`;
	}
}

/** What a folder holds, as one sum over it. */
interface Summed {
	readonly files: number;
	readonly bytes: number;
	readonly links: number;
	readonly sha256: string;
}

/**
 * Everything under the folder `root` as one sum: each file by its
 * path and its own sum, each link by its path and where it leads,
 * each folder by its path, in one order. It throws where an entry
 * can't be read or is none of the three.
 */
function summed(root: string): Summed {
	const lines: string[] = [];
	let files = 0;
	let bytes = 0;
	let links = 0;
	const ahead = [""];
	for (let rel = ahead.pop(); rel !== undefined; rel = ahead.pop()) {
		for (const entry of readdirSync(join(root, rel), { withFileTypes: true })) {
			const at = join(rel, entry.name);
			if (entry.isSymbolicLink()) {
				links += 1;
				lines.push(`link ${at}\0${readlinkSync(join(root, at))}`);
			} else if (entry.isDirectory()) {
				ahead.push(at);
				lines.push(`folder ${at}`);
			} else if (entry.isFile()) {
				const one = keptFile(root, at);
				files += 1;
				bytes += one.bytes;
				lines.push(`file ${at}\0${one.sha256}`);
			} else {
				throw new Error(`${join(root, at)} is no file, folder or link`);
			}
		}
	}
	return {
		files,
		bytes,
		links,
		sha256: createHash("sha256").update(lines.sort().join("\n")).digest("hex"),
	};
}

/**
 * Copies the folder `from` as it lies, its links as links, to `name`
 * in `into`, and reads the copy back by its sum. Answers the copy,
 * nothing where the folder holds no file and no link, or why it
 * couldn't be kept whole: a folder holding more than `most` bytes,
 * or more than `room` says the disk has room for, an entry that is
 * no file, folder or link, or a copy whose sum is not the folder's.
 * A `from` that is itself a link is refused by its caller, which
 * asks {@link folderBytes} of it first: a copy would keep the link,
 * and the sum would be of what it leads to. It never throws.
 */
export function folderKept(
	from: string,
	into: string,
	name: string,
	most: number,
	room?: (more: number) => string | undefined,
): KeptFolder | undefined | { readonly why: string } {
	try {
		const lay = summed(from);
		if (lay.files === 0 && lay.links === 0) return undefined;
		if (lay.bytes > most) {
			return {
				why: `${from} holds ${lay.bytes} bytes, more than the ${most} a keep takes of files moved aside`,
			};
		}
		const full = room?.(lay.bytes);
		if (full !== undefined) return { why: full };
		cpSync(from, join(into, name), {
			recursive: true,
			verbatimSymlinks: true,
			preserveTimestamps: true,
			errorOnExist: true,
			force: false,
		});
		const copied = summed(join(into, name));
		if (copied.sha256 !== lay.sha256) {
			return { why: `the copy of ${from} doesn't read back as it lay` };
		}
		return {
			folder: name,
			files: copied.files,
			bytes: copied.bytes,
			sha256: copied.sha256,
		};
	} catch (error) {
		return {
			why: `${from} couldn't be copied whole (${oneLine(messageOf(error))})`,
		};
	}
}

/** Why the folder `kept` names in `at` is not the one its keep wrote, or nothing. */
export function folderUnlike(at: string, kept: KeptFolder): string | undefined {
	try {
		return summed(join(at, kept.folder)).sha256 === kept.sha256
			? undefined
			: `${join(at, kept.folder)} is no longer what its keep wrote`;
	} catch (error) {
		return `${join(at, kept.folder)} doesn't read back (${oneLine(String(error))})`;
	}
}
