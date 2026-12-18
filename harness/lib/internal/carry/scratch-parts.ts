/**
 * The parts a scratch past one archive's bounds goes in, as a done
 * file names them.
 *
 * A scratch that fits one archive goes in it, beside its done file,
 * by the share (scratch-packed.ts). One past those bounds goes whole
 * all the same: in parts, each a tar as the archive is, closed at
 * {@link PART_BOUNDS} with a file larger than a part alone in one of
 * its own. They lie outside the handover, under `bulk/<the machine
 * left>/` right in the scratch, which the share never reads: the
 * node takes them by a road of its own, a part at a time, straight
 * to the machine the session lands on, once the session is started
 * there: each lands with the sum its done file says, and they are
 * laid once all have (scratch-late-parts.ts).
 *
 * The done file then says `scratch.parts` and no `scratch.file`:
 * each part's name, its bytes and the SHA-256 of them. It crosses
 * first, by the handover, so the machine a part lands on takes one
 * only where a done file it already holds names it. A done file is
 * a fenced command's to write too, so only the names a carry of its
 * session writes are taken, in their order, and a list out of that
 * shape names no part at all.
 */

import { join } from "node:path";
import { isRecord } from "../record.ts";
import type { Handover } from "./handover.ts";
import { BULK } from "./scratch-goes.ts";

/** One part: its name in the parts' folder, its bytes and their sum. */
export interface Part {
	readonly file: string;
	readonly bytes: number;
	/** The SHA-256 of its bytes, in lower-case hex. */
	readonly sha256: string;
}

/**
 * What a part is closed at: its bytes, which one file alone may
 * pass, and its entries.
 */
export const PART_BOUNDS = { bytes: 1024 ** 3, entries: 16_384 } as const;

/** The most parts a done file names: a scratch of four tebibytes. */
export const PARTS_MOST = 4096;

/** A SHA-256 as a done file says one. */
const SUM = /^[0-9a-f]{64}$/;

/**
 * The folder the parts of a scratch that left `machine` lie in,
 * under the scratch at `scratch`: on the machine it left, and by
 * the same name where it lands.
 */
export function partsFolderOf(scratch: string, machine: string): string {
	return join(scratch, BULK, machine);
}

/** The name of part `n`, counted from one, of `session`'s scratch. */
export function scratchPartOf(session: string, n: number): string {
	return `${session}.scratch.${n}.tar`;
}

/** `said` as the part named `file`, or nothing where it isn't one. */
function partIn(said: unknown, file: string): Part | undefined {
	if (!isRecord(said) || said.file !== file) return undefined;
	const { bytes, sha256 } = said;
	if (typeof bytes !== "number" || !Number.isSafeInteger(bytes)) {
		return undefined;
	}
	if (bytes <= 0 || typeof sha256 !== "string" || !SUM.test(sha256)) {
		return undefined;
	}
	return { file, bytes, sha256 };
}

/**
 * The parts `handover` says its scratch went in, in their order; or
 * why its list is none a carry writes, so no part of it is taken;
 * or nothing where it names none.
 */
export function partsNamedIn(
	handover: Handover,
): readonly Part[] | string | undefined {
	const { scratch } = handover;
	if (!isRecord(scratch)) return undefined;
	const named = (n: number) => scratchPartOf(handover.session, n);
	return partsListed(scratch.parts, named, "its done file");
}

/**
 * `parts` as the list of parts `file` says, in their order, each
 * under the name `named` gives its place counted from one; or why
 * the list is none a carry writes; or nothing where it names none.
 */
export function partsListed(
	parts: unknown,
	named: (n: number) => string,
	file: string,
): readonly Part[] | string | undefined {
	if (parts === undefined) return undefined;
	if (!Array.isArray(parts)) return `${file} names parts in no list`;
	if (parts.length === 0) return undefined;
	if (parts.length > PARTS_MOST) {
		return `${file} names ${parts.length} parts, and a carry writes ${PARTS_MOST} at most`;
	}
	const listed: Part[] = [];
	for (const [at, said] of parts.entries()) {
		const part = partIn(said, named(at + 1));
		if (part === undefined) {
			return `${file} names part ${at + 1} as no carry writes one`;
		}
		listed.push(part);
	}
	return listed;
}
