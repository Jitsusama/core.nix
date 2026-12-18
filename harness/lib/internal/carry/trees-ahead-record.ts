/**
 * What a machine writes down of the trees it cut ahead for a
 * session (trees-ahead-cut.ts): one file a session, each tree with
 * its place, its commit, its bytes and when, for whoever counts
 * the disk and for the ask that takes away what is named no more.
 *
 * A record stands only while a tree it names does. One that would
 * name no tree is taken away rather than written, with the folders
 * it leaves empty, so an ask that cuts nothing leaves no file, and
 * the records a machine holds are never more than the trees that
 * stand cut ahead on it (trees-ahead-kept.ts).
 */

import { mkdirSync, rmdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";
import { WRITING, writeWhole } from "../write-whole.ts";

/** The most of a record of trees cut ahead that is read. */
const RECORD_BYTES = 1024 * 1024;

/** One tree cut ahead, as this machine writes it down. */
export interface CutAhead {
	readonly path: string;
	/** The commit it was cut at. */
	readonly cut: string;
	/** The bytes of the files it was cut with. */
	readonly bytes: number;
	/** When, as `Date.toISOString` says it. */
	readonly at: string;
}

/**
 * The trees the record at `file` says were cut ahead for a session;
 * none where it was never written or can't be read as one, since a
 * tree is taken away only by what its own mark says.
 */
export function cutAheadRead(file: string): readonly CutAhead[] {
	const text = readPlain(file, RECORD_BYTES);
	if (text === undefined) return [];
	let read: unknown;
	try {
		read = JSON.parse(text);
	} catch {
		// No record a cut wrote: nothing is remembered.
		return [];
	}
	if (!isRecord(read) || !Array.isArray(read.trees)) return [];
	return read.trees.flatMap((one: unknown): CutAhead[] => {
		if (!isRecord(one)) return [];
		const { path, cut, bytes, at } = one;
		return typeof path === "string" &&
			typeof cut === "string" &&
			typeof bytes === "number" &&
			typeof at === "string"
			? [{ path, cut, bytes, at }]
			: [];
	});
}

/**
 * Takes away the record at `file` and the folders above it that it
 * leaves empty, the one a whole write is made in among them.
 */
export function cutAheadForgotten(file: string): void {
	rmSync(file, { force: true });
	const hypha = dirname(file);
	for (const folder of [join(hypha, WRITING), hypha, dirname(hypha)]) {
		try {
			rmdirSync(folder);
		} catch (error) {
			// Never made, which a write that made none leaves; else another
			// session's record still lies there, and so above it.
			if (errnoOf(error) !== "ENOENT") return;
		}
	}
}

/**
 * Writes down at `file` that `trees` stand cut ahead for `session`;
 * where none does, the record is taken away.
 */
export function cutAheadWritten(
	file: string,
	session: string,
	trees: readonly CutAhead[],
): void {
	if (trees.length === 0) {
		cutAheadForgotten(file);
		return;
	}
	mkdirSync(dirname(file), { recursive: true });
	writeWhole(file, `${JSON.stringify({ session, trees })}\n`);
}
