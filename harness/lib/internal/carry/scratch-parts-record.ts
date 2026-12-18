/**
 * What this machine remembers of the parts of a scratch it laid.
 *
 * A part is taken away once it is laid (scratch-parts-laid.ts), so
 * the parts themselves can't say how far a laying came: an arrival
 * asked again, after one that ended whole or one that was cut short,
 * would find parts missing and say the scratch never came. So each
 * part laid to its end is written down before it is taken away:
 * which carry's parts they are, how many of them from the first
 * were laid, where the laying then stood (scratch-laid-stands.ts),
 * and each part that was laid and stays here all the same. An
 * arrival of the same carry takes the laying up from there; any
 * other carry's parts, or parts its done file says otherwise,
 * begin a laying of their own.
 *
 * It is kept in the scratch, beside its records of its arrivals
 * (arrival-record.ts), and not in this machine's state: a node lays
 * a session's parts as a run in the fence that session runs in,
 * which keeps the harness's state from writes, and a laying that
 * can't write down the part it laid stops there, each part after it
 * unlaid. A fenced command of the hypha writes the scratch too, so
 * a record may be one a command wrote: it can say parts were laid
 * that weren't, and have them taken away as laid. Such a command
 * writes the parts' folder and the scratch as well, so the record
 * hands it nothing it lacks; what is given up is a laying outside
 * the fence being sure the record is its own. So what a record says
 * of why a part stays is said on as any file's word is, on one line
 * with its codes shown. The folder it lies in is looked at before
 * and after each write and before each read, as an arrival's
 * record's is, and one that is a link then is refused; one made a
 * link between the look and the write isn't kept out
 * (arrival-record.ts). A laying begun under a harness that kept the
 * record in this machine's state is taken up from there, where the
 * scratch holds none of its carry.
 */

import { createHash } from "node:crypto";
import { basename, join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { isMachineName } from "../machine/machine.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { readWithArrivals, writeWithArrivals } from "./arrival-record.ts";
import { type Stayed, whySaidOn } from "./scratch-goes.ts";
import { isStayed, type Stands, standsIn } from "./scratch-laid-stands.ts";
import type { Part } from "./scratch-parts.ts";

/** Where a laying of parts is remembered, and which carry's it is. */
export interface Remembered {
	/** The scratch it is written in, beside its arrivals' records. */
	readonly scratch: string;
	/** The name of the file it is written in there. */
	readonly name: string;
	/**
	 * The file in this machine's state a harness that kept it there
	 * wrote it in, read where the scratch holds none: a laying begun
	 * under that harness is taken up under this one.
	 */
	readonly before?: string;
	/** The carry that brought the parts, as its done file names it. */
	readonly carry: string;
}

/** How far a laying of parts came. */
export interface PartsStood {
	/** How many parts, from the first, were laid to their end. */
	readonly next: number;
	/** Where the laying stood after them; nothing before the first. */
	readonly stands?: Stands;
	/** Each part that was laid and stays here all the same, as said. */
	readonly kept: readonly Stayed[];
}

/** A session's id as a file's name may open with it: one step, no flag. */
const SESSION = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/**
 * The most bytes of a laying's record that are read: each of the
 * most parts a done file names, and what stayed of them.
 */
const RECORD_MOST = 8 * 1024 * 1024;

/**
 * The most of a why a laying's record holds that is said on: what
 * this harness writes there may quote an error that names a path.
 */
const WHY_MOST = 480;

/**
 * The name, beside a scratch's records of its arrivals, of what
 * this machine keeps of the kind `kept` about `session` and the
 * machine `machine`: one no session's own record has, since no
 * session's id holds an `@`. Nothing where either name is none a
 * file's name may be made of: a record of the session's last
 * arrival says which machine it left, and a fenced command writes
 * that record.
 */
export function recordNameOf(
	session: string,
	machine: string,
	kept: string,
): string | undefined {
	if (!isMachineName(machine) || !SESSION.test(session)) return undefined;
	return `${session}@${machine}.${kept}.json`;
}

/**
 * Where a laying of the parts `session` brought from `machine` into
 * the scratch at `scratch` is remembered: in that scratch, beside
 * its arrivals' records ({@link recordNameOf}). Nothing where
 * either name is none a file's name may be made of.
 */
export function laidRecordOf(
	scratch: string,
	machine: string,
	session: string,
): Omit<Remembered, "carry"> | undefined {
	const name = recordNameOf(session, machine, "parts");
	if (name === undefined) return undefined;
	const before = recordOf(scratch, machine, session, "carry-laid");
	return { scratch, name, before };
}

/** Why no record of a laying is kept, where the names fit none. */
const NO_NAME =
	"this machine keeps how far a laying of parts came under the session's id and the name of the machine it left, and one of them is none a file's name may be made of, so the parts stay where they landed";

/** What a laying of parts is asked of: whose they are, and where. */
interface Landing {
	readonly machine: string;
	readonly scratch: string;
	readonly session: string;
	/** The carry's name, as its done file says it, where it says one. */
	readonly carry?: string | undefined;
}

/**
 * Where the laying of the parts that land for `landing` is
 * remembered. Nothing where its done file names no carry, as an
 * older harness's doesn't: those parts are laid and none is
 * remembered. Why not, as a line a session reads, where it names
 * one and {@link laidRecordOf} has nowhere to keep it: a laying that
 * can't say how far it came isn't begun.
 */
export function rememberedFor(
	landing: Landing,
): Remembered | string | undefined {
	const { machine, scratch, session, carry } = landing;
	if (carry === undefined) return undefined;
	const kept = laidRecordOf(scratch, machine, session);
	return kept === undefined ? NO_NAME : { ...kept, carry };
}

/** How much of a scratch's path its record's folder is told apart by. */
const PRINT_LENGTH = 16;

/**
 * The file a harness that kept a record of the kind `kept`, its own
 * name in this machine's state, wrote it in for the scratch at
 * `scratch`, the machine `machine` and `session`: under that state,
 * by the quest the scratch is, told apart from another scratch of
 * that name by a print of its whole path. Nothing is written there
 * any more, since a run in the agent fence can't write it: a laying
 * of parts is remembered in the scratch ({@link laidRecordOf}), and
 * a pass ahead's records are kept there too
 * (scratch-ahead-record.ts).
 */
export function recordOf(
	scratch: string,
	machine: string,
	session: string,
	kept: string,
): string {
	const print = createHash("sha256")
		.update(scratch)
		.digest("hex")
		.slice(0, PRINT_LENGTH);
	const quest = `${basename(scratch)}-${print}`;
	return join(stateDir(kept), quest, machine, `${session}.json`);
}

/** Whether `one` and `other` say the same part. */
const same = (one: Part, other: unknown): boolean =>
	isRecord(other) &&
	other.file === one.file &&
	other.bytes === one.bytes &&
	other.sha256 === one.sha256;

/**
 * How far an earlier laying of `parts` came, as `record` remembers
 * it; nothing laid where none is remembered, or the one that is was
 * of another carry or other parts, or can't be read as one. What the
 * scratch holds is read first, then what a harness before this one
 * kept in this machine's state.
 */
export function stoodIn(
	record: Remembered | undefined,
	parts: readonly Part[],
): PartsStood {
	const none = { next: 0, kept: [] };
	if (record === undefined) return none;
	const { before } = record;
	const kept = [
		() => readWithArrivals(record.scratch, record.name, RECORD_MOST),
		() => (before === undefined ? undefined : readPlain(before, RECORD_MOST)),
	];
	for (const read of kept) {
		const stood = stoodBy(read, record.carry, parts);
		if (stood !== undefined) return stood;
	}
	return none;
}

/**
 * How far a laying of `parts` that `carry` brought came by what
 * `read` answers of its record, or nothing where that is none of it.
 */
function stoodBy(
	read: () => string | undefined,
	carry: string,
	parts: readonly Part[],
): PartsStood | undefined {
	let said: unknown;
	try {
		said = JSON.parse(read() ?? "");
	} catch {
		// None was written, one that is no record, or one in a folder
		// that is a link: nothing is remembered.
		return undefined;
	}
	if (!isRecord(said) || said.carry !== carry) return undefined;
	const { next, kept } = said;
	const of = Array.isArray(said.parts) ? said.parts : [];
	if (
		of.length !== parts.length ||
		!parts.every((one, at) => same(one, of[at]))
	) {
		return undefined;
	}
	const stands = standsIn(said.stands);
	if (typeof next !== "number" || !Number.isSafeInteger(next)) return undefined;
	if (next < 1 || next > parts.length || stands === undefined) return undefined;
	if (!Array.isArray(kept) || !kept.every(isStayed)) return undefined;
	const saidOn = (one: Stayed) => ({
		...one,
		why: whySaidOn(one.why, WHY_MOST),
	});
	return {
		next,
		stands: { ...stands, stayed: stands.stayed.map(saidOn) },
		kept: kept.map(saidOn),
	};
}

/**
 * Writes down in `record` how far the laying of `parts` came, whole
 * and flushed to the disk before it answers: the part it speaks of
 * is taken away next. Nothing where no record is kept. Throws, the
 * record before it left as it was, where it would hold more than is
 * read back: a part taken away on a record nothing reads is a part
 * the next laying says never came.
 */
export function remember(
	record: Remembered | undefined,
	parts: readonly Part[],
	stood: PartsStood,
): void {
	if (record === undefined) return;
	const said = { carry: record.carry, parts, ...stood };
	const text = `${JSON.stringify(said)}\n`;
	const bytes = Buffer.byteLength(text);
	if (bytes > RECORD_MOST) {
		throw new Error(
			`its record would hold ${bytes} bytes, and no more than ${RECORD_MOST} are read back`,
		);
	}
	writeWithArrivals(record.scratch, record.name, text, "this laying", true);
}
