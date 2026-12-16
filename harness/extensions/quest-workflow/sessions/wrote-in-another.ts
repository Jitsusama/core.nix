/**
 * Whether the person wrote in a session on a hypha other than the one
 * that closes it.
 *
 * A hypha a cell asked for is held as theirs where a line of their
 * own stands in the closing session's log (../verbs/seal-asked.ts).
 * Work they took up by writing in another session on the hypha still
 * closed on a session's word, so the logs of its other sessions are
 * read as it closes too: each session its record lists as this
 * machine reads it, and each another machine keeps beside its README
 * (lib/internal/quest/sessions/seat-sessions.ts).
 *
 * A session whose log is not on this machine, or can't be read there,
 * says nothing either way, and what can't be read is theirs. On a
 * worker machine's 85 open hyphae that cells asked for, on 16
 * December, one listed a session it had no log of.
 *
 * No mark is kept of a session they wrote in. One could not be told
 * from a session not yet read, so every session with no line of
 * theirs, which is most, would be read all the same. A log is read
 * whole once instead, and again only once it has grown: this process
 * keeps what each said and how long it was. One that held a line of
 * theirs is never read again.
 *
 * A log is read as the session that wrote it reads its own
 * (lib/internal/session/person-behind.ts), but for the words this
 * process's start was handed, which are no other session's: what a
 * start handed that session is in its log.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import {
	ATTACHMENTS_FOLDER,
	SEAT_SESSIONS_ATTACHMENT,
} from "../../../lib/core/internal/quest/record.ts";
import { sessionsDir } from "../../../lib/internal/paths.ts";
import { readSeatSessions } from "../../../lib/internal/quest/sessions/seat-sessions.ts";
import { indexSessionFiles } from "../../../lib/internal/quest/sessions/session-liveness.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { personSpokeIn } from "../../../lib/internal/session/person-behind.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import type { QuestSession } from "../../../lib/quest/index.ts";

/**
 * What a hypha's other sessions say of the person: they `wrote` in
 * one, or one is `unread`, its log not on this machine to say.
 */
export type WroteInAnother = "wrote" | "unread";

/** What starts and ends the name of a file a machine keeps its sessions in. */
const KEPT_BESIDE = { opens: "sessions-from-", ends: ".json" } as const;

/** What a log said when this process last read it whole, and its length then. */
const READ = new Map<string, { readonly bytes: number; wrote: boolean }>();

/**
 * The ids of the sessions other machines keep beside the README at
 * `questDir`, or nothing where a file of them is there and can't be
 * read: it may name a session they wrote in.
 */
function keptBeside(questDir: string): string[] | undefined {
	let names: string[];
	try {
		names = readdirSync(join(questDir, ATTACHMENTS_FOLDER));
	} catch {
		// No folder beside the README: no machine keeps sessions there.
		return [];
	}
	const ids: string[] = [];
	for (const name of names) {
		if (!SEAT_SESSIONS_ATTACHMENT.test(`${ATTACHMENTS_FOLDER}/${name}`)) {
			continue;
		}
		const machine = name.slice(
			KEPT_BESIDE.opens.length,
			-KEPT_BESIDE.ends.length,
		);
		try {
			const kept = readSeatSessions(questDir, machine);
			ids.push(...(kept?.sessions ?? []).map((one) => one.id));
		} catch {
			// There and not to be opened: what it names is not known.
			return undefined;
		}
	}
	return ids;
}

/**
 * The entries of the log at `path` a line of the person's is read
 * from, or nothing where it is no file that can be read. What a
 * model and its tools said is left out, which is most of a log and
 * holds no line of theirs; a line cut short, as a log's last may be,
 * is passed over.
 */
function entriesIn(path: string): unknown[] | undefined {
	let text: string;
	try {
		text = readFileSync(path, "utf8");
	} catch {
		// Gone since it was listed, or not this account's to read.
		return undefined;
	}
	const entries: unknown[] = [];
	for (const line of text.split("\n")) {
		if (line === "") continue;
		let entry: unknown;
		try {
			entry = JSON.parse(line);
		} catch {
			// A line cut short holds no entry.
			continue;
		}
		const others =
			isRecord(entry) &&
			entry.type === "message" &&
			!(isRecord(entry.message) && entry.message.role === "user");
		if (!others) entries.push(entry);
	}
	return entries;
}

/**
 * Whether the log at `path` holds a line of the person's own, or
 * nothing where it can't be read. Read whole the first time, and
 * after that only once it has grown.
 */
function wroteIn(path: string): boolean | undefined {
	const kept = READ.get(path);
	if (kept?.wrote === true) return true;
	let bytes: number;
	try {
		const stats = statSync(path);
		if (!stats.isFile()) return undefined;
		bytes = stats.size;
	} catch {
		// Gone since it was listed: it says nothing now.
		return undefined;
	}
	if (kept?.bytes === bytes) return kept.wrote;
	const entries = entriesIn(path);
	if (entries === undefined) return undefined;
	// With a node to ask of a start, a log that keeps no start says
	// nothing by its first line, as its own session reads it.
	const wrote = personSpokeIn(entries, [], workerSocket() !== undefined);
	READ.set(path, { bytes, wrote });
	return wrote;
}

/**
 * What the sessions on the hypha at `questDir` other than `closing`
 * say of the person: that they wrote in one, by its log on this
 * machine; else that one can't be read, its log not here or not to be
 * read, or a file naming another machine's sessions not to be opened;
 * else nothing. `listed` is its record's sessions as this machine
 * reads them.
 */
export function wroteInAnother(
	questDir: string,
	listed: readonly QuestSession[],
	closing: string | undefined,
): WroteInAnother | undefined {
	const beside = keptBeside(questDir);
	const others = new Set(
		[...listed.map((one) => one.id), ...(beside ?? [])].filter(
			(id) => id !== closing,
		),
	);
	let unread = beside === undefined;
	if (others.size === 0) return unread ? "unread" : undefined;
	const logs = indexSessionFiles(sessionsDir());
	for (const id of others) {
		const log = logs.get(id);
		const wrote = log === undefined ? undefined : wroteIn(log);
		if (wrote === true) return "wrote";
		if (wrote === undefined) unread = true;
	}
	return unread ? "unread" : undefined;
}
