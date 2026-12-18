/**
 * Ask sensor.
 *
 * Counts the asks that reached the person from the sessions on this
 * machine, a day at a time, by what he did with each, so the share a
 * cell could have settled itself can be read and bent down. Joel,
 * 17 November 2026: "only require me to steer in the places that
 * matter, when it's a question of taste that the system by itself
 * cannot reliably bring out"; 28 November: "fuck asking me meaningless
 * qusitions you should be able to answer." Nothing counted how many of
 * the asks put to him were of that kind, nor which kind of decision
 * they were, so no change to how a session asks could be shown to work.
 *
 * An ask is read from a session's log where the session raised one:
 *
 * - `needs-you`: a run ended on a reply marked `Needs you:`, as the
 *   harness itself reads the mark (extensions/away-workflow/asking.ts);
 * - `blocked`: a run ended `Blocked:`;
 * - `closing`: a run ended on a question with no mark, which lists
 *   nothing since 15 December 2026 and is read when he comes to the
 *   session;
 * - `panel`: the `ask` tool put a question on his screen;
 * - `look`: `show_person` put a look with choices on his list;
 * - `to-do`: `mesh_wait` put something only he can do on his list.
 *
 * An ask said again before he wrote is the same ask, counted once.
 * What he did with it is read from the first line he said to that
 * session after it, from the pick he made, or from the session's own
 * taking back:
 *
 * - `answered`: he said something more than a yes, or picked an answer;
 * - `bare-yes`: he said yes and nothing more, so the session's own
 *   choice stood;
 * - `yours-to-settle`: his line says the session should have settled
 *   it ("why are you asking me", "figure it out", "you need no
 *   permission");
 * - `not-understood`: his line asks what is being asked;
 * - `taken-back`: the session ended the ask itself before he said
 *   anything, so it never needed him;
 * - `carried`: the session took it back to ask it again where it was
 *   carried, on another machine, whose count holds it from there;
 * - `unanswered`: it stood a day with no word of his;
 * - `open`: it stands, less than a day old.
 *
 * An ask the session took back saying he answered it elsewhere, as at
 * a gate's own panel, reads `answered`: its line says so, in the
 * session's words (`whyTakenBack`).
 *
 * `yours-to-settle` and `taken-back` are the asks a cell could have
 * settled, and their share of the day's asks is the figure to bend to
 * zero. Each ask is also given the kind of decision it was, from its
 * own words, the session's and not his: a release to production,
 * spending, something in his name, a step nothing undoes, access only
 * he holds and taste are his by the rules every session reads; a go
 * for a step, a choice between ways and the rest are where a cell's
 * own judgement is most often enough. A bare yes to one of those is
 * the nearest sign of an ask he would have approved anyway, so their
 * kinds are said too, apart: it is a sign, and not counted settleable.
 *
 * Since 16 December 2026 the first `Needs you:` line of an ask is
 * sent back to its session once, to settle what is its own before it
 * asks (extensions/away-workflow/settle-first.ts). An ask so held
 * never reached him and is no row's ask: `held-first` counts them,
 * and one said again after it is an ask like any other. `went-on`
 * counts those whose answering run ended with no ask: what sessions
 * settled themselves once told to, and the one place a decision that
 * was his could have been made without him. So each is in the
 * samples file with its line and the answering run's last line, to
 * be read by eye and sorted as his or the session's.
 *
 * The kinds of decision of those that went on are said too. One of
 * the first six kinds there is the first to read.
 *
 * A session started as a rehearsal runs the road an ask takes and
 * reaches nobody (lib/internal/session/rehearsal.ts): its log says so
 * in a `session-rehearsal` entry, before its first ask wherever its
 * node answered as it started. No ask it made from that entry on is
 * in any count above; `rehearsal` counts them apart, those raised and
 * those held first together. What a log asked before the entry
 * reached him, and is counted as any ask is. So is what it asked
 * once a line he typed in its window had lifted the word, which its
 * log says in a `session-rehearsal-lifted` entry: from that entry on
 * its asks are his, in every count above and not in `rehearsal`.
 *
 * Both readings are high-precision patterns, as the convention sensor's
 * are: a trend that bends is the goal, not a census. What it gets
 * wrong, known: an `answered` ask may have been one he answered while
 * thinking it should not have reached him, without saying so; a line of
 * his after an ask may be about something else; approvals at a gate and
 * secret asks are not read; a look or to-do raised in one session and
 * answered in another is `unanswered` here.
 *
 * His lines are read where they lie and no word of one is written
 * anywhere: the table and `--json` hold days, kinds and counts.
 * `--samples` writes each ask's own words, a session's and cut to a
 * line, to a file kept to the account on this machine, for checking a
 * reading against its log; an ask held first is a line there too,
 * with how the run that answered it ended.
 *
 * Run it directly (Node strips the types):
 *
 *   node scripts/ask-sensor.ts [--days N] [--json FILE] [--samples FILE]
 *
 * See the convention-recurrence-sensor-guide skill for how to read it.
 */

import {
	closeSync,
	openSync,
	readSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { basename } from "node:path";
import {
	backupIndexPath,
	sessionLogs,
} from "../lib/internal/logs/session-logs.ts";
import { sessionsDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import {
	ASKING_TOOLS,
	type AskHow,
	DAY_MS,
	eventOf,
	type Outcome,
	reachedHim,
	reachedNobody,
	type SessionRead,
	sessionReader,
} from "./ask-session.ts";
import { type DecisionKind, KINDS } from "./ask-words.ts";

/** Every way an ask reaches him, in the order the table shows them. */
export const HOWS: readonly AskHow[] = [
	"needs-you",
	"blocked",
	"closing",
	"panel",
	"look",
	"to-do",
];

/** Every outcome, in the order the table shows them. */
export const OUTCOMES: readonly Outcome[] = [
	"answered",
	"bare-yes",
	"yours-to-settle",
	"not-understood",
	"taken-back",
	"carried",
	"unanswered",
	"open",
];

/** The outcomes that say a cell could have settled the ask itself. */
const SETTLEABLE: ReadonlySet<Outcome> = new Set([
	"yours-to-settle",
	"taken-back",
]);

/** The most of an ask's own words a sample keeps. */
const SAMPLE_CHARS = 240;

/** One day's count. */
export interface DayCount {
	/** The day, in UTC, as YYYY-MM-DD. */
	readonly day: string;
	/** Asks first raised that day. */
	asks: number;
	/** Those a cell could have settled: sent back as its own, or taken back. */
	settleable: number;
	/** Lines of his that day saying he should not have been asked. */
	sentBackLines: number;
	/** Asks the harness sent back to be settled first, which never reached him. */
	heldFirst: number;
	/** Those of them whose answering run ended with no ask. */
	wentOn: number;
	/** Asks said again by the run a carry's landing began, which the aim is none of. */
	saidAgain: number;
	/** Asks of sessions started as a rehearsal, which reached nobody: in no other count. */
	rehearsal: number;
	/** The kind of decision of those that went on. */
	readonly wentOnByKind: Record<DecisionKind, number>;
	readonly byHow: Record<AskHow, number>;
	readonly byOutcome: Record<Outcome, number>;
	/** Every ask's kind of decision. */
	readonly byKind: Record<DecisionKind, number>;
	/** The kind of decision of those a cell could have settled. */
	readonly settleableByKind: Record<DecisionKind, number>;
	/** The kind of decision of those he answered with a bare yes. */
	readonly bareYesByKind: Record<DecisionKind, number>;
}

/** A UTC day as YYYY-MM-DD. */
function dayOf(at: number): string {
	return new Date(at).toISOString().slice(0, 10);
}

/** A count of nothing for each of `names`. */
function zeroes<T extends string>(names: readonly T[]): Record<T, number> {
	return Object.fromEntries(names.map((name) => [name, 0])) as Record<
		T,
		number
	>;
}

/**
 * The days from `sinceMs` to `now`, each with the asks first raised on
 * it and the lines of his that sent one back, oldest first; a day with
 * neither is still a row, since a day of none is what is aimed at.
 */
export function tally(
	reads: readonly SessionRead[],
	sinceMs: number,
	now: number,
): DayCount[] {
	const days = new Map<string, DayCount>();
	for (let at = sinceMs; dayOf(at) <= dayOf(now); at += DAY_MS) {
		const day = dayOf(at);
		days.set(day, {
			day,
			asks: 0,
			settleable: 0,
			sentBackLines: 0,
			heldFirst: 0,
			wentOn: 0,
			saidAgain: 0,
			rehearsal: 0,
			wentOnByKind: zeroes(KINDS),
			byHow: zeroes(HOWS),
			byOutcome: zeroes(OUTCOMES),
			byKind: zeroes(KINDS),
			settleableByKind: zeroes(KINDS),
			bareYesByKind: zeroes(KINDS),
		});
	}
	for (const whole of reads) {
		// What a rehearsal asked reached nobody: counted apart, and
		// nowhere else.
		for (const { at } of [...whole.asks, ...whole.heldFirst]) {
			const row = reachedNobody(whole, at) ? days.get(dayOf(at)) : undefined;
			if (row) row.rehearsal += 1;
		}
		const read = reachedHim(whole);
		for (const ask of read.asks) {
			const row = days.get(dayOf(ask.at));
			if (!row) continue;
			row.asks += 1;
			row.byHow[ask.how] += 1;
			row.byOutcome[ask.outcome] += 1;
			row.byKind[ask.kind] += 1;
			if (ask.outcome === "bare-yes") row.bareYesByKind[ask.kind] += 1;
			if (SETTLEABLE.has(ask.outcome)) {
				row.settleable += 1;
				row.settleableByKind[ask.kind] += 1;
			}
		}
		for (const line of read.sentBack) {
			const row = days.get(dayOf(line.at));
			if (row) row.sentBackLines += 1;
		}
		for (const at of read.saidAgain) {
			const row = days.get(dayOf(at));
			if (row) row.saidAgain += 1;
		}
		for (const held of read.heldFirst) {
			const row = days.get(dayOf(held.at));
			if (!row) continue;
			row.heldFirst += 1;
			if (held.next !== "went-on") continue;
			row.wentOn += 1;
			row.wentOnByKind[held.kind] += 1;
		}
	}
	return [...days.values()];
}

/**
 * The report a run prints, and the daily measure's section: a table
 * with a row a day and a row of totals, then the kinds of decision.
 */
export function renderReport(days: readonly DayCount[]): string {
	const header = [
		"day",
		"asks",
		"settleable",
		"share",
		"why-ask-me lines",
		...OUTCOMES,
		...HOWS,
		"held-first",
		"went-on",
	];
	const cells = (row: readonly (string | number)[]) => `| ${row.join(" | ")} |`;
	const row = (name: string, of: readonly DayCount[]): string => {
		const sum = (pick: (day: DayCount) => number) =>
			of.reduce((total, day) => total + pick(day), 0);
		const asks = sum((day) => day.asks);
		const settleable = sum((day) => day.settleable);
		return cells([
			name,
			asks,
			settleable,
			asks === 0 ? "-" : `${Math.round((100 * settleable) / asks)}%`,
			sum((day) => day.sentBackLines),
			...OUTCOMES.map((outcome) => sum((day) => day.byOutcome[outcome])),
			...HOWS.map((how) => sum((day) => day.byHow[how])),
			sum((day) => day.heldFirst),
			sum((day) => day.wentOn),
		]);
	};
	const kinds = (
		name: string,
		pick: (day: DayCount) => Record<DecisionKind, number>,
	) =>
		`- ${name}: ${KINDS.map(
			(kind) =>
				`${kind} ${days.reduce((total, day) => total + pick(day)[kind], 0)}`,
		).join(", ")}`;
	return `${[
		"# Asks That Reached the Person",
		"",
		"Asks first raised each UTC day by this machine's sessions, by what he",
		"did with each and how each reached him. Settleable is what a cell",
		"could have settled: sent back as the session's own, or taken back by",
		"the session before he said anything, unless its line says he answered",
		"elsewhere or that it was carried to be asked again on another machine.",
		"The aim is none, and no line of",
		"his saying he should not have been asked. Held-first is asks sent",
		"back to their session to settle first, which never reached him;",
		"went-on is those whose next run ended with no ask, each to be read",
		"by eye for a decision that was his.",
		"",
		cells(header),
		cells(header.map(() => "---")),
		...days.map((day) => row(day.day, [day])),
		row("all", days),
		"",
		kinds("Kinds of decision, all asks", (day) => day.byKind),
		kinds("Kinds of decision, settleable", (day) => day.settleableByKind),
		kinds("Kinds of decision, a bare yes", (day) => day.bareYesByKind),
		kinds(
			"Kinds of decision, held first and went on",
			(day) => day.wentOnByKind,
		),
		`- Asks said again at a carry's landing: ${days.reduce((total, day) => total + day.saidAgain, 0)}`,
		`- Asks of rehearsals, which reached nobody and are in no count above: ${days.reduce((total, day) => total + day.rehearsal, 0)}`,
	].join("\n")}\n`;
}

/** What a reading of this machine's logs gave, beside the days. */
export interface Sensed {
	readonly days: DayCount[];
	readonly reads: SessionRead[];
	/** How many logs were read, and their size in bytes. */
	readonly logs: number;
	readonly bytes: number;
}

/**
 * The asks this machine's sessions raised from the start of the UTC day
 * `days` back from `now`, so each row but the last is a whole day. Only
 * the machine's own logs are read: a span of days never reaches the 90
 * after which a log is on Drive alone.
 */
export function senseAsks(
	now: number,
	days: number,
	folder = sessionsDir(),
): Sensed {
	const sinceMs = Date.parse(dayOf(now - days * DAY_MS));
	const logs = sessionLogs(sinceMs, {
		sessionsDir: folder,
		indexPath: backupIndexPath(),
	}).here;
	const bytes = logs.reduce((total, path) => {
		try {
			return total + statSync(path).size;
		} catch {
			// Removed since it was listed.
			return total;
		}
	}, 0);
	const reads = readSessions(logs, sinceMs, now);
	return {
		days: tally(reads, sinceMs, now),
		reads,
		logs: logs.length,
		bytes,
	};
}

// ── Runner ──────────────────────────────────────────────────

/** How much of a log is read at a time. */
const CHUNK_BYTES = 4 * 1024 * 1024;

/** How much of a line's start says what kind of entry it is. */
const HEAD_BYTES = 600;

/** What a line's start holds when the sensor reads its entry. */
const READ_HEADS: readonly string[] = [
	'"role":"user"',
	'"role":"assistant"',
	'"customType":"harness-typed"',
	'"customType":"away-ask-taken-back"',
	'"customType":"away-settle-first"',
	'"customType":"session-rehearsal"',
	'"customType":"session-rehearsal-lifted"',
	'"customType":"mesh-look-picked"',
];

/** Whether a line's start says an entry the sensor reads. */
function isRead(head: string): boolean {
	if (READ_HEADS.some((mark) => head.includes(mark))) return true;
	if (!head.includes('"role":"toolResult"')) return false;
	return [...ASKING_TOOLS].some((tool) =>
		head.includes(`"toolName":"${tool}"`),
	);
}

/**
 * Give `take` each line of the file at `path` whose start says an entry
 * the sensor reads, a piece of the file at a time: a log runs to
 * hundreds of megabytes, most of it tool results nothing here reads,
 * and one read whole is past what a string holds.
 */
function eachReadLine(path: string, take: (line: string) => void): void {
	const file = openSync(path, "r");
	try {
		const chunk = Buffer.alloc(CHUNK_BYTES);
		let held: Buffer[] = [];
		const lineEnded = (last: Buffer): void => {
			const line = held.length === 0 ? last : Buffer.concat([...held, last]);
			held = [];
			const head = line.subarray(0, HEAD_BYTES).toString("latin1");
			if (isRead(head)) take(line.toString("utf8"));
		};
		for (;;) {
			const read = readSync(file, chunk, 0, CHUNK_BYTES, null);
			if (read === 0) break;
			let from = 0;
			for (;;) {
				const end = chunk.indexOf(0x0a, from);
				if (end < 0 || end >= read) break;
				lineEnded(chunk.subarray(from, end));
				from = end + 1;
			}
			if (from < read) held.push(Buffer.from(chunk.subarray(from, read)));
		}
		if (held.length > 0) lineEnded(Buffer.alloc(0));
	} finally {
		closeSync(file);
	}
}

/** The session a log is of, by the id its name ends in. */
function sessionOf(path: string): string {
	const name = basename(path, ".jsonl");
	return name.slice(name.indexOf("_") + 1);
}

/**
 * Read the logs at `paths`, each session's in the order they were
 * begun: a session rolled over carries on in a fresh log that copies
 * what the model still sees, so an entry met twice is read once.
 */
export function readSessions(
	paths: readonly string[],
	sinceMs: number,
	now: number,
): SessionRead[] {
	const bySession = new Map<string, string[]>();
	for (const path of paths) {
		const session = sessionOf(path);
		bySession.set(session, [...(bySession.get(session) ?? []), path]);
	}
	const reads: SessionRead[] = [];
	for (const [session, logs] of bySession) {
		const reader = sessionReader(session, sinceMs);
		const seen = new Set<string>();
		for (const path of logs.sort((a, b) =>
			basename(a).localeCompare(basename(b)),
		)) {
			try {
				eachReadLine(path, (line) => {
					let entry: unknown;
					try {
						entry = JSON.parse(line);
					} catch {
						// A live session's torn last line.
						return;
					}
					if (!isRecord(entry)) return;
					const key = `${String(entry.id)}@${String(entry.timestamp)}`;
					if (seen.has(key)) return;
					seen.add(key);
					const event = eventOf(entry);
					if (event) reader.take(event);
				});
			} catch (error) {
				// Removed since it was listed, or not this account's to read:
				// nothing to read. Anything else is the sensor's own fault.
				if (!isRecord(error) || typeof error.code !== "string") throw error;
			}
		}
		reads.push(reader.end(now));
	}
	return reads;
}

/** The samples file's text: each ask's reading and its own words, cut to a line. */
function samplesOf(reads: readonly SessionRead[]): string {
	const cut = (said: string) =>
		said.replace(/\s+/g, " ").slice(0, SAMPLE_CHARS);
	// A rehearsal's asks reached nobody, so none is a sample of his.
	const his = reads.map(reachedHim);
	const asked = his
		.flatMap((read) => read.asks)
		.map((ask) => ({
			at: ask.at,
			row: [
				ask.session,
				ask.how,
				ask.outcome,
				ask.kind,
				ask.restated,
				cut(ask.said),
			],
		}));
	// An ask held first: its line, then the answering run's last line.
	const held = his
		.flatMap((read) => read.heldFirst)
		.map((one) => ({
			at: one.at,
			row: [
				one.session,
				"held-first",
				one.next,
				one.kind,
				0,
				cut(one.said),
				cut(one.ended ?? ""),
			],
		}));
	return [...asked, ...held]
		.sort((a, b) => a.at - b.at)
		.map(({ at, row }) => [new Date(at).toISOString(), ...row].join("\t"))
		.join("\n");
}

function main(): void {
	const args = process.argv.slice(2);
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const now = Date.now();
	const { days, reads, logs, bytes } = senseAsks(
		now,
		Number(option("--days") ?? 7),
	);
	process.stdout.write(renderReport(days));
	const lines = reads.reduce((total, read) => total + read.lines, 0);
	const read = {
		readAt: new Date(now).toISOString(),
		logs,
		megabytes: Math.round(bytes / 1e6),
		sessions: reads.length,
		lines,
	};
	process.stderr.write(
		`read ${read.logs} logs (${read.megabytes} MB) of ${read.sessions} sessions, ${lines} lines of his, in ${Math.round((Date.now() - now) / 1000)} s\n`,
	);
	const json = option("--json");
	if (json) {
		writeFileSync(json, `${JSON.stringify({ ...read, days }, null, 1)}\n`);
	}
	const samples = option("--samples");
	if (samples) writeFileSync(samples, `${samplesOf(reads)}\n`, { mode: 0o600 });
}

if (import.meta.main) {
	main();
}
