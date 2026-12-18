/**
 * Whether a hypha whose record names the person was made by a
 * session's own judgement, read from the log of the session that
 * made it.
 *
 * Until 18 December 2026 a hypha said the person asked for it
 * wherever a line of theirs stood anywhere in its maker's log, so a
 * ramus a session made by its own judgement was theirs once they had
 * typed to that session. A hypha made since says so only where it is
 * made in a run on a line of theirs
 * (extensions/quest-workflow/sessions/asker-at-birth.ts), but a
 * record made before keeps the word, and no session can correct it:
 * a hypha's file takes no hand edit from a fenced session, and no
 * act lets a cell name itself asker. Four rows stood on their list
 * that day from sessions regressing such a ramus of their own.
 *
 * A record names no session as its maker and keeps only the day it
 * was made. What keeps the making is the maker's log: the answer of
 * the call that made a hypha holds its id, and with it the hypha its
 * session was on once the call was over, which is another only where
 * the session stayed on its own work. So a close of a record that
 * names the person looks for that answer, in the log of the session
 * that closes it and in the logs of the sessions listed on the hypha
 * and on the one that leads it, and reads the run it stands in as a
 * hypha's making is read now (../../session/run-on-their-line.ts):
 * made by a session on a hypha, in a run no line of theirs began or
 * came into, it is that hypha's work.
 *
 * A ramus whose leading hypha stands is not read here at all: it is
 * that hypha's whatever its making (../fields/ramus-leading.ts).
 * Everything else is held as it was: a making on their line, by a
 * session on no hypha, or in a log that rolled with nothing in it
 * that says where its run began; and a maker's log that is not on
 * this machine, is listed nowhere this reads, or can't be read. A
 * maker that was on a hypha other than the one that leads what it
 * made is listed on neither, so only its own close finds its log.
 */

import { sessionsDir } from "../../paths.ts";
import { isRecord } from "../../record.ts";
import { ROLLOVER_RECORD } from "../../session/rollover.ts";
import { runOnTheirLine } from "../../session/run-on-their-line.ts";
import { indexSessionFiles } from "./session-liveness.ts";
import { entriesIn, turnIn } from "./wrote-in-another.ts";

/** The word the answer of a call that made a hypha opens with. */
export const GERMINATED = "Germinated";

/** The session whose log says a hypha was made aside, and the hypha it was on. */
export interface MadeAside {
	/** The session that made it, by its id. */
	readonly session: string;
	/** The hypha that session was on as it made it, by its id. */
	readonly on: string;
}

/** What a log's line holds where it is what a tool answered. */
const ANSWERED = Buffer.from('"role":"toolResult"');

/** What a log's line holds where it is what a roll kept. */
const ROLLED = Buffer.from(`"customType":"${ROLLOVER_RECORD}"`);

/**
 * Where the log entry `entry` is the answer of the call that made
 * the hypha `id`, the hypha its session was `on` once the call was
 * over: the one it made, for a session that was on none, and nothing
 * where the answer doesn't say.
 */
function makingOf(
	entry: unknown,
	id: string,
): { readonly on: string | undefined } | undefined {
	const message = isRecord(entry) ? entry.message : undefined;
	if (!isRecord(message) || message.role !== "toolResult") return undefined;
	const { details, content, isError } = message;
	if (isError === true || !isRecord(details) || !Array.isArray(content)) {
		return undefined;
	}
	const said: unknown = content[0];
	const made =
		details.ok === true &&
		details.id === id &&
		isRecord(said) &&
		typeof said.text === "string" &&
		said.text.startsWith(`${GERMINATED} `);
	if (!made) return undefined;
	return {
		on: typeof details.questId === "string" ? details.questId : undefined,
	};
}

/**
 * What the log `entries` says of the making of the hypha `id`: the
 * hypha its session was on, where it made it in a run no line of the
 * person's began or came into; `held`, where it made it any other
 * way; nothing, where the log doesn't hold its making. `args` is the
 * words the start of the log's session was handed, which only this
 * process knows of its own.
 */
function madeIn(
	entries: readonly unknown[],
	id: string,
	args?: readonly string[],
): { readonly on: string } | "held" | undefined {
	const at = entries.findIndex((entry) => makingOf(entry, id) !== undefined);
	if (at < 0) return undefined;
	const on = makingOf(entries[at], id)?.on;
	// A session on no hypha is put on the one it makes: no hypha's work.
	if (on === undefined || on === id) return "held";
	return runOnTheirLine(entries.slice(0, at), args) ? "held" : { on };
}

/**
 * The entry the log's line `line` holds, where the making of the
 * hypha `id` is read from it: what a tool answered that names the
 * hypha, what a roll kept, or what a run's start and end are read
 * from (./wrote-in-another.ts). Nothing for any other, which is
 * told by its bytes and left unparsed.
 */
function keptFor(id: string): (line: Buffer) => unknown {
	const names = Buffer.from(`"id":"${id}"`);
	return (line) => {
		const whole =
			(line.includes(ANSWERED) && line.includes(names)) ||
			line.includes(ROLLED);
		if (!whole) return turnIn(line);
		try {
			return JSON.parse(line.toString("utf8"));
		} catch {
			// A line cut short holds no entry.
			return undefined;
		}
	};
}

/**
 * The session whose log says the hypha `id` was made aside: by a
 * session on a hypha, in a run no line of the person's began or came
 * into. `own` is the session that asks and its log as pi holds it,
 * read first; `listed` is the sessions whose logs this machine may
 * keep, read in their order. Nothing where the first log that holds
 * its making says it was made any other way, or none holds it.
 */
export function madeAside(
	id: string,
	own: {
		readonly session: string | undefined;
		readonly log: readonly unknown[];
	},
	listed: readonly string[],
): MadeAside | undefined {
	const mine = madeIn(own.log, id);
	if (mine !== undefined) {
		return mine === "held" || own.session === undefined
			? undefined
			: { session: own.session, on: mine.on };
	}
	const others = [...new Set(listed)].filter((one) => one !== own.session);
	if (others.length === 0) return undefined;
	const logs = indexSessionFiles(sessionsDir());
	for (const session of others) {
		const path = logs.get(session);
		const entries =
			path === undefined ? undefined : entriesIn(path, keptFor(id));
		// No words this process's start was handed are another session's.
		const made = entries === undefined ? undefined : madeIn(entries, id, []);
		if (made === "held") return undefined;
		if (made !== undefined) return { session, on: made.on };
	}
	return undefined;
}
