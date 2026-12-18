/**
 * What of one part of a scratch stands where it was laid, counted
 * outside the fence, and the same count made of the part itself on
 * the machine it left.
 *
 * A scratch past one archive leaves in parts, and the machine it
 * left keeps those parts after the landing took its own: the word a
 * landing says of them (scratch-parts-taken.ts) is one a fenced
 * command of the hypha can write, so it lets the files go there and
 * never the parts, which are then the last copy. What lets a part go
 * is a count made on the landing by a run in no fence, which its
 * node hands on by its own road: for each part, how many of the
 * entries it held stand in the scratch, the bytes of the files among
 * them, and one SHA-256 over a line for each. The machine left makes
 * the same count from the headers of its own part, and the part goes
 * only where the two are equal: every entry the part holds then
 * stands on the landing as the kind it was, a file with the bytes it
 * had.
 *
 * A line is a file's `path NUL file NUL size LF` or a folder's
 * `path NUL folder LF`. A folder's has no size, since what a disk
 * says a folder holds differs between filesystems, and a part holds
 * nothing but plain files and folders (scratch-tar.ts). The lines
 * are sorted as bytes, by no locale, so two machines agree.
 *
 * The run on the landing reads no part: each is gone by then. It
 * reads the list of paths the laying wrote as it laid that part
 * ({@link keepPaths}), in the scratch beside its arrivals' records,
 * where a laying in the agent fence can write. A fenced command can
 * write that list too, which buys it nothing: the run looks at each
 * path itself, and the machine left holds the count against its own
 * part, never against a list.
 *
 * What it doesn't show: that a file's bytes are the part's. A file
 * of the same size and other bytes counts the same, which only a
 * command in the fence that means to makes, and that one can empty
 * the landing's scratch a moment later anyway. A laying that failed
 * part way, the case that loses work with no ill will, is caught.
 */

import { createHash } from "node:crypto";
import { lstatSync, readSync } from "node:fs";
import { basename, join } from "node:path";
import { isRecord } from "../record.ts";
import { readWithArrivals, writeWithArrivals } from "./arrival-record.ts";
import { WRITTEN_AT } from "./beside-record.ts";
import { PARTS_MOST } from "./scratch-parts.ts";
import { BLOCK, paddingAfter, readHeader } from "./scratch-tar.ts";

/** A SHA-256 as a record writes one. */
const SUM = /^[0-9a-f]{64}$/;

/** A part's name as a carry writes one, which names no folder. */
const PART_FILE = /^[A-Za-z0-9_][A-Za-z0-9._-]*\.scratch\.[1-9][0-9]*\.tar$/;

/** The most bytes a part's list of paths is written with and read to. */
const PATHS_MOST = 16 * 1024 * 1024;

/** One entry a part holds, as it is counted: where, which kind, how large. */
export interface Entry {
	/** Where it lies in the scratch, by slashes. */
	readonly path: string;
	readonly folder: boolean;
	/** A file's bytes; none for a folder. */
	readonly size: number;
}

/** What was counted of one part. */
export interface PartCounted {
	/** The part's name, as its done file says it. */
	readonly file: string;
	/** How many of its entries were counted. */
	readonly entries: number;
	/** The bytes of the files among them. */
	readonly bytes: number;
	/** The SHA-256 over their lines, sorted as bytes. */
	readonly sha256: string;
}

/** What a landing's node hands of the parts of one carry. */
export interface Counted {
	/** The carry's name, as its done file says it. */
	readonly carry: string;
	readonly parts: readonly PartCounted[];
}

/** The line `entry` is counted as. */
function lineOf(entry: Entry): Buffer {
	const { path, folder, size } = entry;
	return Buffer.from(
		folder ? `${path}\u0000folder\n` : `${path}\u0000file\u0000${size}\n`,
	);
}

/**
 * `entries` of the part named `file` as one count: how many, the
 * bytes of the files among them, and the SHA-256 over their lines
 * sorted as bytes.
 */
export function countedOf(
	file: string,
	entries: readonly Entry[],
): PartCounted {
	const sum = createHash("sha256");
	for (const line of entries.map(lineOf).sort(Buffer.compare)) sum.update(line);
	return {
		file,
		entries: entries.length,
		bytes: entries.reduce(
			(all, { folder, size }) => all + (folder ? 0 : size),
			0,
		),
		sha256: sum.digest("hex"),
	};
}

/** Whether `one` and `other` count the same of the same part. */
export function sameCount(one: PartCounted, other: PartCounted): boolean {
	return (
		one.file === other.file &&
		one.entries === other.entries &&
		one.bytes === other.bytes &&
		one.sha256 === other.sha256
	);
}

const counts = (said: unknown): said is number =>
	typeof said === "number" && Number.isSafeInteger(said) && said >= 0;

/** `said` as the count of one part, or nothing where it reads as none. */
function partIn(said: unknown): PartCounted | undefined {
	if (!isRecord(said)) return undefined;
	const { file, entries, bytes, sha256 } = said;
	if (typeof file !== "string" || !PART_FILE.test(file)) return undefined;
	if (!counts(entries) || !counts(bytes)) return undefined;
	if (typeof sha256 !== "string" || !SUM.test(sha256)) return undefined;
	return { file, entries, bytes, sha256 };
}

/**
 * `said` as what a landing's node hands of a carry's parts, or
 * nothing where it reads as none: its carry's name as a done file
 * writes one, and no more parts than a carry packs, each named once.
 */
export function countedIn(said: unknown): Counted | undefined {
	if (!isRecord(said)) return undefined;
	const { carry, parts } = said;
	if (typeof carry !== "string" || !WRITTEN_AT.test(carry)) return undefined;
	if (!Array.isArray(parts) || parts.length > PARTS_MOST) return undefined;
	const read = parts.map(partIn);
	const names = new Set(read.map((part) => part?.file));
	if (read.includes(undefined) || names.size !== read.length) return undefined;
	return { carry, parts: read as PartCounted[] };
}

/**
 * The entries the part held open as `fd`, `size` bytes, names in its
 * headers, in their order and no more than `most` of them; nothing
 * where it doesn't read to its end as a carry packs one. It reads no
 * file's bytes.
 */
export function entriesIn(
	fd: number,
	size: number,
	most: number,
): Entry[] | undefined {
	const entries: Entry[] = [];
	for (let at = 0; ; ) {
		const block = Buffer.alloc(BLOCK);
		const read = readHeader(
			block.subarray(0, readSync(fd, block, 0, BLOCK, at)),
		);
		if (read.kind === "end") return entries;
		if (read.kind === "refused" || entries.length === most) return undefined;
		const { path, folder, size: bytes } = read.entry;
		at += BLOCK + bytes + paddingAfter(bytes);
		if (at > size) return undefined;
		entries.push({ path, folder, size: bytes });
	}
}

/**
 * The name the list of paths of the part `file` is kept under, beside
 * the record `record` of the laying that laid it
 * (scratch-parts-record.ts): that record's name with the part's.
 */
export function pathsNameOf(record: string, file: string): string {
	return `${basename(record, ".json")}.${file}.json`;
}

/**
 * Writes down in the scratch `scratch`, under `name` beside its
 * arrivals' records, the `paths` the part `file` of the carry
 * `carry` held, whole. Throws where it would hold more than is read
 * back, or the folder it lies in is a link.
 */
export function keepPaths(
	scratch: string,
	name: string,
	said: { carry: string; file: string; paths: readonly string[] },
): void {
	const text = `${JSON.stringify(said)}\n`;
	const bytes = Buffer.byteLength(text);
	if (bytes > PATHS_MOST) {
		throw new Error(
			`its list would hold ${bytes} bytes, and no more than ${PATHS_MOST} are read back`,
		);
	}
	writeWithArrivals(scratch, name, text, "this part's list");
}

/**
 * The paths kept under `name` in the scratch `scratch` for the part
 * `file` of the carry `carry`, or nothing where none is kept, the
 * one that is names another carry or part, or it can't be read as
 * one.
 */
export function pathsKept(
	scratch: string,
	name: string,
	of: { carry: string; file: string },
): string[] | undefined {
	let said: unknown;
	try {
		said = JSON.parse(readWithArrivals(scratch, name, PATHS_MOST) ?? "");
	} catch {
		// None was written, one that is no list, or one in a folder that
		// is a link: nothing is kept.
		return undefined;
	}
	if (!isRecord(said) || said.carry !== of.carry) return undefined;
	if (said.file !== of.file || !Array.isArray(said.paths)) return undefined;
	const paths = said.paths.filter((path) => typeof path === "string");
	return paths.length === said.paths.length ? paths : undefined;
}

/**
 * Keeps, beside the `record` of the laying that laid it, the paths
 * the part `part` held open as `fd` names, for the count a run in
 * no fence makes of them. Nothing where the laying keeps no record,
 * and nothing where it can't be read or written: the part is laid
 * all the same, no count is made of it, and the machine it left
 * keeps its own.
 */
export function listPart(
	record: { scratch: string; name: string; carry: string } | undefined,
	part: { file: string; bytes: number },
	held: { fd: number; most: number },
): void {
	if (record === undefined) return;
	try {
		const entries = entriesIn(held.fd, part.bytes, held.most);
		if (entries === undefined) return;
		const paths = entries.map(({ path }) => path);
		const said = { carry: record.carry, file: part.file, paths };
		keepPaths(record.scratch, pathsNameOf(record.name, part.file), said);
	} catch {
		// No list is kept, so no count is made and nothing goes on one.
	}
}

/** The names a path in a scratch is made of, or nothing where it is none. */
function namesOf(path: string): string[] | undefined {
	const names = path.split("/");
	const plain = (name: string) => name !== "" && name !== "." && name !== "..";
	return names.every(plain) && !path.includes("\u0000") ? names : undefined;
}

/**
 * Each of `paths` that stands in the scratch `top` as a plain file
 * or a folder, reached through folders alone and no link, as it
 * stands: one that is gone, is anything else or lies past a link is
 * left out, so a count of them differs from the part's. No file is
 * opened.
 */
export function standingIn(top: string, paths: readonly string[]): Entry[] {
	const folders = new Map<string, boolean>([["", true]]);
	// Whether the folder `within` the scratch is one, each above it too.
	const isFolder = (within: string): boolean => {
		const known = folders.get(within);
		if (known !== undefined) return known;
		const above = within.slice(0, Math.max(within.lastIndexOf("/"), 0));
		let is = false;
		try {
			is = isFolder(above) && lstatSync(join(top, within)).isDirectory();
		} catch {
			// Nothing there, or not ours to look at: no folder to go through.
		}
		folders.set(within, is);
		return is;
	};
	const standing: Entry[] = [];
	for (const path of paths) {
		const names = namesOf(path);
		if (names === undefined) continue;
		if (!isFolder(names.slice(0, -1).join("/"))) continue;
		try {
			const stands = lstatSync(join(top, path));
			if (stands.isDirectory()) standing.push({ path, folder: true, size: 0 });
			if (stands.isFile()) {
				standing.push({ path, folder: false, size: stands.size });
			}
		} catch {
			// Gone: it is left out, and the count says so by differing.
		}
	}
	return standing;
}
