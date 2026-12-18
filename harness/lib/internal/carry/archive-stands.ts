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
 * An archive its done file says holds no file is waited for by
 * nobody. A scratch none of which goes is packed to the same bytes
 * each time, a share brings a machine the same bytes under one name
 * once, and the arrival there the second time waited its minute on
 * a file that would never come. Where it isn't there the arrival
 * says there was none to lay, which is what laying it says; one
 * that lands after is held against the scratch and taken away as
 * any is (scratch-taken.ts).
 *
 * What it doesn't do: tell a kept archive from a new one of the
 * same size, which is laid as the new one still; hold a file to a
 * size where its done file gives the archive none, as an older
 * harness's; or spare the wait where the done file says its scratch
 * follows a pass sent ahead or went in parts, whose own files say
 * what came.
 */

import { randomUUID } from "node:crypto";
import { statSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { type Handover, sizeIn } from "./handover.ts";
import { archiveNamedIn } from "./scratch-laid.ts";

/**
 * How the file `name` stands in the handover folder `from`, as the
 * archive `handover` names: there at the size its done file gives
 * it, or at any where it gives none; not there, as one that can't
 * be looked at is taken too; or there holding `other` bytes.
 */
export function archiveStands(
	handover: Handover,
	from: string,
	name: string,
): "stands" | "absent" | { readonly other: number } {
	let stood: number | undefined;
	try {
		stood = statSync(join(from, name), { throwIfNoEntry: false })?.size;
	} catch {
		// Not to be looked at: waited for as one still to come.
	}
	if (stood === undefined) return "absent";
	const said = sizeIn(handover, name);
	return said === undefined || said === stood ? "stands" : { other: stood };
}

/**
 * Whether `handover` names an archive of its scratch and says no
 * file went in it, the scratch neither following a pass sent ahead
 * nor gone in parts. The done file lies where a fenced command of
 * the hypha can write: one that says so of an archive that holds
 * files keeps its own hypha's scratch from being laid by the
 * arrival, and the archive is then kept, told to the session.
 */
export function holdsNoFile(handover: Handover): boolean {
	const { scratch } = handover;
	if (!isRecord(scratch) || archiveNamedIn(handover) === undefined) {
		return false;
	}
	const { files, ahead, parts } = scratch;
	return files === 0 && ahead === undefined && parts === undefined;
}

/**
 * A path in the handover folder `from` that nothing stands at, for
 * the archive `name`: what is handed it lays it as one that isn't
 * there.
 */
export function nowhereIn(from: string, name: string): string {
	return join(from, randomUUID(), name);
}
