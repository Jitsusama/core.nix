/**
 * The void's record of what the person said into it and what became
 * of each line, as its program writes it.
 *
 * The void's session kept two things in its folder, and both stay as
 * they were, since his talk line and the node read them: a file a day
 * (`<YYYY-MM-DD>.md`) with a line for each thing he said, written
 * before anything is done with it so nothing he says is lost, and
 * `answers.jsonl`, an object a line for everything that happens to a
 * line after, appended and never rewritten. A line is known by its
 * key, the day and minute its day-file line carries, on the machine's
 * own clock.
 *
 * What the program adds to an event says that no session wrote it and
 * how long he waited: `by: "line"`, `since` (when he pressed Return)
 * and `ms` (from then to the event being written). The daily count of
 * whether he was told which cell within ten seconds reads those.
 *
 * The folder holds his words, so it is kept from other accounts as
 * his own lines are (lib/internal/session/own-lines.ts): 0700, each
 * file 0600.
 */

import { appendFileSync, chmodSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";

/** The file every event is appended to. */
const ANSWERS = "answers.jsonl";

/** A day-file line still waiting to hear where it went. */
const UNPLACED = " → ?";

/** A day in minutes, past which no later minute is free. */
const DAY_MINUTES = 24 * 60;

/** What stands for a line break in a day file, which keeps a line a line. */
const LINE_BREAK = /\s*\n\s*/gu;

/** A line as it was written down. */
export interface Written {
	/** `YYYY-MM-DD HH:MM`: what every event of the line names it by. */
	readonly key: string;
	/** `HH:MM`, as the day file and an event's `at` say a time. */
	readonly time: string;
}

/** What the program writes of a line beside what the void's session did. */
export interface EventOf {
	readonly line: string;
	readonly event:
		| "routed"
		| "unheld"
		| "spawned"
		| "unstarted"
		| "replied"
		| "undone";
	readonly at: string;
	readonly [field: string]: unknown;
}

/** An event as the record holds it, whoever wrote it. */
export type Kept = Readonly<Record<string, unknown>> & {
	readonly line: string;
	readonly event: string;
};

const two = (n: number): string => String(n).padStart(2, "0");

/** The day `at` falls on, on this machine's clock: `YYYY-MM-DD`. */
function dayOf(at: Date): string {
	return `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;
}

/** `HH:MM` on this machine's clock. */
export function timeOf(at: Date): string {
	return `${two(at.getHours())}:${two(at.getMinutes())}`;
}

/** The minutes of a day's file that already hold a line. */
function minutesTaken(file: string): Set<string> {
	let text: string;
	try {
		text = readFileSync(file, "utf8");
	} catch {
		// No file yet for the day: every minute is free.
		return new Set();
	}
	return new Set(
		[...text.matchAll(/^- (\d{2}:\d{2}) /gmu)].map(([, time]) => time ?? ""),
	);
}

/**
 * Writes `words` down in the day file of `at`, before anything is done
 * with them, and says the key they are kept under. The line's time is
 * the minute he said it, or the first free minute after where a line
 * already holds that one, so no two lines share a key and an undo or a
 * reply reaches exactly one. `beside` is the window or tab he said it
 * over, noted after his words.
 */
export function writeDown(
	dir: string,
	said: {
		readonly at: number;
		readonly words: string;
		readonly beside?: string;
	},
): Written {
	const at = new Date(said.at);
	const day = dayOf(at);
	const file = join(dir, `${day}.md`);
	mkdirSync(dir, { recursive: true, mode: 0o700 });
	const taken = minutesTaken(file);
	let minute = at.getHours() * 60 + at.getMinutes();
	const clock = (): string =>
		`${two(Math.floor(minute / 60))}:${two(minute % 60)}`;
	while (taken.has(clock()) && minute < DAY_MINUTES - 1) minute += 1;
	const time = clock();
	const words = said.words.trim().replace(LINE_BREAK, " ");
	const beside = said.beside
		? ` [+ ${said.beside.replace(LINE_BREAK, " ")}]`
		: "";
	appendFileSync(file, `- ${time} ${words}${beside}${UNPLACED}\n`, {
		mode: 0o600,
	});
	chmodSync(file, 0o600);
	return { key: `${day} ${time}`, time };
}

/**
 * Says in the day file where the line kept under `key` went: its
 * ` → ?` becomes ` → <where>`. A line already placed, or gone, is left
 * as it is: the events hold what happened either way.
 */
export function placed(dir: string, key: string, where: string): void {
	const [day = "", time = ""] = key.split(" ");
	const file = join(dir, `${day}.md`);
	let text: string;
	try {
		text = readFileSync(file, "utf8");
	} catch {
		// The day's file is gone: the events still say where it went.
		return;
	}
	const lines = text.split("\n");
	const at = lines.findIndex(
		(line) => line.startsWith(`- ${time} `) && line.endsWith(UNPLACED),
	);
	if (at < 0) return;
	const line = lines[at] ?? "";
	lines[at] =
		`${line.slice(0, -UNPLACED.length)} → ${where.replace(LINE_BREAK, " ")}`;
	writeWhole(file, lines.join("\n"), { mode: 0o600 });
}

/**
 * Writes a reply down in the day file of `at`, before it is sent: a
 * line under the day's own, saying whose thread it is in and who it
 * goes to, so his reply is kept though it never reached its cell.
 */
export function writeReply(
	dir: string,
	reply: {
		readonly at: number;
		readonly words: string;
		readonly thread: string;
		readonly to: string;
	},
): void {
	const at = new Date(reply.at);
	const file = join(dir, `${dayOf(at)}.md`);
	mkdirSync(dir, { recursive: true, mode: 0o700 });
	const words = reply.words.trim().replace(LINE_BREAK, " ");
	appendFileSync(
		file,
		`  - ${timeOf(at)} ↳ ${words} (in the thread of ${reply.thread}) → ${reply.to}\n`,
		{ mode: 0o600 },
	);
}

/** Appends `event` to the record, as one line. */
export function keep(dir: string, event: EventOf): void {
	mkdirSync(dir, { recursive: true, mode: 0o700 });
	const file = join(dir, ANSWERS);
	appendFileSync(file, `${JSON.stringify(event)}\n`, { mode: 0o600 });
}

/**
 * Every event kept of the line under `key`, or of every line where
 * none is named, in the order written. A line of the file that is no
 * event, as one half written, is left out.
 */
export function eventsOf(dir: string, key?: string): Kept[] {
	let text: string;
	try {
		text = readFileSync(join(dir, ANSWERS), "utf8");
	} catch {
		// Nothing kept yet: the line has no events.
		return [];
	}
	return text.split("\n").flatMap((row): Kept[] => {
		if (row.trim() === "") return [];
		try {
			const event: unknown = JSON.parse(row);
			if (!isRecord(event)) return [];
			const { line, event: kind } = event;
			if (typeof line !== "string" || typeof kind !== "string") return [];
			if (key !== undefined && line !== key) return [];
			return [{ ...event, line, event: kind }];
		} catch {
			// Half written, or not ours: no event of this line.
			return [];
		}
	});
}
