/**
 * Each recall kept as one line in its day's file, so a day's count of
 * context found in the network is read from a record and not judged
 * from messages.
 *
 * The measure it serves: context a cell lacked that the records
 * answered, or that it then asked of the cell they named, against
 * context questions put to a hub. A line holds who asked, the need's
 * words, and each record found with the cells on its quest then; never
 * a passage, so nothing a cell wrote is copied into the mesh's folder.
 * The files go with the week the mesh keeps its needs (retention.ts).
 */

import { readdirSync, rmSync } from "node:fs";
import { appendFile, mkdir } from "node:fs/promises";
import { join } from "node:path";

/** One record a recall found, and who was on its quest then. */
export interface RecallFound {
	/** The quest's id. */
	readonly hypha: string;
	/** The live cells on it, by address; none where its cells have ended. */
	readonly cells: readonly string[];
}

/** A recall as it is kept. */
export interface RecallKept {
	readonly asker: string;
	/** When it was asked, in milliseconds. */
	readonly at: number;
	readonly words: readonly string[];
	/** The records found, best first; empty where none holds it. */
	readonly found: readonly RecallFound[];
	/** How many quests' records were read for it. */
	readonly read: number;
	/**
	 * What asked: the tool itself, or a need, which is answered from
	 * the records where the network had no live cell for it, and beside
	 * the cell it went to where one word alone found that cell.
	 */
	readonly by: "recall" | "need";
}

/** A UTC day, which a recalls file holds. */
const DAY_MS = 24 * 60 * 60 * 1000;

/** The folder under the mesh's that holds a day's recalls each. */
const FOLDER = "recalls";

/** The day's recalls file in `dir`, by the UTC day of `at`. */
export function recallsFile(dir: string, at: number): string {
	return join(dir, FOLDER, `${new Date(at).toISOString().slice(0, 10)}.jsonl`);
}

/**
 * Adds a recall to its day's file, one line each. A line is far under
 * what one append writes whole, so sessions keeping recalls at once
 * never interleave.
 */
export async function keepRecall(dir: string, kept: RecallKept): Promise<void> {
	await mkdir(join(dir, FOLDER), { recursive: true });
	await appendFile(recallsFile(dir, kept.at), `${JSON.stringify(kept)}\n`);
}

/**
 * Lets go of the recalls files in `dir` whose whole UTC day ended
 * before `before`, leaving anything else in the folder.
 */
export function forgetRecalls(dir: string, before: number): void {
	const folder = join(dir, FOLDER);
	let files: string[];
	try {
		files = readdirSync(folder);
	} catch {
		// No recall kept yet: nothing to let go of.
		return;
	}
	for (const file of files) {
		const day = /^(\d{4}-\d{2}-\d{2})\.jsonl$/.exec(file)?.[1];
		if (day === undefined) continue;
		if (Date.parse(`${day}T00:00:00Z`) + DAY_MS <= before) {
			rmSync(join(folder, file), { force: true });
		}
	}
}
