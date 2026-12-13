/**
 * This machine's name, for an asker of a carry's records.
 *
 * A carry's records are kept by machine, so an asker reads this
 * machine's name before it reads any of them (closed-here.ts). The
 * name's record is there and can't be read, or reads and names no
 * machine, and the asking fails for every session at once. Thrown as
 * the read threw it, that failure is no record's: whoever says it
 * has a code alone, or none, and nobody looks for a carry's trouble
 * in the machine's state. So it is thrown as one error of its own,
 * holding where the record lies and why, in words that hold no path.
 *
 * What it costs: one more error type for an asker to tell apart;
 * every other reader of the name gets what the read threw, as it
 * did.
 */

import {
	machineRecordOf,
	NAMES_NONE,
	thisMachineRead,
} from "../machine/machine.ts";
import { codeOf } from "./beside-record.ts";
import { ERRNO, NO_CODE } from "./unread.ts";

/** This machine's record of its name, there and unread or naming none. */
export class MachineUnread extends Error {
	override readonly name = "MachineUnread";
	/** Where the record lies, in this machine's state. */
	readonly path: string;
	/** The kernel's code for the failed read, or {@link NO_CODE}. */
	readonly code: string;
	/** Whether the record read and names no machine. */
	readonly unnamed: boolean;

	/** One for the record at `path`, whose read failed with `code`. */
	constructor(path: string, code: string) {
		const unnamed = code === NAMES_NONE;
		const known = ERRNO.test(code) ? code : NO_CODE;
		super(
			unnamed
				? "this machine's record of its name names no machine"
				: `this machine's record of its name can't be read: ${known}`,
		);
		this.path = path;
		this.code = known;
		this.unnamed = unnamed;
	}
}

/**
 * This machine's name as its record says it, or its hostname where
 * no node has named it; throws {@link MachineUnread} where the
 * record is there and can't be read, or names no machine.
 */
export function machineNameHere(env: NodeJS.ProcessEnv = process.env): string {
	try {
		return thisMachineRead(env);
	} catch (error) {
		// Said by its own record, which is no carry's.
		throw new MachineUnread(machineRecordOf(env), codeOf(error));
	}
}
