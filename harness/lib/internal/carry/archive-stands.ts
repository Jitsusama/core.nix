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
 * same size, which is laid as the new one still, and an archive's
 * size moves by whole blocks of 512 bytes, so two of a small
 * scratch often agree; hold a file to a size where its done file
 * gives the archive none, as an older harness's; spare the wait for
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
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { type Handover, sizeIn } from "./handover.ts";
import { isGzippedName } from "./scratch-gzipped.ts";
import { archiveNamedIn } from "./scratch-laid.ts";
import { BLOCK } from "./scratch-tar.ts";

/**
 * How the file `name` stands in the handover folder `from`, as the
 * archive `handover` names: there at the size its done file gives
 * it, or at any where it gives none; not there, as one that can't
 * be looked at is taken too; or there holding `other` bytes. No
 * link is followed, and what is there and is no plain file stands:
 * its laying says why it isn't read, and nothing of what a link
 * points at is said back into the hypha, whose fenced commands can
 * write one here.
 */
export function archiveStands(
	handover: Handover,
	from: string,
	name: string,
): "stands" | "absent" | { readonly other: number } {
	let stood: ReturnType<typeof lstatSync> | undefined;
	try {
		stood = lstatSync(join(from, name), { throwIfNoEntry: false });
	} catch {
		// Not to be looked at: waited for as one still to come.
	}
	if (stood === undefined) return "absent";
	const said = sizeIn(handover, name);
	if (!stood.isFile() || said === undefined || said === stood.size) {
		return "stands";
	}
	return { other: Number(stood.size) };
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
 * awaits, where a plain file of another size than `bytes`, which
 * its done file gives the archive, holds its name: a hand that
 * asks sees a file there and is told why it wasn't read. Nothing
 * where it is that size, isn't there, is no plain file or its done
 * file gives no size.
 */
export function awaitedSaid(
	archive: string,
	bytes: number | undefined,
): string | undefined {
	if (bytes === undefined) return undefined;
	let stood: ReturnType<typeof lstatSync>;
	try {
		stood = lstatSync(archive);
	} catch {
		// Not there, or not to be looked at: nothing stands to say.
		return undefined;
	}
	if (!stood.isFile() || stood.size === bytes) return undefined;
	return `the file under its archive's name holds ${stood.size} bytes where its done file gives ${bytes}, so nothing was laid; the archive is laid once it lands at that size`;
}

/**
 * A path in the handover folder `from` that nothing stands at, for
 * the archive `name`: what is handed it lays it as one that isn't
 * there.
 */
export function nowhereIn(from: string, name: string): string {
	return join(from, randomUUID(), name);
}
