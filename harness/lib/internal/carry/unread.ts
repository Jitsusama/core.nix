/**
 * A carry's record that is there and can't be read, as one error.
 *
 * An asker for whom a record read as not there would have something
 * lost says it is sure, and the read throws (record-reads.ts). What
 * it throws is this: where the record lies and the kernel's code as
 * data, and words that hold neither a path nor anything a file says.
 * What lies under a quest's scratch is named by whatever writes
 * there, a command fenced to that quest among them, so words that
 * held a path would carry that command's text wherever the words
 * are shown. Whoever shows the path writes it with its breaks as
 * codes (unread-said.ts).
 *
 * A look refused for want of a right (EACCES) was refused by a
 * folder above the name looked for, and that folder is where the
 * error lies: the name holds the session's id and need not be
 * there, so one folder that can't be searched would be a place of
 * its own for every session asked of, and none of them the place to
 * mend. What it costs: up to one look for each folder of the path,
 * on a road that has already failed.
 *
 * The code is kept only where it is shaped as the kernel names one,
 * and reads as no code otherwise: what throws may be no kernel's
 * error, and may hold any words as its code.
 *
 * What it costs: the words alone no longer say where. An asker that
 * wants the place reads it here, and says it as it sees fit.
 */

import { lstatSync } from "node:fs";
import { dirname } from "node:path";
import { codeOf } from "./beside-record.ts";

/** What an errno's name looks like, as the kernel's codes are named. */
export const ERRNO = /^E[A-Z0-9]{1,20}$/;

/** What stands for a code that isn't shaped as the kernel names one. */
export const NO_CODE = "no error code";

/** A carry's record at `path` that is there and can't be read. */
export class RecordUnread extends Error {
	override readonly name = "RecordUnread";
	/** Where the record lies: a name whatever writes there chose. */
	readonly path: string;
	/** The kernel's code for the failure, or {@link NO_CODE}. */
	readonly code: string;

	/**
	 * One for the record at `path`, which failed with `code`; `what`
	 * names the record in its words where "record" says too little.
	 */
	constructor(path: string, code: string | undefined, what = "record") {
		const known = code !== undefined && ERRNO.test(code) ? code : NO_CODE;
		super(`a carry's ${what} can't be read: ${known}`);
		this.path = path;
		this.code = known;
	}
}

/** The kernel's code for a look or a read refused for want of a right. */
const REFUSED = "EACCES";

/**
 * The error for the record at `path`, whose look or read threw
 * `error`: at `path`, or where a right was wanting, at the place
 * that refused ({@link refusedAt}).
 */
export function unreadAt(path: string, error: unknown): RecordUnread {
	const code = codeOf(error);
	return new RecordUnread(code === REFUSED ? refusedAt(path) : path, code);
}

/**
 * The place that refused a look at `path`, or a read of it: the
 * nearest of `path` and the folders above it that can itself be
 * looked at. That is `path` where it was its own read that was
 * refused, and otherwise the folder that can't be searched. Where
 * a look fails any other way, or none succeeds, it is `path`: the
 * folder was mended since, or nothing here can say which it is.
 */
function refusedAt(path: string): string {
	let at = path;
	let look = lookAt(at);
	while (look === "refused" && dirname(at) !== at) {
		at = dirname(at);
		look = lookAt(at);
	}
	return look === "seen" ? at : path;
}

/** How a look at `path` ends: seen, refused for want of a right, or failed. */
function lookAt(path: string): "seen" | "refused" | "failed" {
	try {
		lstatSync(path);
		return "seen";
	} catch (error) {
		// Any failure but a refusal says nothing of a folder above.
		return codeOf(error) === REFUSED ? "refused" : "failed";
	}
}
