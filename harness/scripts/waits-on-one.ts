/**
 * The count of waits on one named cell or machine, read from this
 * machine's own records with no pi session, as a timer or a hand does.
 *
 * It reads the mesh's messages (the folder's top and its day folders)
 * and each session log written in the last days, makes the count
 * `lib/mesh/waits-on-one.ts` describes, and prints it a row a day. A
 * machine holds only what its own sessions said and heard, so each
 * machine's count is its own: the same question heard on two machines
 * is in both. `--json` writes the days and every wait and ask counted,
 * for a reader to check a row against, or to join machines by id. A
 * record that can't be read is passed over, never thrown: the daily
 * measure carries this count and must still be written.
 *
 * The measure also offers the count where a run asked from another
 * machine may read it (`counts-shared.ts`), as numbers, days, acts'
 * names and cells' addresses. On a machine that keeps a second
 * realm's sessions it reads only the logs this realm's own record of
 * sessions names, so what it offers is this realm's alone. A cell
 * that owed this count "read on
 * his machines" asked a cell on that machine for it: on 17 December
 * the first such read passed through three cells.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/waits-on-one.ts [--days N] [--json <file>]
 *     [--mesh <folder>] [--sessions <folder>]
 */

import {
	closeSync,
	existsSync,
	openSync,
	readdirSync,
	readFileSync,
	readSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { basename, join } from "node:path";
import { StringDecoder } from "node:string_decoder";
import { sessionsDir } from "../extensions/spend-workflow/indexer.ts";
import {
	STANDING_ENTRY,
	type Standing,
} from "../extensions/standing-widget/standing.ts";
import {
	backupIndexPath,
	sessionLogs,
} from "../lib/internal/logs/session-logs.ts";
import { sessionRealm } from "../lib/internal/machine/realm.ts";
import {
	everyRealmsDir,
	stateDir,
	whyRealmsUnlisted,
} from "../lib/internal/paths.ts";
import { sessionRegistryDir } from "../lib/internal/quest/sessions/loaded.ts";
import { isRecord } from "../lib/internal/record.ts";
import type { Message } from "../lib/mesh/message.ts";
import { readMessage } from "../lib/mesh/message-file.ts";
import { aliasesIn } from "../lib/mesh/unanswered.ts";
import {
	type Ask,
	addressIn,
	asksOf,
	type Counted,
	countOf,
	onceEach,
	renderWaits,
	type Said,
	type Wait,
	waitsOf,
} from "../lib/mesh/waits-on-one.ts";
import {
	type LeftOut,
	type Counted as Shared,
	shareCounts,
} from "./counts-shared.ts";
import { nodesRealm } from "./runs-by-pair.ts";

const DAY_MS = 86_400_000;
/** How many days a count reads unless told: what the mesh keeps. */
const DAYS = 7;
/** How much of a log is read at a time: logs pass 400 MB. */
const CHUNK_BYTES = 1 << 22;
const DAY_FOLDER = /^\d{4}-\d{2}-\d{2}$/;
/** What a text may name a message by: the last part of its id. */
const NAMES_ONE = /[0-9a-f]{8,}/g;

/**
 * `message` holding of its text only what a count reads there: the
 * runs of hex a text names another message by. A week of a busy
 * machine's mesh is tens of thousands of messages of over a thousand
 * characters each, held at once: over one machine's 45,448 the
 * count's memory peaked at 889 MB with each text whole and at 507 MB
 * with it thinned. The kept text is copied, so it holds no part of
 * the text it was read from.
 */
function thinned(message: Message): Message {
	const named = message.text.match(NAMES_ONE) ?? [];
	return { ...message, text: Buffer.from(named.join(" ")).toString() };
}

/**
 * The messages in a mesh folder: its top and each day's folder, each
 * once, in the order sent. A link to another machine can write a moved
 * message back at the top, where it stays beside its day's copy. Each
 * holds of its text only what names another message.
 */
export function messagesIn(mesh: string): Message[] {
	const folder = join(mesh, "messages");
	const folders = [
		folder,
		...names(folder)
			.filter((name) => DAY_FOLDER.test(name))
			.map((name) => join(folder, name)),
	];
	const messages = new Map<string, Message>();
	for (const one of folders) {
		for (const name of names(one)) {
			if (!name.endsWith(".json")) continue;
			const message = readMessage(join(one, name));
			if (message !== undefined) messages.set(message.id, thinned(message));
		}
	}
	return [...messages.values()].sort((a, b) =>
		a.id < b.id ? -1 : a.id > b.id ? 1 : 0,
	);
}

function names(folder: string): string[] {
	try {
		return readdirSync(folder);
	} catch {
		// No such folder on this machine: it holds nothing.
		return [];
	}
}

/** A peer's presence, as far as the count reads it. */
interface Presence {
	readonly addresses: string[];
	readonly session?: string;
	readonly ended?: string;
}

/**
 * The presences a mesh folder holds: the addresses each peer goes by,
 * and which sessions are still there.
 */
function presencesIn(mesh: string): Presence[] {
	const folder = join(mesh, "presence");
	return names(folder).flatMap((name) => {
		try {
			const read: unknown = JSON.parse(
				readFileSync(join(folder, name), "utf8"),
			);
			if (!isRecord(read) || !Array.isArray(read.addresses)) return [];
			const addresses = read.addresses.filter(
				(one): one is string => typeof one === "string",
			);
			return [
				{
					addresses,
					...(typeof read.session === "string"
						? { session: read.session }
						: {}),
					...(typeof read.ended === "string" ? { ended: read.ended } : {}),
				},
			];
		} catch {
			// Removed or half written as it was read: its peer is passed over.
			return [];
		}
	});
}

/**
 * Each line of a file, read `chunkBytes` at a time, so a large log is
 * never held whole. A file that can't be opened gives nothing, and one
 * that stops reading part-way gives what was read.
 */
export function eachLine(
	path: string,
	take: (line: string) => void,
	chunkBytes = CHUNK_BYTES,
): void {
	let file: number;
	try {
		file = openSync(path, "r");
	} catch {
		// Removed since it was listed: nothing to read.
		return;
	}
	try {
		const chunk = Buffer.alloc(chunkBytes);
		// A chunk may end inside a character, which the decoder keeps for the next.
		const decoder = new StringDecoder("utf8");
		let rest = "";
		for (;;) {
			const read = readSync(file, chunk, 0, chunkBytes, null);
			if (read === 0) break;
			const text = decoder.write(chunk.subarray(0, read));
			const lines = (rest + text).split("\n");
			rest = lines.pop() ?? "";
			for (const line of lines) take(line);
		}
		if (rest !== "") take(rest);
	} catch {
		// A folder named as a log, or a disk error part-way: what was read stands.
	} finally {
		closeSync(file);
	}
}

const STANDING_MARK = `"customType":"${STANDING_ENTRY}"`;
const STAMP = /"timestamp":"([^"]+)"/g;
const CUSTOM = '{"type":"custom"';

/**
 * An entry's own stamp, read from its line without parsing it. Pi
 * writes a custom entry's stamp after its data and every other entry's
 * before its body, so it is the last a custom line says and the first
 * any other does: a stamp inside a tool's call or result is neither.
 */
function stampOf(line: string): number | undefined {
	const stamps = [...line.matchAll(STAMP)].map(([, stamp]) => stamp);
	const own = line.startsWith(CUSTOM) ? stamps.at(-1) : stamps[0];
	const when = own === undefined ? Number.NaN : Date.parse(own);
	return Number.isNaN(when) ? undefined : when;
}

/** The session the log at `path` is of, as its name says it. */
function sessionOf(path: string): string {
	const name = basename(path, ".jsonl");
	return name.slice(name.lastIndexOf("_") + 1);
}

/**
 * What one session's log says of its «waiting on» line: each change of
 * it, and the last moment the log holds.
 */
export function saidIn(path: string): {
	session: string;
	said: Said[];
	ended: number;
} {
	const session = sessionOf(path);
	const said: Said[] = [];
	let ended = 0;
	eachLine(path, (line) => {
		const when = stampOf(line);
		if (when !== undefined) ended = Math.max(ended, when);
		if (!line.includes(STANDING_MARK)) return;
		let entry: unknown;
		try {
			entry = JSON.parse(line);
		} catch {
			// A live session's torn last line.
			return;
		}
		if (!isRecord(entry) || entry.customType !== STANDING_ENTRY) return;
		const standing = isRecord(entry.data) ? (entry.data as Standing) : {};
		const waiting = standing.waitingOn;
		const text = typeof waiting?.text === "string" ? waiting.text : "";
		const at = typeof waiting?.at === "number" ? waiting.at : when;
		if (at !== undefined) said.push({ session, at, line: text });
	});
	return { session, said, ended };
}

/** What a count was read from, what it made, and every wait and ask in it. */
export interface Read extends Counted {
	readonly machine: string;
	readonly at: string;
	readonly logs: number;
	/** Logs of the span left unread as no session's of this realm. */
	readonly logsNotOurs: number;
	/** Sessions of the span whose log only the backup holds, which are not read. */
	readonly logsAway: number;
	readonly messages: number;
	readonly waits: readonly Wait[];
	readonly asks: readonly Ask[];
}

/**
 * The count of the `days` UTC days up to `now`, from this machine's
 * records. A line still standing in the log of a session that is on the
 * mesh yet stands until `now`: a cell parked on its wait writes nothing
 * while it waits, and its hours are the ones this counts. Given
 * `ours`, only the logs of the sessions it says yes to are read: a
 * machine keeps every realm's logs in one folder and no log says its
 * realm.
 */
export function count(where: {
	readonly mesh: string;
	readonly sessions: string;
	/** The backup's index, for how many sessions' logs are no longer here. */
	readonly index: string;
	readonly now: number;
	readonly days: number;
	/** Whether a session is this realm's; left out, every log is read. */
	readonly ours?: (session: string) => boolean;
}): Read {
	const since = (Math.floor(where.now / DAY_MS) - (where.days - 1)) * DAY_MS;
	const messages = messagesIn(where.mesh);
	const heard = new Set<string>();
	for (const message of messages) {
		heard.add(message.from);
		for (const group of message.to) {
			const address = addressIn(group);
			if (address !== undefined) heard.add(address);
		}
	}
	const presences = presencesIn(where.mesh);
	const there = new Set(
		presences.flatMap((one) =>
			one.ended === undefined && one.session !== undefined ? [one.session] : [],
		),
	);
	const { here, away } = sessionLogs(since, {
		sessionsDir: where.sessions,
		indexPath: where.index,
	});
	const { ours } = where;
	const logs = ours ? here.filter((log) => ours(sessionOf(log))) : here;
	const waits = onceEach(
		logs.flatMap((log) => {
			const { session, said, ended } = saidIn(log);
			// No log ends after the count, whatever a stamp in it says.
			const until = there.has(session) ? where.now : Math.min(ended, where.now);
			return waitsOf(said, until, heard);
		}),
	).filter((wait) => wait.to >= since);
	const asks = asksOf(messages, aliasesIn(presences));
	return {
		machine: hostname(),
		at: new Date(where.now).toISOString(),
		logs: logs.length,
		logsNotOurs: here.length - logs.length,
		logsAway: away.length,
		messages: messages.length,
		...countOf({ waits, asks, messages }, where.now, where.days),
		waits,
		asks: asks.filter((ask) => ask.at >= since),
	};
}

/** The count's name where a run from another machine reads it. */
const SHARED_AS = "waits-on-one";

/** A cell's address as such a count's row may hold one. */
const SIX = /^[A-Z0-9]{6}$/;

/**
 * The count as rows a run from another machine may read, offered for
 * `day`: a row a day, each day's most-asked cells, a row an act
 * over the span and a row an act of `day` itself, by which whoever
 * keeps what an act waits on reads its own day. They hold numbers,
 * days, acts' names and cells'
 * addresses, and never a word a session said: a wait's line is
 * written for the person. A cell asked under an address of other
 * than six characters is said as another cell.
 */
export function sharedOf(counted: Counted, day: string): Shared {
	const rows: Record<string, string | number>[] = [];
	for (const one of counted.days) {
		rows.push({
			kind: "day",
			day: one.day,
			sessions: one.sessions,
			needless: one.needless,
			"needless-hours": one.needlessHours,
			"one-place": one.onOnePlace,
			"one-place-hours": one.onOnePlaceHours,
			questions: one.questions,
			asks: one.asks,
			unanswered: one.unanswered,
			...(one.mostAskedShare === null
				? {}
				: { "share-to-most-asked": one.mostAskedShare }),
			...(one.medianMinutes === null
				? {}
				: { "median-minutes": one.medianMinutes }),
			...(one.slowMinutes === null ? {} : { "slow-minutes": one.slowMinutes }),
		});
		for (const [cell, asked] of one.mostAsked) {
			rows.push({
				kind: "asked",
				day: one.day,
				cell: SIX.test(cell) ? cell : "another cell",
				count: asked,
			});
		}
	}
	for (const act of counted.acts) {
		rows.push({
			kind: "act",
			act: act.act,
			safely: act.safely,
			waits: act.waits,
			hours: act.hours,
			"longest-hours": act.longestHours,
		});
	}
	const offered = counted.days.find((one) => one.day === day);
	for (const act of offered?.acts ?? []) {
		rows.push({
			kind: "day-act",
			day,
			act: act.act,
			safely: act.safely,
			waits: act.waits,
			hours: act.hours,
			"longest-hours": act.longestHours,
		});
	}
	return { name: SHARED_AS, day, rows };
}

/**
 * Why the mesh this run reads is not the work realm's, or undefined
 * where it is: the mesh read is the first realm's, which this
 * machine's node names.
 */
export function notWorksMesh(): string | undefined {
	return nodesRealm() !== "work" || sessionRealm().kind !== "home"
		? "this machine's mesh is not the work realm's"
		: undefined;
}

/**
 * Whether this machine keeps a second realm's sessions, or may: one
 * whose realms can't all be listed is taken to keep one.
 */
function keepsMoreRealms(): boolean {
	return (
		everyRealmsDir("state", "mesh-workflow").length > 1 ||
		whyRealmsUnlisted("state") !== undefined
	);
}

/**
 * Why a count that reads every session's log alike is of more than
 * the work realm, or undefined where it is of that realm alone. A
 * machine keeps every realm's session logs in one folder and no log
 * says its realm, so on a machine that keeps a second realm's
 * folders such a count can't tell its sessions apart, and stays
 * where it is. The waits are no such count: they read only the logs
 * this realm's record of sessions names (`oursHere`).
 */
export function beyondWork(): string | undefined {
	return (
		notWorksMesh() ??
		(keepsMoreRealms()
			? "this machine's sessions are of more than one realm"
			: undefined)
	);
}

/**
 * A session's id as a log's name holds it: anything else is no
 * session's, and is never joined to a folder's path.
 */
const A_SESSION = /^(?!\.\.?$)[A-Za-z0-9._-]+$/;

/**
 * Whether a session is this realm's, told by the hypha workflow's
 * record of each, which every realm keeps in a folder of its own. A
 * session that record doesn't name is taken to be another realm's,
 * so a log is left unread rather than counted into the wrong realm.
 */
function oursHere(): (session: string) => boolean {
	const sessions = sessionRegistryDir();
	return (session) =>
		A_SESSION.test(session) && existsSync(join(sessions, `${session}.json`));
}

/**
 * The count over the `days` to `now` as the daily measure takes it,
 * read from this machine's own mesh record and logs: its section,
 * and its rows offered for `day` where a run from another machine
 * reads them. The rows are offered only where the mesh read is the
 * work realm's, and on a machine that keeps a second realm's
 * sessions the count is of this realm's sessions alone
 * (`oursHere`), which its section says. A failure is said
 * in the section's place rather than costing the morning its whole
 * report, and its rows are left out in fixed words, since a
 * failure's own may name a path.
 */
export function waitsOfSpan(
	now: number,
	days: number,
	day: string,
): { readonly section: string; readonly counted: Shared | LeftOut } {
	try {
		const alone = keepsMoreRealms();
		const counted = count({
			mesh: stateDir("mesh-workflow"),
			sessions: sessionsDir(),
			index: backupIndexPath(),
			now,
			days,
			...(alone ? { ours: oursHere() } : {}),
		});
		const leftOut = notWorksMesh();
		const of = alone
			? `\nRead from the logs of this realm's sessions alone, ${counted.logs} of them: this machine keeps another realm's sessions too, and ${counted.logsNotOurs} logs this realm's record of sessions doesn't name were not read.\n`
			: "";
		return {
			section: `${renderWaits(counted).replace(/^#/gm, "##")}${of}`,
			counted:
				leftOut === undefined
					? sharedOf(counted, day)
					: { name: SHARED_AS, leftOut },
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## Waits on One Named Cell or Machine\n\nNot counted this time: ${why}\n`,
			counted: { name: SHARED_AS, leftOut: "it wasn't counted this time" },
		};
	}
}

/** How many days a count written for a closed day reaches back over. */
const CLOSED_DAYS = 7;

/**
 * Writes the count of the seven UTC days that end with the closed
 * `day` where a run from another machine reads it, and answers what
 * was written or left out, and why. For a machine no daily measure
 * runs on: a worker machine has no timer, and its sessions start
 * the count of its closed day themselves (`idle-cells.ts --sums`).
 * A line still standing stands to the day's end and no further.
 * `more` are other counts of the same day, written beside it.
 */
export function shareClosedDay(
	day: string,
	more: readonly (Shared | LeftOut)[] = [],
): string {
	const closes = Date.parse(`${day}T00:00:00.000Z`) + 86_400_000;
	const { counted } = waitsOfSpan(closes - 1, CLOSED_DAYS, day);
	return shareCounts(day, [counted, ...more], undefined);
}

const USAGE =
	"Usage: node scripts/waits-on-one.ts [--days N] [--json <file>] [--mesh <folder>] [--sessions <folder>]";
const OPTIONS = ["--days", "--json", "--mesh", "--sessions"] as const;

/** What a run was told, or what in its arguments it can't take. */
export type Told =
	| {
			readonly days: number;
			readonly json?: string;
			readonly mesh?: string;
			readonly sessions?: string;
	  }
	| { readonly stray: readonly string[] };

/**
 * The options in `args`, or every argument that is not an option this
 * takes with its value, so a mistyped run is refused rather than run as
 * a full count: `--days` is a whole number of days, one at least.
 */
export function told(args: readonly string[]): Told {
	const given = new Map<string, string>();
	const stray: string[] = [];
	for (let at = 0; at < args.length; at++) {
		const arg = args[at] ?? "";
		const value = args[at + 1];
		const known = OPTIONS.some((one) => one === arg);
		if (known && value !== undefined && !value.startsWith("--")) {
			given.set(arg, value);
			at++;
		} else stray.push(arg);
	}
	const days = Number(given.get("--days") ?? DAYS);
	if (!Number.isInteger(days) || days < 1) {
		stray.push(`--days ${given.get("--days")}`);
	}
	if (stray.length > 0) return { stray };
	const json = given.get("--json");
	const mesh = given.get("--mesh");
	const sessions = given.get("--sessions");
	return {
		days,
		...(json === undefined ? {} : { json }),
		...(mesh === undefined ? {} : { mesh }),
		...(sessions === undefined ? {} : { sessions }),
	};
}

function main(): void {
	const run = told(process.argv.slice(2));
	if ("stray" in run) {
		console.error(`Not an option this takes: ${run.stray.join(" ")}\n${USAGE}`);
		process.exit(2);
	}
	const counted = count({
		mesh: run.mesh ?? stateDir("mesh-workflow"),
		sessions: run.sessions ?? sessionsDir(),
		index: backupIndexPath(),
		now: Date.now(),
		days: run.days,
	});
	process.stdout.write(renderWaits(counted));
	process.stderr.write(
		`read ${counted.logs} logs and ${counted.messages} messages on ${counted.machine}; ${counted.logsAway} sessions' logs are held only by the backup and were not read\n`,
	);
	if (run.json !== undefined) {
		writeFileSync(run.json, `${JSON.stringify(counted, null, 1)}\n`);
	}
}

if (import.meta.main) {
	main();
}
