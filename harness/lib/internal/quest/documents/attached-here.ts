/**
 * The attachments of a hypha this machine keeps, read from its folder.
 *
 * A session can't tell beforehand which machine keeps a hypha, and
 * `show` listed what a hypha attaches only where another machine kept
 * it: the same call, of a hypha whose files were at hand, was refused
 * with the folder to read instead, 5 times in 4 sessions on one
 * machine in a day (LEP5Y2's need, pain-eef193275d). So the list and
 * each file of it are read here in the shape a node answers them in
 * (far-attached.ts): a file by its path from the hypha's folder, with
 * its size.
 *
 * Nothing is reached through a link, as a node reaches nothing
 * through one. A file is said as text only where it is text and no
 * longer than {@link READ_MOST}; any other is left to be read as a
 * file, by its path.
 */

import {
	type Dirent,
	lstatSync,
	readdirSync,
	readFileSync,
	realpathSync,
} from "node:fs";
import { join } from "node:path";
import {
	ATTACHMENTS,
	type Attached,
	type AttachedFile,
	attachedName,
} from "./far-attached.ts";

/**
 * How many entries of the folder, and of every folder beneath it, are
 * looked at: as many as a node looks at for its list.
 */
export const LOOKED_MOST = 4_096;

/**
 * The longest file said as text, in bytes: ten times the size the
 * longest plans grow past, and short enough to read at once.
 */
export const READ_MOST = 4 * 1_024 * 1_024;

/** What a hypha's folder here attaches. */
export interface AttachedHere extends Attached {
	/** Whether entries lie past the {@link LOOKED_MOST} looked at. */
	readonly past: boolean;
}

/** The entries of `folder`, by name; none where it can't be read. */
function entriesOf(folder: string): Dirent[] {
	try {
		return readdirSync(folder, { withFileTypes: true }).sort((one, other) =>
			one.name < other.name ? -1 : 1,
		);
	} catch {
		// A folder that is gone or can't be opened attaches nothing.
		return [];
	}
}

/** How many bytes the file at `path` holds; none where it is gone. */
function bytesOf(path: string): number | undefined {
	try {
		return lstatSync(path).size;
	} catch {
		// It went since its folder was read: it is no file to list.
		return undefined;
	}
}

/**
 * The files under the `attachments` of the hypha kept in `folder`, at
 * any depth, each by its path from `folder` with its size, in order.
 * One whose path `show` couldn't be asked by is counted unnamed, and
 * no more than {@link LOOKED_MOST} entries are looked at.
 */
export function attachedHere(folder: string): AttachedHere {
	const files: AttachedFile[] = [];
	let unnamed = 0;
	let looked = 0;
	let past = false;
	const walk = (dir: string, under: string): void => {
		for (const entry of entriesOf(dir)) {
			if (looked === LOOKED_MOST) {
				past = true;
				return;
			}
			looked += 1;
			const name = `${under}/${entry.name}`;
			const path = join(dir, entry.name);
			if (entry.isDirectory()) walk(path, name);
			if (!entry.isFile()) continue;
			const bytes = bytesOf(path);
			if (bytes === undefined) continue;
			if (attachedName(name) === undefined) unnamed += 1;
			else files.push({ name, bytes });
		}
	};
	walk(join(folder, ATTACHMENTS), ATTACHMENTS);
	return { files, unnamed, past };
}

/** One attachment as it was read here. */
export type AttachmentHere =
	| { readonly text: string }
	/** No file, or one reached only through a link. */
	| { readonly none: true }
	/** A file that is not said: too long, or no text. */
	| { readonly unsaid: "long" | "not text"; readonly bytes: number };

/** The path `path` comes to with every link in it followed, or none. */
function real(path: string): string | undefined {
	try {
		return realpathSync(path);
	} catch {
		// Nothing is there to follow.
		return undefined;
	}
}

/**
 * The attachment `name` of the hypha kept in `folder`, where `name` is
 * one {@link attachedName} takes: its text, that there is no such
 * file, or why it is not said.
 */
export function attachmentHere(folder: string, name: string): AttachmentHere {
	const top = real(folder);
	const path = top === undefined ? undefined : join(top, name);
	if (path === undefined || real(path) !== path) return { none: true };
	let read: Buffer;
	try {
		const found = lstatSync(path);
		if (!found.isFile()) return { none: true };
		if (found.size > READ_MOST) return { unsaid: "long", bytes: found.size };
		read = readFileSync(path);
	} catch {
		// It went since it was looked for.
		return { none: true };
	}
	if (read.includes(0)) return { unsaid: "not text", bytes: read.length };
	try {
		return { text: new TextDecoder("utf-8", { fatal: true }).decode(read) };
	} catch {
		// Bytes that are no UTF-8 are no text to say.
		return { unsaid: "not text", bytes: read.length };
	}
}
