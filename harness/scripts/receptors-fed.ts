/**
 * What this machine's receptors fed its cells, for the daily measure.
 *
 * Joel, 6 December 2026: "how close are we to having receptors be the
 * one avenue to get live updates on delta prs, github prs, slack
 * messages, calendar events, transcription transcripts, call
 * transcripts, &etc.?" Whether a receptor feeds any cell was known
 * only to whoever asked a node by hand. This reads it each morning
 * from what each mycelium node on this machine already counts and
 * says in its list of cells: for each receptor, how it stands, what
 * it brought in, how many units cells want of its source, how many
 * cells hold a sense of it, and how often the node passed a moved
 * unit to one. Beside each is how many rounds the source's reader
 * made here that ended well, from the journal of its unit, for a
 * source read by rounds.
 *
 * A row is a receptor of one realm's node. The counts are the node's
 * own, of the minute the measure is written and the day before it: a
 * source nothing senses reads as sensed by no cell, which is the
 * figure to bend. No unit's name, no word read and no cell's address
 * is in it.
 *
 * A node counts a feeding in its own memory, so a node that started
 * within the day may say fewer than the day held: on 16 December 2026
 * a laptop's node said one feeding at 09:13 and none at 12:05, having
 * started four times between. Each such node's start is said beneath
 * the table, read from the record it keeps of itself beside its
 * socket, and so is a realm whose node says no receptor at all.
 *
 * What it can't see is said in the section itself.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/receptors-fed.ts
 */

import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../lib/internal/record.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";

const DAY_MS = 86_400_000;

/** How long a node or the journal has to answer. */
const ANSWER_WITHIN_MS = 30_000;

/** The most either may say: a busy realm's cells run to megabytes. */
const ANSWER_AT_MOST = 64 * 1024 * 1024;

/** One receptor, as its node says it. */
export interface ReceptorRow {
	readonly realm: string;
	/** The source it senses, such as `calendar`. */
	readonly source: string;
	/** How it stands, in its own word, or `unheard`. */
	readonly state: string;
	/** What it brought in over the last day. */
	readonly brought: number | undefined;
	/** How many units cells want of its source. */
	readonly wanted: number | undefined;
	/** How many cells hold a sense of its source. */
	readonly sensedBy: number | undefined;
	/** How often its node fed a cell in the last hour. */
	readonly fedHour: number | undefined;
	/** How often its node fed a cell in the last day. */
	readonly fedDay: number | undefined;
	/** The rounds its reader's unit ended well in the last day. */
	readonly rounds: number | undefined;
}

/** What one realm's node said, or why it said nothing. */
export interface RealmRead {
	readonly realm: string;
	readonly rows: readonly ReceptorRow[];
	/** Why the node couldn't be asked, where it couldn't. */
	readonly unread?: string;
	/** When the node started, in milliseconds, where its record says. */
	readonly started?: number;
}

/** A count a record holds, or undefined where it holds none. */
function count(value: unknown): number | undefined {
	return typeof value === "number" && Number.isSafeInteger(value) && value >= 0
		? value
		: undefined;
}

/** One line of a node's cells, where it is a cell's record. */
function cellOf(line: string): Record<string, unknown> | undefined {
	if (line.trim() === "") return undefined;
	try {
		const said: unknown = JSON.parse(line);
		return isRecord(said) ? said : undefined;
	} catch {
		return undefined;
	}
}

/** A field of `said` that is itself a record, or an empty one. */
function within(
	said: Record<string, unknown>,
	field: string,
): Record<string, unknown> {
	const value = said[field];
	return isRecord(value) ? value : {};
}

/** A source's name: lowercase letters, as a node's table takes one. */
const SOURCE = /^[a-z]{1,16}$/;

/**
 * The receptors among `cells`, the JSON lines a node lists its cells
 * as, for `realm`: each named `source@machine`. `rounds` says how many
 * rounds a source's reader made here.
 */
export function receptorsOf(
	cells: string,
	realm: string,
	rounds: (source: string) => number | undefined = () => undefined,
): ReceptorRow[] {
	const rows: ReceptorRow[] = [];
	for (const line of cells.split("\n")) {
		const said = cellOf(line);
		if (said?.type !== "receptor" || typeof said.name !== "string") continue;
		const source = said.name.split("@")[0] ?? "";
		if (!SOURCE.test(source)) continue;
		const fed = within(said, "fed");
		rows.push({
			realm,
			source,
			state: typeof said.state === "string" ? said.state : "unheard",
			brought: count(within(said, "counts").today),
			wanted: count(said.wanted),
			sensedBy: count(said.sensed_by),
			fedHour: count(fed.hour),
			fedDay: count(fed.today),
			rounds: rounds(source),
		});
	}
	return rows.sort((a, b) => a.source.localeCompare(b.source));
}

/** A count as a cell of the table says it: a dash where none was said. */
function cell(value: number | undefined): string {
	return value === undefined ? "–" : String(value);
}

/** The section, as the measure's report holds it, written at `now`. */
export function formatReceptors(
	reads: readonly RealmRead[],
	now: number,
): string {
	const at = `${new Date(now).toISOString().slice(0, 16)}Z`;
	const lines = [`## What the Receptors Fed, as of ${at}`, ""];
	const rows = reads.flatMap((read) => read.rows);
	if (reads.length === 0) {
		lines.push("No mycelium node serves a realm on this machine.", "");
	} else if (rows.length === 0) {
		lines.push("No node here says a receptor.", "");
	} else {
		const sensed = rows.filter((row) => (row.sensedBy ?? 0) > 0).length;
		const fed = rows.reduce((sum, row) => sum + (row.fedDay ?? 0), 0);
		const short = reads.some(
			(read) => read.rows.length > 0 && ofRealm(read, now, true) !== undefined,
		);
		lines.push(
			`${sensed} of ${rows.length} receptors are sensed by a cell, and their nodes fed cells ${fed} times in the last day${short ? ", or since a node named beneath started" : ""}.`,
			"",
			"| Realm | Receptor | Stands | Brought in, last day | Units wanted | Cells sensing | Fed, last hour | Fed, last day | Reader's rounds, last day |",
			"|---|---|---|---:|---:|---:|---:|---:|---:|",
		);
		for (const row of rows) {
			lines.push(
				`| ${row.realm} | ${row.source} | ${row.state} | ${cell(row.brought)} | ${cell(row.wanted)} | ${cell(row.sensedBy)} | ${cell(row.fedHour)} | ${cell(row.fedDay)} | ${cell(row.rounds)} |`,
			);
		}
		lines.push("");
	}
	for (const read of reads) {
		const said = ofRealm(read, now, rows.length > 0);
		if (said !== undefined) lines.push(said, "");
	}
	lines.push(
		"Known wrong: cells sensing is of the minute this was written, where the rest is of the day before it; a cell is counted fed once a minute at most, and a node that started within the day counts no feeding from before its start unless it kept them; a dash is a count the node didn't say, as of a source its table doesn't say; a reader's rounds are those its unit ended well, whether or not a cell wanted a unit that round, and a source a daemon reads has none; what a fed cell then did is not read here.",
		"",
	);
	return lines.join("\n");
}

/**
 * What is said of one realm beneath the table: why its node couldn't
 * be asked, that it says no receptor where another's does (`others`),
 * or when it started, where that is within the day before `now`.
 */
function ofRealm(
	read: RealmRead,
	now: number,
	others: boolean,
): string | undefined {
	if (read.unread !== undefined) {
		return `The node of ${read.realm} couldn't be asked: ${read.unread}`;
	}
	if (read.rows.length === 0) {
		return others ? `The node of ${read.realm} says no receptor.` : undefined;
	}
	const { started } = read;
	if (started === undefined || started > now || now - started >= DAY_MS) {
		return undefined;
	}
	const at = `${new Date(started).toISOString().slice(0, 16)}Z`;
	return `The node of ${read.realm} started at ${at}, within the day.`;
}

/** The folder each realm's node on this machine serves its socket in. */
function socketsDir(): string | undefined {
	const runtime = process.env.XDG_RUNTIME_DIR;
	return runtime ? join(runtime, "mycelium") : undefined;
}

/** A realm's name, as a socket's file says it. */
const REALM_SOCKET = /^([a-z][a-z0-9-]{0,31})\.sock$/;

/**
 * The realms a node serves here: each socket in the runtime folder,
 * and the realm this process was told where it serves none, as on a
 * machine whose sessions ask a node through another socket.
 */
export function realmsHere(): string[] {
	const dir = socketsDir();
	let files: string[] = [];
	try {
		files = dir === undefined ? [] : readdirSync(dir);
	} catch {
		// No folder is a machine no node serves a socket on.
	}
	const served = files
		.map((file) => REALM_SOCKET.exec(file)?.[1])
		.filter((realm): realm is string => realm !== undefined);
	const told = process.env.MYCELIUM_REALM;
	return [...new Set(served.length > 0 || !told ? served : [told])].sort();
}

/** Why a command failed, on one line. */
function why(error: unknown): string {
	const said = error instanceof Error ? error.message : String(error);
	const line = said.split("\n")[0]?.trim() ?? "";
	return line.length > 140 ? `${line.slice(0, 139)}…` : line;
}

/** The cells the node of `realm` lists, a JSON line each. */
function cellsOf(realm: string): string {
	return execFileSync(
		nodesMycelium(),
		["cells", "--all", "--output", "json", "--realm", realm],
		{
			encoding: "utf8",
			timeout: ANSWER_WITHIN_MS,
			maxBuffer: ANSWER_AT_MOST,
			stdio: "pipe",
		},
	);
}

/**
 * When the node of `realm` started, in milliseconds, by the record it
 * keeps of itself beside its socket, or undefined where it keeps none.
 */
function startedOf(realm: string): number | undefined {
	const dir = socketsDir();
	if (dir === undefined) return undefined;
	try {
		const kept: unknown = JSON.parse(
			readFileSync(join(dir, `${realm}.node.json`), "utf8"),
		);
		const since = isRecord(kept) ? count(kept.since) : undefined;
		return since === undefined ? undefined : since * 1000;
	} catch {
		// No record, or one half written, is a start nothing says.
		return undefined;
	}
}

/**
 * How many rounds the reader of `source` ended well here from `since`,
 * by its unit's journal, or undefined where the journal says none or
 * can't be read: a source read by a daemon has no such unit.
 */
function roundsOf(source: string, since: number): number | undefined {
	try {
		const ended = execFileSync(
			"journalctl",
			[
				"--user",
				`--since=@${Math.floor(since / 1000)}`,
				"--output=cat",
				"--no-pager",
				`USER_UNIT=sense-reader-${source}.service`,
				"JOB_RESULT=done",
			],
			{
				encoding: "utf8",
				timeout: ANSWER_WITHIN_MS,
				maxBuffer: ANSWER_AT_MOST,
				stdio: "pipe",
			},
		);
		const rounds = ended.split("\n").filter((line) => line !== "").length;
		return rounds > 0 ? rounds : undefined;
	} catch {
		return undefined;
	}
}

/**
 * The section as of `now`, read from this machine: each of `realms`
 * asked for its cells through `cells` and for its node's start
 * through `started`, and each receptor's rounds since a day before
 * through `rounds`.
 */
export function receptorsSection(
	now: number,
	realms: readonly string[] = realmsHere(),
	cells: (realm: string) => string = cellsOf,
	rounds: (source: string, since: number) => number | undefined = roundsOf,
	started: (realm: string) => number | undefined = startedOf,
): string {
	const reads = realms.map((realm): RealmRead => {
		try {
			return {
				realm,
				rows: receptorsOf(cells(realm), realm, (source) =>
					rounds(source, now - DAY_MS),
				),
				started: started(realm),
			};
		} catch (error) {
			return { realm, rows: [], unread: why(error) };
		}
	});
	return formatReceptors(reads, now);
}

if (import.meta.main) {
	console.log(receptorsSection(Date.now()));
}
