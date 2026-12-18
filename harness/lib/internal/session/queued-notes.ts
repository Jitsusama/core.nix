/**
 * The notes sessions keep of changes they sent to a merge queue, as
 * the files they are.
 *
 * A session notes each change it queues and says it landed once the
 * queue merges it (extensions/review-integration/queued.ts). The note
 * is the session's own, in a file of its own, so a session that ended
 * before its change landed left a line for its person that nobody
 * said. The files are read and written here so that a session still
 * running can find such a note and say the landing with the line it
 * kept (lib/mesh/looks/untold.ts), and the session that wrote one
 * reads it back by the same shape.
 */

import { readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { ChangeRef } from "../../core/review/index.ts";
import { stateDir } from "../paths.ts";
import { writeWhole } from "../write-whole.ts";
import type { SaidNoticeKind } from "./notice-kind.ts";

/** A change sent to a queue, and the line its merge carries. */
export interface Queued {
	readonly change: ChangeRef;
	/** When it was sent, as an ISO time. */
	readonly since: string;
	/** What it means to the session's person, when the merge said. */
	readonly person?: string;
	/** Which of their kinds of notice its landing is, when the merge said. */
	readonly noticeKind?: SaidNoticeKind;
	/** What undoes it, where the merge said a revert is not the whole of it. */
	readonly undo?: string;
	/** What its merge said is known wrong with it (landing-wrong.ts). */
	readonly wrong?: string;
	/**
	 * The checkout its merge was asked from, where its branch is ended
	 * once it lands; none in a note written before branches were.
	 */
	readonly checkout?: string;
}

/** Where every session's notes are kept, a file a session. */
function queuedFolder(): string {
	return join(stateDir("review"), "queued");
}

/** A session's id as its file is named. */
export function queuedName(session: string): string {
	return session.replace(/[^A-Za-z0-9-]/g, "_");
}

/** Where `session` keeps what it queued. */
export function queuedFile(session: string): string {
	return join(queuedFolder(), `${queuedName(session)}.json`);
}

function isQueued(value: unknown): value is Queued {
	if (typeof value !== "object" || value === null) return false;
	const { change, since } = value as Record<string, unknown>;
	return (
		typeof since === "string" &&
		typeof change === "object" &&
		change !== null &&
		typeof (change as Record<string, unknown>).label === "string"
	);
}

/** What `file` holds of changes queued and not yet seen to land. */
export function queuedIn(file: string): Queued[] {
	try {
		const read: unknown = JSON.parse(readFileSync(file, "utf8"));
		return Array.isArray(read) ? read.filter(isQueued) : [];
	} catch {
		// Nothing queued yet, or a file a crash cut short: nothing to watch.
		return [];
	}
}

/** Keep `list` in `file`, whole, or no file once it holds nothing. */
export function keepQueuedIn(file: string, list: readonly Queued[]): void {
	if (list.length === 0) rmSync(file, { force: true });
	else writeWhole(file, JSON.stringify(list));
}

/** A note a session left, and the file that keeps it. */
export interface LeftNote {
	readonly file: string;
	readonly note: Queued;
}

/** The notes every session keeps, with whose each is, by its file's name. */
function everyNote(): (LeftNote & { readonly name: string })[] {
	const folder = queuedFolder();
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// No session has queued anything on this machine.
		return [];
	}
	return names
		.filter((name) => name.endsWith(".json"))
		.flatMap((name) => {
			const file = join(folder, name);
			return queuedIn(file).map((note) => ({
				file,
				note,
				name: name.slice(0, -".json".length),
			}));
		});
}

/**
 * The note kept of the change labelled `label`, and whether the
 * session that keeps it is among `live`: none where no session noted
 * it. A live session's note is its own to say; one whose session is
 * gone is anybody's.
 */
export function noteOf(
	label: string,
	live: ReadonlySet<string>,
): (LeftNote & { readonly kept: boolean }) | undefined {
	const names = new Set([...live].map(queuedName));
	const wanted = label.trim().toLowerCase();
	const found = everyNote().filter(
		(one) => one.note.change.label.trim().toLowerCase() === wanted,
	);
	const [left] = found.filter((one) => !names.has(one.name));
	const [held] = found.filter((one) => names.has(one.name));
	if (held) return { file: held.file, note: held.note, kept: true };
	return left ? { file: left.file, note: left.note, kept: false } : undefined;
}

/** Take the note of `label` out of `file`, once another has said its landing. */
export function dropNote(file: string, label: string): void {
	keepQueuedIn(
		file,
		queuedIn(file).filter((one) => one.change.label !== label),
	);
}
