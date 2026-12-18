/**
 * Where this machine keeps what it knows of a session's passes
 * ahead (scratch-ahead.ts): what the passes sent held, on the
 * machine the session runs on; which pass stands and what a carry
 * placed, on the machine they are sent to; and the hold one process
 * keeps on either while it packs, lays or places.
 *
 * Each is kept in the scratch, beside its records of its arrivals
 * (arrival-record.ts), and not in this machine's state. A node asks
 * a pass packed and laid as a run in the fence its session runs in,
 * which keeps the harness's state from writes: kept there, a pass
 * could take no hold, so none was packed and none laid, and a carry
 * that follows no pass takes the scratch whole. The carry's own
 * last pass and its placing run outside that fence and read what
 * those runs wrote, so all of them are kept where both can write.
 *
 * A fenced command of the hypha writes the scratch too, so a record
 * may be one a command wrote. It can say a pass stands that
 * doesn't, or that a file was sent that wasn't. Such a command
 * writes the scratch and the folder the passes are laid in as well,
 * so a record hands it nothing it lacks: what is given up is a run
 * outside the fence being sure a record is its own. What a placing
 * puts in the scratch is still counted against its carry's done
 * file, by name and size (scratch-counted.ts), and a hold a command
 * made keeps a pass out only until it goes stale
 * (scratch-ahead-held.ts). The folder the records lie in is looked
 * at before each read, write and hold, as an arrival's record's is,
 * and one that is a link then is refused; one made a link between
 * the look and the write isn't kept out (arrival-record.ts).
 *
 * No pass ran on any machine while these were kept in its state,
 * so nothing is read from there.
 */

import { unlinkSync } from "node:fs";
import { join } from "node:path";
import {
	readWithArrivals,
	withArrivals,
	writeWithArrivals,
} from "./arrival-record.ts";
import { heldAlone } from "./scratch-ahead-held.ts";
import { recordNameOf } from "./scratch-parts-record.ts";

/**
 * What a record says of a session's passes: what they sent, the
 * hold on packing them, which pass stands, or what a carry placed.
 */
export type AheadKept =
	| "ahead-sent"
	| "ahead-packs"
	| "ahead-stands"
	| "ahead-placed";

/** A record of a session's passes: the scratch it lies in, and its name there. */
export interface AheadRecord {
	readonly scratch: string;
	/** The name of the file it is written in, beside the arrivals' records. */
	readonly name: string;
}

/**
 * Why nothing is kept of a session's passes where its names fit no
 * file's name: none is packed, laid or placed on a record nothing
 * reads back.
 */
export const NO_RECORD =
	"this machine keeps what it knows of a session's passes under the session's id and a machine's name, and one of them is none a file's name may be made of";

/**
 * The record of the kind `kept` of the passes of `session` between
 * this machine and `machine`, in the scratch at `scratch`; nothing
 * where either name is none a file's name may be made of.
 */
export function aheadRecordOf(
	scratch: string,
	machine: string,
	session: string,
	kept: AheadKept,
): AheadRecord | undefined {
	const name = recordNameOf(session, machine, kept);
	return name === undefined ? undefined : { scratch, name };
}

/**
 * What `record` holds, no further than `most` bytes; nothing where
 * none is kept, no plain file is there, or the folder it would lie
 * in is a link or none.
 */
export function aheadRead(
	record: AheadRecord | undefined,
	most: number,
): string | undefined {
	if (record === undefined) return undefined;
	try {
		return readWithArrivals(record.scratch, record.name, most);
	} catch {
		// No folder for it yet, or one that is a link: nothing is kept.
		return undefined;
	}
}

/** Whether `record` is kept here, as a plain file. */
export function aheadKnown(record: AheadRecord | undefined): boolean {
	return aheadRead(record, 1) !== undefined;
}

/**
 * Keeps `text` as `record`, whole and flushed to the disk before it
 * answers: the record of `whose`, as "this pass". Throws where the
 * names fit no record, or the folder it goes in is a link.
 */
export function aheadKeep(
	record: AheadRecord | undefined,
	text: string,
	whose: string,
): void {
	if (record === undefined) throw new Error(NO_RECORD);
	writeWithArrivals(record.scratch, record.name, text, whose, true);
}

/**
 * Takes `record` away; whether one was kept. One that was written
 * since the look, through a folder made a link meanwhile, isn't
 * kept from being taken away where that link led.
 */
export function aheadForgotten(record: AheadRecord | undefined): boolean {
	if (record === undefined || !aheadKnown(record)) return false;
	unlinkSync(join(withArrivals(record.scratch, NO_LINK), record.name));
	return true;
}

/** What a folder that is a link is refused for, as its refusal ends. */
const NO_LINK = "so nothing of a session's passes is kept through it";

/**
 * Holds what `record` guards for this process alone
 * (scratch-ahead-held.ts), in a file beside it: what lets it go, or
 * nothing where another holds it. Throws where the names fit no
 * record, or the folder it goes in is a link.
 */
export function aheadHeld(
	record: AheadRecord | undefined,
): (() => void) | undefined {
	if (record === undefined) throw new Error(NO_RECORD);
	return heldAlone(join(withArrivals(record.scratch, NO_LINK), record.name));
}
