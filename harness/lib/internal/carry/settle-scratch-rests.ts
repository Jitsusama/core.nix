/**
 * What a landing's word gives the machine a session left to rest a
 * letting-go on (harness/lib/internal/carry/settle-scratch.ts): one
 * judgement of two records, the carry's done file here and what the
 * landing said home, which reads no disk.
 *
 * The word rests a letting-go only where it is of this session
 * arrived whole from this machine, stamped as a harness stamps and no
 * earlier than the done file, and says the scratch was laid whole
 * and its archive taken by name, bytes and SHA-256; and the done
 * file names that one archive, nothing that stayed and is needed,
 * and no part that crossed ahead. Where the done file names the
 * parts the scratch went in and no archive (scratch-parts.ts), the
 * word rests one only where it says every part was taken, as the
 * one sum of them the done file's own list comes to
 * (scratch-parts-taken.ts). Every other reading says why it rests
 * nothing, in a line whoever asked can act on.
 *
 * The word is a claim a fenced command of the hypha can write on the
 * machine landed on. What it names is still to be held against this
 * machine's own copy of the archive, or its own parts, which is
 * what ties it to bytes.
 */

import { isMachineName } from "../machine/machine.ts";
import { isRecord } from "../record.ts";
import { CLOCKS_DIFFER_MS } from "./arrival-home.ts";
import { WRITTEN_AT } from "./beside-record.ts";
import { sameMachine } from "./carried-join.ts";
import type { Handover } from "./handover.ts";
import { packedSaidIn } from "./scratch-goes.ts";
import { type ArchiveSaid, quoted } from "./scratch-held.ts";
import { archiveNamedIn } from "./scratch-laid.ts";
import { partsNamedIn } from "./scratch-parts.ts";
import {
	type PartsTaken,
	partsSummed,
	partsTakenIn,
} from "./scratch-parts-taken.ts";
import { archiveIn, laidWhole } from "./scratch-taken.ts";

/** A SHA-256 as a record writes one. */
const SUM = /^[0-9a-f]{64}$/;

/** What a landing's word gives a letting-go to rest on. */
export type Rests = {
	/** The machine the session landed on, as its node was proved. */
	readonly on: string;
} & (
	| {
			/** The archive that machine held against the scratch it laid, and took. */
			readonly taken: ArchiveSaid & { readonly at: string };
	  }
	| {
			/**
			 * The parts that machine counted, laid and took, as one sum,
			 * which is the sum of the parts this carry's done file names.
			 */
			readonly partsTaken: PartsTaken;
	  }
);

/**
 * Whether `handed` reads as what a landing's node hands: the machine
 * it landed on, by a machine's name, and its arrival's word, a
 * record. What it says is judged by {@link restsOn}.
 */
export function isHanded(
	handed: unknown,
): handed is { on: string; arrival: Record<string, unknown> } {
	return (
		isRecord(handed) && isMachineName(handed.on) && isRecord(handed.arrival)
	);
}

/**
 * Why what the done file `whose` says stayed keeps the scratch: the
 * first path it says stayed and is needed, or how many it only
 * counts. Nothing where it says none, or `said` is nothing.
 */
export function neededIn(
	said: ReturnType<typeof packedSaidIn>,
	whose: string,
): string | undefined {
	const [first] = said?.stayed.filter((one) => one.needed) ?? [];
	if (first !== undefined) {
		return `${whose} says ${quoted(first.path)} stayed here and is needed, so this machine holds the only copy of it.`;
	}
	return said !== undefined && said.stayedNeeded > 0
		? `${whose} counts ${said.stayedNeeded} needed that stayed here without naming them, so this machine holds the only copy of each.`
		: undefined;
}

/** When `at` says, as a harness writes a time, or nothing where it is none. */
function writtenAt(at: unknown): number | undefined {
	return typeof at === "string" && WRITTEN_AT.test(at)
		? Date.parse(at)
		: undefined;
}

/**
 * `path` as it lies in a scratch, a folder's without its slash; or
 * nothing where it names the scratch itself, starts at the disk's
 * top, or holds a step that is empty, `.` or `..`. A record's word
 * is only ever held against the names a scratch's own folder gives,
 * so one that leads elsewhere would match none and keep nothing.
 */
export function placedIn(path: string): string | undefined {
	const placed = path.replace(/\/+$/, "");
	const steps = placed.split("/");
	return steps.some((step) => step === "" || step === "." || step === "..")
		? undefined
		: placed;
}

/**
 * The files a landing's word of its `scratch`, one laid whole, says
 * it left unlaid where a newer one stood, as they lie in a scratch;
 * nothing where one of them can't be placed in it.
 */
export function unlaidIn(scratch: unknown): readonly string[] | undefined {
	const stayed = isRecord(scratch) ? scratch.stayed : undefined;
	if (!Array.isArray(stayed)) return undefined;
	const paths: string[] = [];
	for (const one of stayed) {
		const path = isRecord(one) ? one.path : undefined;
		const placed = typeof path === "string" ? placedIn(path) : undefined;
		if (placed === undefined) return undefined;
		paths.push(placed);
	}
	return paths;
}

/**
 * What `handed`, a landing's word of the carry `done` from the
 * machine `here`, gives a letting-go to rest on, or why it gives
 * none. The archive it names is still to be held against this
 * machine's own copy.
 */
export function restsOn(
	done: Handover,
	handed: unknown,
	here: string,
): Rests | { readonly why: string } {
	if (!isHanded(handed)) {
		return { why: "What was handed names no machine and its arrival." };
	}
	const { on, arrival } = handed;
	if (arrival.session !== done.session || arrival.whole !== true) {
		return {
			why: `What ${on} said isn't that this session arrived there whole.`,
		};
	}
	if (typeof arrival.from !== "string" || !sameMachine(arrival.from, here)) {
		return {
			why: `What ${on} said doesn't name this machine as the one the session came from, as a harness from before this doesn't.`,
		};
	}
	const came = writtenAt(arrival.at);
	const left = Date.parse(String(done.at));
	if (came === undefined || !Number.isFinite(left)) {
		return {
			why: `What ${on} said, or this carry's done file, bears no time as a harness writes one, so which carry the word is of can't be told.`,
		};
	}
	if (!(left <= came + CLOCKS_DIFFER_MS)) {
		return {
			why: `What ${on} said is stamped before this carry's done file was written, so it is of an earlier carry.`,
		};
	}
	if (!laidWhole(arrival.scratch)) {
		return { why: `${on} doesn't say the scratch was laid whole there.` };
	}
	if (unlaidIn(arrival.scratch) === undefined) {
		return {
			why: `${on} names a file it left unlaid in no way that places it in this scratch, so which entry holds it can't be told.`,
		};
	}
	if (typeof partsNamedIn(done) === "object" && !archiveNamedIn(done)) {
		const partsTaken = inPartsOn(done, on, arrival.scratchPartsTaken);
		return typeof partsTaken === "string"
			? { why: partsTaken }
			: { on, partsTaken };
	}
	const taken = archiveIn(arrival.scratchTaken);
	const shaped =
		taken !== undefined &&
		SUM.test(taken.sha256) &&
		writtenAt(taken.at) !== undefined;
	if (taken === undefined || !shaped) {
		return {
			why: `${on} doesn't say it held the archive against the scratch it laid and took it away, by its bytes and SHA-256 and when, so nothing says the scratch is whole there.`,
		};
	}
	const { scratch } = done;
	if (isRecord(scratch) && scratch.ahead !== undefined) {
		return {
			why: "Part of the scratch crossed ahead of the carry, and nothing here holds that part against what landed.",
		};
	}
	const name = archiveNamedIn(done);
	if (name === undefined) {
		return {
			why: "This carry's done file names no one archive the scratch went in, nor parts as a carry writes them, so none can be held against what landed.",
		};
	}
	if (name !== taken.file) {
		return {
			why: `${on} took an archive of another name than this carry's done file gives its own.`,
		};
	}
	const needed = neededHere(done);
	return needed === undefined ? { on, taken } : { why: needed };
}

/**
 * Why what the done file `done` says stayed on this machine keeps
 * its scratch: that it doesn't say, or what it says is needed.
 */
function neededHere(done: Handover): string | undefined {
	const said = packedSaidIn(done.scratch);
	if (said === undefined) {
		return "This carry's done file doesn't say what of the scratch stayed here, so whether something needed did can't be told.";
	}
	return neededIn(said, "This carry's done file");
}

/**
 * What `said`, the word of the machine `on` of the parts it took,
 * gives a letting-go of the carry `done`, whose done file names
 * parts and no archive: that word, where it is the one sum the done
 * file's own list of parts comes to, or why it gives none.
 */
function inPartsOn(
	done: Handover,
	on: string,
	said: unknown,
): PartsTaken | string {
	const { scratch } = done;
	if (isRecord(scratch) && scratch.ahead !== undefined) {
		return "Part of the scratch crossed ahead of the carry, and nothing here holds that part against what landed.";
	}
	const taken = partsTakenIn(said);
	if (taken === undefined) {
		return `${on} doesn't say that one laying there counted every part of the scratch against its done file, laid each and took it away, as one sum of them and when, so nothing says the scratch is whole there.`;
	}
	const parts = partsNamedIn(done);
	const own = typeof parts === "object" ? partsSummed(parts) : undefined;
	const one =
		own !== undefined &&
		own.parts === taken.parts &&
		own.bytes === taken.bytes &&
		own.sha256 === taken.sha256;
	if (!one) {
		return `${on} took other parts, by their count, their bytes or the sum of their sums, than this carry's done file names.`;
	}
	return neededHere(done) ?? taken;
}
