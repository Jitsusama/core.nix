/**
 * Whether the person wrote in a session on a hypha other than the one
 * that closes it.
 *
 * A hypha a cell asked for is held as theirs where a line of their
 * own stands in the closing session's log
 * (extensions/quest-workflow/verbs/seal-asked.ts).
 * Work they took up by writing in another session on the hypha still
 * closed on a session's word, so the logs of its other sessions are
 * read as it closes too: each session its record lists as this
 * machine reads it, and each another machine keeps beside its README
 * (seat-sessions.ts).
 *
 * A session whose log is not on this machine, or can't be read there,
 * says nothing either way, and what can't be read is theirs. A hypha
 * a cell asked for is held by less ({@link unansweredInAnother}): by
 * a session of it other than the one that closes it only where the
 * newest line they typed there has no finished reply, as the closing
 * session's own log is read (../../session/line-unanswered.ts), since
 * a line that had its reply is delivered (VV0WMB's ruling b20f55a8). On a
 * worker machine's 85 open hyphae that cells asked for, on 16
 * December, one listed a session it had no log of. For such a hypha
 * a session whose log another machine keeps is read by the one word
 * that machine says of it beside the README, where that word is
 * believed, and says nothing only where none is (./lines-said.ts).
 *
 * No mark is kept of a session they wrote in. One could not be told
 * from a session not yet read, so every session with no line of
 * theirs, which is most, would be read all the same. A log is read
 * whole once instead, and again only once it has grown: this process
 * keeps what each said and how long it was. One that held a line of
 * theirs is never read again.
 *
 * A log is read as this session reads its own
 * (lib/internal/session/person-behind.ts), but for the words this
 * process's start was handed, which are no other session's: what a
 * start handed that session is in its log. Logs past 500 MB stand
 * on worker machines, so one is read a piece at a time and only the
 * kinds of entry that reading goes by are kept: what a user said,
 * what a start handed, what a roll carried, and a reply that says
 * whether the session asked them something, since a line of theirs
 * that only answered it takes nothing up (./only-answered.ts). The
 * rest, most of a log, is told by its bytes and passed over unparsed.
 */

import { closeSync, openSync, readdirSync, readSync, statSync } from "node:fs";
import { join } from "node:path";
import {
	ATTACHMENTS_FOLDER,
	SEAT_SESSIONS_ATTACHMENT,
} from "../../../core/internal/quest/record.ts";
import type { QuestSession } from "../../../quest/types.ts";
import { sessionsDir } from "../../paths.ts";
import { isRecord } from "../../record.ts";
import { type LineWord, lineWordOf } from "../../session/line-unanswered.ts";
import {
	personWroteIn,
	START_ASKED,
	START_HANDED,
} from "../../session/person-behind.ts";
import { ROLLOVER_RECORD } from "../../session/rollover.ts";
import { saidElsewhere, sayLineAtClose } from "./lines-said.ts";
import {
	type AfterAsk,
	type LeftOut,
	newerAsk,
	readForClose,
	replyOnAsk,
	wroteBy,
} from "./only-answered.ts";
import { readSeatSessions } from "./seat-sessions.ts";
import { indexSessionFiles } from "./session-liveness.ts";

/**
 * What a hypha's other sessions say of the person: they `wrote` in
 * one; or wrote in one only words after it asked them something; or
 * one is `unread`, its log not on this machine to say.
 */
export type WroteInAnother = "wrote" | "unread" | AfterAsk;

/** What a log said of the person when it was last read whole. */
interface LogSaid {
	readonly wrote: "wrote" | AfterAsk | undefined;
	/** The lines of theirs left out as answers to its session. */
	readonly leftOut: readonly LeftOut[];
}

/** What starts and ends the name of a file a machine keeps its sessions in. */
const KEPT_BESIDE = { opens: "sessions-from-", ends: ".json" } as const;

/** How much of a log is read at a time. */
const PIECE_BYTES = 1024 * 1024;

/** The kinds of custom entry a line of the person's is read by. */
const READ_BY: readonly string[] = [START_HANDED, ROLLOVER_RECORD];

/**
 * What a log's line holds, as pi writes one, where it may be an entry
 * a line of the person's is read from: a user's message, or a custom
 * entry of a kind in {@link READ_BY}.
 */
const MAY_COUNT = [
	Buffer.from('"role":"user"'),
	...READ_BY.map((kind) => Buffer.from(`"customType":"${kind}"`)),
];

/**
 * What a log's line holds where it is a reply, and where that reply
 * called a tool: one that did ends no run and asks nothing. Quotes
 * inside a reply's words are written escaped, so neither is found
 * in what a reply said.
 */
const REPLY = {
	said: Buffer.from('"role":"assistant"'),
	called: Buffer.from('"type":"toolCall"'),
	went: Buffer.from('"stopReason":"toolUse"'),
} as const;

/** All that is kept of a reply that went on to a tool, which ends no run. */
const WENT_ON = {
	type: "message",
	message: { role: "assistant", stopReason: "toolUse" },
} as const;

/**
 * What a log's line holds where whether a line of the person's had
 * its reply is read from it, beside a reply: a user's message, and
 * what says which words a start handed and who vouched them.
 */
const MAY_BE_TYPED = [
	Buffer.from('"role":"user"'),
	...[START_HANDED, START_ASKED].map((kind) =>
		Buffer.from(`"customType":"${kind}"`),
	),
];

/** The byte that ends a log's line. */
const LINE_END = 0x0a;

/** What a log said when this process last read it whole, and its length then. */
const READ = new Map<string, LogSaid & { readonly bytes: number }>();

/**
 * The ids of the sessions other machines keep beside the README at
 * `questDir`, or nothing where a file of them is there and can't be
 * read as one, or the folder they lie in can't be listed: it may
 * name a session they wrote in.
 */
function keptBeside(questDir: string): string[] | undefined {
	let names: string[];
	try {
		names = readdirSync(join(questDir, ATTACHMENTS_FOLDER));
	} catch (error) {
		// No folder beside the README: no machine keeps sessions there.
		// One that is there and can't be listed may hold a file of them.
		const code = isRecord(error) ? error.code : undefined;
		return code === "ENOENT" || code === "ENOTDIR" ? [] : undefined;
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
		let kept: ReturnType<typeof readSeatSessions>;
		try {
			kept = readSeatSessions(questDir, machine);
		} catch {
			// There and not to be opened: what it names is not known.
			return undefined;
		}
		// Nor where it is a link, too long or cut short, as one may arrive.
		if (kept === undefined) return undefined;
		ids.push(...kept.sessions.map((one) => one.id));
	}
	return ids;
}

/**
 * The entry the log's line `line` holds, where a line of the
 * person's is read from it: a user's message, what a start handed,
 * what a roll carried, or a reply that says whether an ask stands,
 * cut to its words. Nothing for any other, which is told by its
 * bytes and left unparsed, and nothing for a line cut short, as a
 * log's last may be.
 */
function entryIn(line: Buffer): unknown {
	const reply = line.includes(REPLY.said) && !line.includes(REPLY.called);
	if (!reply && !MAY_COUNT.some((mark) => line.includes(mark))) {
		return undefined;
	}
	let entry: unknown;
	try {
		entry = JSON.parse(line.toString("utf8"));
	} catch {
		// A line cut short holds no entry.
		return undefined;
	}
	if (!isRecord(entry)) return undefined;
	const asks = replyOnAsk(entry);
	if (asks !== undefined) return asks;
	const counts =
		entry.type === "message"
			? isRecord(entry.message) && entry.message.role === "user"
			: entry.type === "custom" &&
				typeof entry.customType === "string" &&
				READ_BY.includes(entry.customType);
	return counts ? entry : undefined;
}

/**
 * The entry the log's line `line` holds, where whether the newest
 * line the person typed had its finished reply is read from it: a
 * user's message, what a start handed or was asked, or a reply, one
 * that went on to a tool kept only as that. Nothing for any other,
 * and nothing for a line cut short.
 */
export function turnIn(line: Buffer): unknown {
	const reply = line.includes(REPLY.said);
	if (reply && line.includes(REPLY.went)) return WENT_ON;
	if (!reply && !MAY_BE_TYPED.some((mark) => line.includes(mark))) {
		return undefined;
	}
	try {
		const entry: unknown = JSON.parse(line.toString("utf8"));
		return isRecord(entry) ? entry : undefined;
	} catch {
		// A line cut short holds no entry.
		return undefined;
	}
}

/**
 * The entries of the log at `path` that `entryOf` reads from its
 * lines, as a line of the person's is read from them ({@link entryIn},
 * the default), or nothing where it is no file that can be read. It
 * is read a piece at a time, so a long log is never held whole.
 */
export function entriesIn(
	path: string,
	entryOf: (line: Buffer) => unknown = entryIn,
): unknown[] | undefined {
	let file: number;
	try {
		file = openSync(path, "r");
	} catch {
		// Gone since it was listed, or not this account's to read.
		return undefined;
	}
	const entries: unknown[] = [];
	const take = (line: Buffer) => {
		const entry = entryOf(line);
		if (entry !== undefined) entries.push(entry);
	};
	try {
		const piece = Buffer.allocUnsafe(PIECE_BYTES);
		// The start of a line that runs past the piece it began in.
		let begun: Buffer[] = [];
		let read = readSync(file, piece, 0, PIECE_BYTES, null);
		while (read > 0) {
			let from = 0;
			let end = piece.subarray(0, read).indexOf(LINE_END);
			while (end !== -1) {
				const rest = piece.subarray(from, end);
				take(begun.length === 0 ? rest : Buffer.concat([...begun, rest]));
				begun = [];
				from = end + 1;
				end = piece.subarray(0, read).indexOf(LINE_END, from);
			}
			if (from < read) begun.push(Buffer.from(piece.subarray(from, read)));
			read = readSync(file, piece, 0, PIECE_BYTES, null);
		}
		take(Buffer.concat(begun));
	} catch {
		// Opened and not to be read through: it says nothing.
		return undefined;
	} finally {
		closeSync(file);
	}
	return entries;
}

/**
 * How the log at `path` holds a line of the person's own that did
 * more than answer its session, with the lines left out as answers,
 * or nothing where it can't be read. Read whole the first time, and
 * after that only once it has grown.
 */
function wroteIn(path: string): LogSaid | undefined {
	const kept = READ.get(path);
	if (kept?.wrote === "wrote") return kept;
	let bytes: number;
	try {
		const stats = statSync(path);
		if (!stats.isFile()) return undefined;
		bytes = stats.size;
	} catch {
		// Gone since it was listed: it says nothing now.
		return undefined;
	}
	if (kept?.bytes === bytes) return kept;
	const entries = entriesIn(path);
	if (entries === undefined) return undefined;
	// No words this process's start was handed are another session's.
	// Where this session has a node to ask of a start, a log that keeps
	// no start says nothing by its first line, as its own would not.
	const read = readForClose(entries);
	const said = {
		bytes,
		wrote: wroteBy(read, (log) => personWroteIn(log, [])),
		leftOut: read.leftOut,
	};
	READ.set(path, said);
	return said;
}

/**
 * What the sessions on the hypha at `questDir` other than `closing`
 * say of the person: that they wrote in one, by its log on this
 * machine; else that they wrote in one only words after it asked
 * them, with when the newest was written; else that one can't be
 * read, its log not here or not to be read, or a file naming another
 * machine's sessions not to be opened; else nothing. `listed` is its
 * record's sessions as this machine reads them. `leftOut` is told
 * the lines left out as answers in each log read, by its session.
 */
export function wroteInAnother(
	questDir: string,
	listed: readonly QuestSession[],
	closing: string | undefined,
	leftOut?: (session: string, lines: readonly LeftOut[]) => void,
): WroteInAnother | undefined {
	const { others, logs, ...on } = othersOn(questDir, listed, closing);
	let { unread } = on;
	if (others.size === 0) return unread ? "unread" : undefined;
	let after: AfterAsk | undefined;
	for (const id of others) {
		const log = logs.get(id);
		const said = log === undefined ? undefined : wroteIn(log);
		if (said === undefined) {
			unread = true;
			continue;
		}
		if (said.leftOut.length > 0) leftOut?.(id, said.leftOut);
		if (said.wrote === "wrote") return "wrote";
		if (said.wrote !== undefined) after = newerAsk(after, said.wrote);
	}
	return after ?? (unread ? "unread" : undefined);
}

/**
 * The sessions on the hypha at `questDir`, by id: each its record
 * lists, as `listed`, and each another machine keeps beside its
 * README, where those can be read.
 */
export function sessionsOn(
	questDir: string,
	listed: readonly QuestSession[],
): string[] {
	return [...listed.map((one) => one.id), ...(keptBeside(questDir) ?? [])];
}

/**
 * The sessions on the hypha at `questDir` other than `closing`, by
 * id: each its record lists, as `listed`, and each another machine
 * keeps beside its README; where this machine keeps the log of each;
 * and whether one is `unread` already, a file naming another
 * machine's sessions not to be opened.
 */
function othersOn(
	questDir: string,
	listed: readonly QuestSession[],
	closing: string | undefined,
) {
	const beside = keptBeside(questDir);
	const others = new Set(
		[...listed.map((one) => one.id), ...(beside ?? [])].filter(
			(id) => id !== closing,
		),
	);
	const logs =
		others.size === 0
			? new Map<string, string>()
			: indexSessionFiles(sessionsDir());
	return { others, logs, unread: beside === undefined };
}

/**
 * What the sessions on the hypha at `questDir` other than `closing`
 * say of the newest line the person typed in each: the first, by its
 * id, where that line has no finished reply, read as a session's own
 * log is; else `unread`, where one can't be read, its log not here
 * or not to be read, or a file naming another machine's sessions not
 * to be opened; else nothing, each line of theirs there having had
 * its reply. `listed` is its record's sessions as this machine reads
 * them. No words a start handed this process are another session's.
 *
 * A session whose log is on another machine is read by the word that
 * machine says of it beside the README, where one is believed
 * (./lines-said.ts), and is unread where none is: `ask` is then told
 * the machines that list it, to ask the close of. What a log here
 * says of a session this machine lists detached is said beside the
 * README too, for a close on a machine that lacks that log.
 */
export function unansweredInAnother(
	questDir: string,
	listed: readonly QuestSession[],
	closing: string | undefined,
	ask?: (machines: readonly string[]) => void,
): { readonly session: string } | "unread" | undefined {
	const { others, logs, ...on } = othersOn(questDir, listed, closing);
	let { unread } = on;
	for (const session of others) {
		const log = logs.get(session);
		const turns = log === undefined ? undefined : entriesIn(log, turnIn);
		let word: LineWord | undefined;
		if (turns !== undefined) {
			word = lineWordOf(turns, []);
			const mine = listed.find((one) => one.id === session);
			sayLineAtClose(questDir, mine, word);
		} else if (log === undefined) {
			const far = saidElsewhere(questDir, session, listed);
			if ("word" in far) word = far.word;
			else ask?.(far.ask);
		}
		if (word === "unanswered") return { session };
		if (word === undefined) unread = true;
	}
	return unread ? "unread" : undefined;
}
