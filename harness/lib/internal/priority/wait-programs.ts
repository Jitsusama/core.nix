/**
 * The programs a machine's setting names as only waiting.
 *
 * A script is refused as a wait by every reader here, since what it
 * runs can't be read from the command that names it. Some scripts are
 * a machine's own way to wait on work that runs elsewhere, though, and
 * a session with only such a wait out was held to its machine (on 16
 * December, eighteen of the waits out across the cloud were one such
 * script, waiting on a run another machine made).
 *
 * So a machine may name them: in the home folder's own package config
 * (`../workplace/own-config.ts`), which no fenced command writes,
 *
 * ```json
 * { "sections": { "waits": { "programs": [
 *   { "path": "/abs/wait.sh", "sha256": "..." }
 * ] } } }
 * ```
 *
 * A program counts only where the file at that path on this machine
 * has the sum this machine's setting gives it. A command naming it is
 * run again where a session lands only if that machine's own setting
 * names the path and its file there has that setting's sum: a record
 * carries no sum, so two machines that name one path with different
 * texts each run their own. Nothing is named by default, and whoever
 * names one says by it that what the program waits on reaches the
 * machine a session lands on.
 *
 * What is run again is the text that was read and summed, handed to
 * bash as its words: the path is opened once, so whoever can write
 * the file can't change it between the sum and the run. A setting
 * read from a config home a command may name, or a file read twice,
 * would let a fenced command choose what runs unasked.
 */

import { createHash } from "node:crypto";
import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { isAbsolute } from "node:path";
import type { ConfigLoadResult } from "../config/loader.ts";
import { isRecord } from "../record.ts";
import { ownConfig } from "../workplace/own-config.ts";

/** The section of the package config this reads. */
export const WAITS_SLUG = "waits";

/** A program named as only waiting, and the sum its text must have. */
export interface WaitProgram {
	readonly path: string;
	readonly sha256: string;
}

/** A path a command can name as one plain word. */
const PLAIN_PATH = /^\/[\w./-]+$/;

/** A SHA-256 sum as hex. */
const SUM = /^[0-9a-f]{64}$/;

/**
 * The largest file read as a program: a wait script is a few lines,
 * this is read where a command is judged, on the harness's thread,
 * and its text is handed to bash as one word of a command, which a
 * system holds to 128 KiB however its quotes are written out.
 */
export const LARGEST_PROGRAM_BYTES = 16 * 1024;

/**
 * How a program is opened: to read, and without waiting, so a pipe
 * laid where one goes opens at once and is asked what it is before a
 * byte is read.
 */
const WITHOUT_WAITING = constants.O_RDONLY | constants.O_NONBLOCK;

/**
 * The bytes of the plain file at `path`, where it is no larger than a
 * program is: opened once, and what opened is what is asked and read,
 * so nothing laid there after the asking is read in its place. A file
 * on a mount that answers nothing holds this as it holds any read.
 */
export function programBytes(path: string): Uint8Array {
	const file = openSync(path, WITHOUT_WAITING);
	try {
		// A pipe or a device would hold the read for as long as it liked.
		if (!fstatSync(file).isFile())
			throw new Error(`${path} is no program's text`);
		// One byte past the most, so a file that grew is told from one
		// that fits.
		const bytes = new Uint8Array(LARGEST_PROGRAM_BYTES + 1);
		let read = 0;
		while (read < bytes.length) {
			const more = readSync(file, bytes, read, bytes.length - read, null);
			if (more === 0) break;
			read += more;
		}
		if (read > LARGEST_PROGRAM_BYTES)
			throw new Error(`${path} is larger than a program's text`);
		return bytes.subarray(0, read);
	} finally {
		closeSync(file);
	}
}

/** Bytes as the text bash is handed, or nothing where they are none. */
function textOf(bytes: Uint8Array): string | undefined {
	try {
		const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
		// A word of a command ends at its first NUL.
		return text.includes("\0") ? undefined : text;
	} catch {
		return undefined;
	}
}

/**
 * The programs `section` names. One written wrong is left out rather
 * than refused: this is read as a command is handed to the background,
 * where nothing can be said, and a program left out only keeps its
 * wait held as it was.
 */
export function readWaitPrograms(section: unknown): readonly WaitProgram[] {
	if (!isRecord(section) || !Array.isArray(section.programs)) return [];
	const programs: WaitProgram[] = [];
	for (const entry of section.programs) {
		if (!isRecord(entry)) continue;
		const { path, sha256 } = entry;
		if (typeof path !== "string" || typeof sha256 !== "string") continue;
		if (!isAbsolute(path) || !PLAIN_PATH.test(path) || !SUM.test(sha256))
			continue;
		programs.push({ path, sha256 });
	}
	return programs;
}

/**
 * The text of the program at `path`, where this machine's own setting
 * names that path and its file here has the sum the setting gives it;
 * nothing otherwise. The setting and the file are read anew each
 * time, since a session that landed reads another machine's, and the
 * file once: the text given back is the text that was summed. Only
 * the program asked for is read, whatever else the setting names.
 */
export function waitProgramHere(
	path: string,
	load: () => ConfigLoadResult = ownConfig,
	bytesAt: (path: string) => Uint8Array = programBytes,
): string | undefined {
	const loaded = load();
	if (!loaded.ok) return undefined;
	const sums = readWaitPrograms(loaded.config.sections[WAITS_SLUG])
		.filter((program) => program.path === path)
		.map(({ sha256 }) => sha256);
	if (sums.length === 0) return undefined;
	try {
		const bytes = bytesAt(path);
		const sum = createHash("sha256").update(bytes).digest("hex");
		return sums.includes(sum) ? textOf(bytes) : undefined;
	} catch {
		// No such file here: the program is not this machine's.
		return undefined;
	}
}
