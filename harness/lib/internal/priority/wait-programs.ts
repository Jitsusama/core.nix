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
 * So a machine may name them: in the package config,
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
 */

import { createHash } from "node:crypto";
import { readFileSync, statSync } from "node:fs";
import { isAbsolute } from "node:path";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { isRecord } from "../record.ts";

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
 * and this is read where a command is judged, on the harness's thread.
 */
const LARGEST_BYTES = 1024 * 1024;

/** The text of the plain file at `path`, where it is no larger than one is. */
function programText(path: string): Uint8Array {
	const found = statSync(path);
	// A pipe or a device would hold the read for as long as it liked.
	if (!found.isFile() || found.size > LARGEST_BYTES)
		throw new Error(`${path} is no program's text`);
	return readFileSync(path);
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
 * The paths of the programs this machine's setting names whose text
 * here has the sum it names: read anew each time, since a session
 * that landed reads another machine's setting and files.
 */
export function waitProgramsHere(
	load: () => ConfigLoadResult = loadPackageConfigSync,
	textAt: (path: string) => Uint8Array = programText,
): readonly string[] {
	const loaded = load();
	if (!loaded.ok) return [];
	return readWaitPrograms(loaded.config.sections[WAITS_SLUG])
		.filter(({ path, sha256 }) => {
			try {
				return (
					createHash("sha256").update(textAt(path)).digest("hex") === sha256
				);
			} catch {
				// No such file here: the program is not this machine's.
				return false;
			}
		})
		.map(({ path }) => path);
}
