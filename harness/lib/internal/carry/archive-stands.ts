/**
 * Whether the archive of a carried scratch stands beside its done
 * file, for the arrival that waits for it (crossing.ts), the laying
 * that reads it (arrival-lays.ts) and what lays one that lands later
 * (scratch-late.ts): all three took any file under the archive's
 * name for the archive, and the first waited for one that held
 * nothing.
 *
 * A file under that name is the archive only at the size its done
 * file gives it. A landing keeps an archive it couldn't take away
 * (scratch-taken.ts), and a session that leaves and comes back
 * brings a new one under the same name: a share lays that whole
 * over the kept one, but until it has, the kept one stood there and
 * was laid as the new, which then held up against no scratch and
 * was never laid. So a file of another size is waited past as an
 * archive still to come, and isn't laid.
 *
 * Nor is one of that size that another packing wrote. An archive's
 * size moves by whole blocks of 512 bytes, so a kept one and the
 * new one of a small scratch often agree, and a scratch that didn't
 * change packs to the very size it had. Each packing stamps the
 * first header it writes (scratch-packed.ts) and its done file says
 * the stamp, so a file whose first header carries another, or none,
 * is no archive of this carry's: it is waited past and left as it
 * lies, as one of another size is. So is one whose first block is
 * bytes of nothing, which a laying reads as an archive's end and
 * would tell as laid, holding no file: a packing that says a stamp
 * wrote a header first. A gzipped one is read as far as its first
 * header (scratch-gzipped.ts's `firstUnzipped`). A file whose first
 * block can't be read, or is no header or one that doesn't sum,
 * stands: its laying says why it isn't laid, as it did.
 *
 * The stamp tells one packing's file from another's that came to
 * lie there by a carry. It is no proof of who wrote a file: the
 * done file that says it lies beside the archive, where a fenced
 * command of the hypha writes both, as it could before.
 *
 * An archive that holds nothing is waited for by nobody: one its
 * done file says holds no file and sizes at the two blocks an
 * archive ends with, so it holds no folder either. A scratch none
 * of which goes is packed to those same bytes each time, a share
 * brings a machine the same bytes under one name once, and the
 * arrival there the second time waited its minute on a file that
 * would never come. Where it isn't there the arrival says there was
 * none to lay, which is what laying it says; one that lands after
 * is held against the scratch and taken away as any is
 * (scratch-taken.ts).
 *
 * What it doesn't do: tell a kept archive from a new one of the
 * same size where the done file says no stamp, as one a harness
 * from before stamps were said writes, or where the archive went
 * in parts or follows a pass sent ahead, which carry none; hold a
 * file to a size where its done file gives the archive none, as
 * an older harness's; spare the wait for
 * an archive that holds folders alone, that crossed gzipped, or
 * that its done file names and doesn't size, as one that couldn't
 * be written, nor where the done file says its scratch follows a
 * pass sent ahead or went in parts, whose own files say what came;
 * spare it for an archive that holds files and is the same bytes as
 * the carry before brought, which is its packing's to make differ;
 * or keep a file of another size from being told as kept where the
 * record beside it says the scratch was laid whole: what takes an
 * archive away holds it to the done file's size itself and says so
 * (scratch-held.ts).
 */

import { randomUUID } from "node:crypto";
import { closeSync, fstatSync, lstatSync, openSync, readSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { isRecord } from "../record.ts";
import { type Handover, sizeIn } from "./handover.ts";
import { firstUnzipped, isGzippedName } from "./scratch-gzipped.ts";
import { archiveNamedIn } from "./scratch-laid.ts";
import { READ_AS_FILE } from "./scratch-packed.ts";
import { BLOCK, stampIn } from "./scratch-tar.ts";

/** How a file under an archive's name stands, as the archive its done file names. */
export type Stands =
	| "stands"
	| "absent"
	/** At its size, its first block stamped by another packing or by none. */
	| "unstamped"
	| { readonly other: number };

/** A packing's stamp as its done file says one: what a header's field holds of it. */
const STAMP = /^[0-9a-z]{1,13}-[0-9a-f]{16}$/;

/**
 * The stamp `handover` says the first header of its scratch's
 * archive carries, or nothing where it says none, as an older
 * harness's and an archive of no entry do, or says one in another
 * shape, which no packing wrote.
 */
export function stampSaid(handover: Handover): string | undefined {
	const { scratch } = handover;
	const stamp = isRecord(scratch) ? scratch.stamp : undefined;
	return typeof stamp === "string" && STAMP.test(stamp) ? stamp : undefined;
}

/**
 * The stamp the first header of the archive at `file` carries, none
 * where it carries none or the file opens with a block of nothing;
 * or nothing where the file can't be opened as a plain one, is cut
 * short of a header or opens with none. No link is followed and no
 * pipe waited on.
 */
function stampAt(file: string): string | undefined {
	let fd: number;
	try {
		fd = openSync(file, READ_AS_FILE);
	} catch {
		// Not to be opened: its laying says why.
		return undefined;
	}
	try {
		if (!fstatSync(fd).isFile()) return undefined;
		if (isGzippedName(file)) {
			const opening = firstUnzipped(fd, BLOCK);
			return opening === undefined ? undefined : stampOf(opening);
		}
		const block = Buffer.alloc(BLOCK);
		for (let read = 0; read < BLOCK; ) {
			const got = readSync(fd, block, read, BLOCK - read, read);
			if (got === 0) return undefined;
			read += got;
		}
		return stampOf(block);
	} catch {
		// Not to be read: its laying says why.
		return undefined;
	} finally {
		try {
			closeSync(fd);
		} catch {
			// Closed or not, nothing more is read of it.
		}
	}
}

/** The stamp an archive's first `block` carries: none where it is bytes of nothing. */
function stampOf(block: Buffer): string | undefined {
	return block.every((byte) => byte === 0) ? "" : stampIn(block);
}

/**
 * How the file `name` stands in the handover folder `from`, as the
 * archive `handover` names: there at the size its done file gives
 * it, or at any where it gives none, and stamped as its done file
 * says where it says; not there, as one that can't be looked at is
 * taken too; there holding `other` bytes; or there at its size and
 * `unstamped` by the packing its done file is of. No
 * link is followed, and what is there and is no plain file stands:
 * its laying says why it isn't read, and nothing of what a link
 * points at is said back into the hypha, whose fenced commands can
 * write one here.
 */
export function archiveStands(
	handover: Handover,
	from: string,
	name: string,
): Stands {
	let stood: ReturnType<typeof lstatSync> | undefined;
	try {
		stood = lstatSync(join(from, name), { throwIfNoEntry: false });
	} catch {
		// Not to be looked at: waited for as one still to come.
	}
	if (stood === undefined) return "absent";
	if (!stood.isFile()) return "stands";
	const said = sizeIn(handover, name);
	if (said !== undefined && said !== stood.size) {
		return { other: Number(stood.size) };
	}
	return ofAnother(handover, join(from, name)) ? "unstamped" : "stands";
}

/**
 * Whether the plain file at `file` is an archive another packing
 * wrote than the one `handover` says stamped its scratch's: its
 * first block reads, and carries another stamp or none. Not where
 * the done file says no stamp or the block reads as no header.
 */
function ofAnother(handover: Handover, file: string): boolean {
	const stamp = stampSaid(handover);
	if (stamp === undefined) return false;
	const carries = stampAt(file);
	return carries !== undefined && carries !== stamp;
}

/** The bytes of an archive that holds no entry: the blocks it ends with. */
const HOLDS_NOTHING = 2 * BLOCK;

/**
 * Whether `handover` names an archive of its scratch that holds
 * nothing: plain, said to hold no file and sized at the blocks an
 * archive ends with, the scratch neither following a pass sent
 * ahead nor gone in parts. The done file lies where a fenced
 * command of the hypha can write: one that says so of an archive
 * that holds files keeps its own hypha's scratch from being laid by
 * the arrival, and the archive is then kept, told to the session.
 */
export function holdsNoFile(handover: Handover): boolean {
	const { scratch } = handover;
	const name = archiveNamedIn(handover);
	if (!isRecord(scratch) || name === undefined || isGzippedName(name)) {
		return false;
	}
	const { files, ahead, parts } = scratch;
	if (files !== 0 || ahead !== undefined || parts !== undefined) return false;
	return sizeIn(handover, name) === HOLDS_NOTHING;
}

/**
 * What `pi-carry lays` says last of the archive at `archive` it
 * awaits, which `handover` names, where a plain file that is no
 * archive of that carry's holds its name, of another size than its
 * done file gives or another packing's: a hand that asks sees a
 * file there and is told why it wasn't read. Nothing where it
 * stands as the archive or isn't there.
 */
export function awaitedSaid(
	archive: string,
	handover: Handover,
): string | undefined {
	const name = basename(archive);
	const stands = archiveStands(handover, dirname(archive), name);
	if (stands === "unstamped") {
		return "the file under its archive's name doesn't carry its packing's stamp in its first entry, so nothing was laid; the archive is laid once it lands";
	}
	if (typeof stands !== "object") return undefined;
	return `the file under its archive's name holds ${stands.other} bytes where its done file gives ${sizeIn(handover, name)}, so nothing was laid; the archive is laid once it lands at that size`;
}

/**
 * Whether the archive at `archive`, which `handover` names, has
 * landed, as far as can be told: by a file of the very size its
 * done file gives it, where it gives one, since a file of fewer
 * bytes is part of it and one of more is an earlier carry's, kept
 * under its name; and, where it is a plain file, by none another
 * packing wrote ({@link ofAnother}).
 */
export function archiveLanded(archive: string, handover: Handover): boolean {
	let stood: ReturnType<typeof lstatSync>;
	try {
		stood = lstatSync(archive);
	} catch {
		// Not there yet, or not to be looked at: either way not landed.
		return false;
	}
	const bytes = sizeIn(handover, basename(archive));
	if (bytes !== undefined && stood.size !== bytes) return false;
	return !stood.isFile() || !ofAnother(handover, archive);
}

/**
 * A path in the handover folder `from` that nothing stands at, for
 * the archive `name`: what is handed it lays it as one that isn't
 * there.
 */
export function nowhereIn(from: string, name: string): string {
	return join(from, randomUUID(), name);
}
