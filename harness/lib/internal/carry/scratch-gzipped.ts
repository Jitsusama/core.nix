/**
 * The archive of a scratch gzipped to cross, and unzipped where it
 * lands.
 *
 * A scratch is notes, logs and lab output, and its archive crossed
 * as a plain tar. On 17 December 2026 a session left a paced machine
 * with an archive of 449 MB, 1,937 files of JSONL none of them over
 * a megabyte, which was most of the forty minutes its move took;
 * `gzip -1` takes that archive to 82 MB in under two seconds.
 *
 * So the archive crosses gzipped to a machine that says its arrival
 * unzips one (arrival-takes.ts's `scratchGzipped`), under its own
 * name with {@link GZIPPED} after it, which is the name its done
 * file then gives. The archive itself keeps its name: a landing
 * unzips the file to a plain copy of that name and lays, holds and
 * records it as it does one that crossed plain, so nothing that
 * reads an arrival's record meets another name.
 *
 * The file is a gzip stream of many members, each holding at most
 * {@link MEMBER_HOLDS} of the archive and saying its own length in
 * its header's extra field. A landing lays on its caller's thread
 * (scratch-laid.ts) and zlib unzips a stream there only whole, so a
 * member is what it unzips at once: the file is read in the room one
 * member takes, by no program beside this one, and any other reader
 * of gzip reads it as one stream.
 *
 * What lands is another machine's word, and a fenced command there
 * can write one. So a landing takes no length a member gives beyond
 * {@link MEMBER_MOST}, unzips no member past what one holds, checks
 * each against the sum and the length it ends on, and stops at the
 * most an archive may hold; what it wrote of a file that fails any
 * of these is taken away, and why is said. It reads through no link
 * and writes over nothing that stands.
 *
 * It is gzipped off the caller's thread, which a host shares between
 * its conversations, at gzip's fastest: the archive above gains
 * little more from a slower one, and a carry holds its session's
 * doors while it packs.
 */

import {
	closeSync,
	constants,
	fstatSync,
	openSync,
	readSync,
	rmSync,
	writeSync,
} from "node:fs";
import { open } from "node:fs/promises";
import { promisify } from "node:util";
import {
	crc32,
	deflateRaw,
	inflateRawSync,
	constants as zlib,
} from "node:zlib";
import { errnoOf } from "../files/errno.ts";
import { messageOf } from "./message.ts";
import { READ_AS_FILE } from "./scratch-packed.ts";

/** What follows an archive's name where it crossed gzipped. */
export const GZIPPED = ".gz";

/** The most of an archive one member holds. */
export const MEMBER_HOLDS = 1024 * 1024;

/**
 * A member's first bytes: gzip's own ten, saying deflate and that an
 * extra field follows, then that field, which is one part holding the
 * member's whole length.
 */
const HEAD = 20;

/** What ends a member: the sum of what it holds, and its length. */
const TAIL = 8;

/**
 * The longest a member is read as: what it holds where deflate could
 * make nothing smaller of it, which stores it in blocks of five
 * bytes' cost each.
 */
const MEMBER_MOST = HEAD + TAIL + MEMBER_HOLDS + 4096;

/** The two letters the extra field's part goes by: pi-carry's. */
const PART = [0x50, 0x43] as const;

/** How the unzipped copy is made: new, through no link. */
const WRITE_NEW =
	constants.O_WRONLY |
	constants.O_CREAT |
	constants.O_EXCL |
	constants.O_NOFOLLOW;

const deflated = promisify(deflateRaw);

/** The name the archive `name` crosses under gzipped. */
export function gzippedNameOf(name: string): string {
	return `${name}${GZIPPED}`;
}

/** Whether `name` is one an archive crosses under gzipped. */
export function isGzippedName(name: string): boolean {
	return name.endsWith(GZIPPED);
}

/** The archive's own name, of the name `name` it crossed under. */
export function plainNameOf(name: string): string {
	return isGzippedName(name) ? name.slice(0, -GZIPPED.length) : name;
}

/** The first bytes of a member `length` long in all. */
function headOf(length: number): Buffer {
	const head = Buffer.alloc(HEAD);
	// gzip, deflate, an extra field follows; no time, and no system named.
	head.set([0x1f, 0x8b, 8, 4], 0);
	head[9] = 0xff;
	head.writeUInt16LE(HEAD - 12, 10);
	head.set(PART, 12);
	head.writeUInt16LE(4, 14);
	head.writeUInt32LE(length, 16);
	return head;
}

/** The length the member opening with `head` says it has, or nothing where it is no such member. */
function lengthIn(head: Buffer): number | undefined {
	const opens =
		head.length === HEAD &&
		head.subarray(0, 4).equals(headOf(0).subarray(0, 4)) &&
		head.readUInt16LE(10) === HEAD - 12 &&
		head[12] === PART[0] &&
		head[13] === PART[1] &&
		head.readUInt16LE(14) === 4;
	if (!opens) return undefined;
	const length = head.readUInt32LE(16);
	return length >= HEAD + TAIL && length <= MEMBER_MOST ? length : undefined;
}

/**
 * Gzips the file at `from` into a new file at `to`, a member for
 * each {@link MEMBER_HOLDS} of it, made with the mode `from` has,
 * so whoever may read the one may read the other: a machine's node
 * may run as another account of a handover's group, and its share
 * passes over a file it may not read. Answers the bytes written.
 * Thrown where either can't be opened, read or written: what stands
 * at `to` then is the caller's to take away.
 */
export async function gzipFile(from: string, to: string): Promise<number> {
	const source = await open(from, constants.O_RDONLY | constants.O_NOFOLLOW);
	try {
		const { mode } = await source.stat();
		const target = await open(to, WRITE_NEW, mode & 0o777);
		try {
			const piece = Buffer.alloc(MEMBER_HOLDS);
			let wrote = 0;
			for (let at = 0; ; ) {
				let held = 0;
				// A read answers short only at the file's end.
				while (held < piece.length) {
					const { bytesRead } = await source.read(
						piece,
						held,
						piece.length - held,
						at + held,
					);
					if (bytesRead === 0) break;
					held += bytesRead;
				}
				if (held === 0) return wrote;
				const holds = piece.subarray(0, held);
				const packed = await deflated(holds, {
					level: zlib.Z_BEST_SPEED,
				});
				const tail = Buffer.alloc(TAIL);
				tail.writeUInt32LE(crc32(holds), 0);
				tail.writeUInt32LE(held, 4);
				const length = HEAD + packed.length + TAIL;
				if (length > MEMBER_MOST) {
					throw new Error(`a member of ${length} bytes, which none reads`);
				}
				const whole = Buffer.concat([headOf(length), packed, tail]);
				// A write may take less than it was handed, and says so.
				for (let put = 0; put < length; ) {
					put += (await target.write(whole, put)).bytesWritten;
				}
				wrote += length;
				at += held;
			}
		} finally {
			await target.close();
		}
	} finally {
		await source.close();
	}
}

/** Reads `into` full from `fd` at `at`; answers whether it was filled. */
function filled(fd: number, into: Buffer, at: number): boolean {
	let read = 0;
	while (read < into.length) {
		const got = readSync(fd, into, read, into.length - read, at + read);
		if (got === 0) return false;
		read += got;
	}
	return true;
}

/** What inflate answers where it is asked how much it read. */
interface Inflated {
	readonly buffer: Buffer;
	readonly engine: { readonly bytesWritten: number };
}

/**
 * What the member of `fd` at `at` holds, `size` being the file's
 * bytes, and how long the member is; or why it isn't read.
 */
function memberAt(
	fd: number,
	at: number,
	size: number,
): { readonly holds: Buffer; readonly length: number } | string {
	const cut = `it holds ${size} bytes and ends inside a member`;
	const head = Buffer.alloc(HEAD);
	if (size - at < HEAD || !filled(fd, head, at)) return cut;
	const length = lengthIn(head);
	if (length === undefined) {
		return `its member at byte ${at} is none a carry gzips`;
	}
	const rest = Buffer.alloc(length - HEAD);
	if (size - at < length || !filled(fd, rest, at + HEAD)) return cut;
	const damaged = (how: string) =>
		`its member at byte ${at} doesn't unzip (${how})`;
	const body = rest.subarray(0, -TAIL);
	let holds: Buffer;
	try {
		// With how much of the body it read: inflate stops where its
		// stream ends, whatever follows.
		const read = inflateRawSync(body, {
			maxOutputLength: MEMBER_HOLDS,
			info: true,
		}) as unknown as Inflated;
		if (read.engine.bytesWritten !== body.length) {
			return damaged("bytes follow what it holds");
		}
		holds = read.buffer;
	} catch (error) {
		return damaged(messageOf(error));
	}
	const tail = rest.subarray(-TAIL);
	if (tail.readUInt32LE(4) !== holds.length) return damaged("another length");
	if (tail.readUInt32LE(0) !== crc32(holds)) return damaged("another sum");
	return { holds, length };
}

/**
 * The most of a first member's body read for what its archive opens
 * with: deflate packs a header's block, most of it bytes of
 * nothing, into far less.
 */
const OPENING_READ = 16 * 1024;

/**
 * The first `bytes` of the archive gzipped in the file held open
 * as `source`, or nothing where its first member is none a carry
 * gzips or doesn't unzip that far. It is read to tell one archive
 * from another and not to lay one, so the member is held to no sum
 * and read no further than {@link OPENING_READ}: what lays it reads
 * it whole and checks it ({@link unzipHeld}).
 */
export function firstUnzipped(
	source: number,
	bytes: number,
): Buffer | undefined {
	try {
		const head = Buffer.alloc(HEAD);
		if (!filled(source, head, 0)) return undefined;
		const length = lengthIn(head);
		if (length === undefined) return undefined;
		const body = Buffer.alloc(Math.min(length - HEAD - TAIL, OPENING_READ));
		if (!filled(source, body, HEAD)) return undefined;
		// Flushed as far as it was read: a body cut short still unzips
		// what it holds whole, where an end awaited would throw.
		const holds = inflateRawSync(body, {
			finishFlush: zlib.Z_SYNC_FLUSH,
			maxOutputLength: MEMBER_HOLDS,
		});
		return holds.length < bytes ? undefined : holds.subarray(0, bytes);
	} catch {
		// Not to be read, or no deflate: nothing is known of how it opens.
		return undefined;
	}
}

/**
 * Unzips the file at `from`, as {@link gzipFile} wrote one, into a
 * new file at `to`, holding `most` bytes at the most; answers why it
 * wasn't, with nothing left at `to` that this wrote, or nothing once
 * it is whole there.
 */
export function unzipFile(
	from: string,
	to: string,
	most: number,
): string | undefined {
	let source: number;
	try {
		source = openSync(from, READ_AS_FILE);
	} catch (error) {
		return `it couldn't be opened (${errnoOf(error) ?? messageOf(error)})`;
	}
	try {
		return unzipHeld(source, to, most);
	} finally {
		quietly(() => closeSync(source));
	}
}

/** Does `act`, which ends what is already said and fails nothing. */
function quietly(act: () => void): void {
	try {
		act();
	} catch {
		// What it left is the next reading's to take away.
	}
}

/**
 * Unzips the file held open as `source`, as {@link unzipFile} does
 * one it opens: for a caller that holds the file it looked at, so
 * what it unzips is that file whatever its name is swapped for.
 *
 * A member that holds nothing, or less than {@link MEMBER_HOLDS}
 * before the file's last, is none {@link gzipFile} writes, so the
 * file is refused there: its members are then no more than `most`
 * has room for and one, however long a file another wrote is.
 */
export function unzipHeld(
	source: number,
	to: string,
	most: number,
): string | undefined {
	let target: number | undefined;
	let why: string | undefined;
	try {
		const stood = fstatSync(source);
		if (!stood.isFile()) return "it is no plain file";
		try {
			target = openSync(to, WRITE_NEW, 0o600);
		} catch (error) {
			return `no copy of it could be made to read (${errnoOf(error) ?? messageOf(error)})`;
		}
		let wrote = 0;
		for (let at = 0; at < stood.size && why === undefined; ) {
			const member = memberAt(source, at, stood.size);
			if (typeof member === "string") {
				why = member;
			} else if (
				member.holds.length === 0 ||
				(member.holds.length < MEMBER_HOLDS && at + member.length < stood.size)
			) {
				why = `its member at byte ${at} is none a carry gzips`;
			} else if (wrote + member.holds.length > most) {
				why = `it unzips past the ${most} bytes an archive may hold`;
			} else {
				const { holds } = member;
				for (let put = 0; put < holds.length; ) {
					put += writeSync(target, holds, put);
				}
				wrote += holds.length;
				at += member.length;
			}
		}
		return why;
	} catch (error) {
		why = `it couldn't be unzipped (${messageOf(error)})`;
		return why;
	} finally {
		if (target !== undefined) {
			const made = target;
			quietly(() => closeSync(made));
			if (why !== undefined) quietly(() => rmSync(to, { force: true }));
		}
	}
}
