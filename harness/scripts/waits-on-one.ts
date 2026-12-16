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
 * for a reader to check a row against, or to join machines by id.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/waits-on-one.ts [--days N] [--json <file>]
 *     [--mesh <folder>] [--sessions <folder>]
 */

import {
	closeSync,
	openSync,
	readdirSync,
	readFileSync,
	readSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { basename, join } from "node:path";
import { StringDecoder } from "node:string_decoder";
import {
	STANDING_ENTRY,
	type Standing,
} from "../extensions/standing-widget/standing.ts";
import {
	backupIndexPath,
	sessionLogs,
} from "../lib/internal/logs/session-logs.ts";
import { sessionsDir, stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import type { Message } from "../lib/mesh/message.ts";
import { readMessage } from "../lib/mesh/message-file.ts";
import { aliasesIn } from "../lib/mesh/unanswered.ts";
import {
	type Ask,
	asksOf,
	type Counted,
	countOf,
	renderWaits,
	type Said,
	type Wait,
	waitsOf,
} from "../lib/mesh/waits-on-one.ts";

const DAY_MS = 86_400_000;
/** How many days a count reads unless told: what the mesh keeps. */
const DAYS = 7;
/** How much of a log is read at a time: logs pass 400 MB. */
const CHUNK_BYTES = 1 << 22;
const DAY_FOLDER = /^\d{4}-\d{2}-\d{2}$/;

/** The messages in a mesh folder: its top and each day's folder, in the order sent. */
export function messagesIn(mesh: string): Message[] {
	const folder = join(mesh, "messages");
	const folders = [
		folder,
		...names(folder)
			.filter((name) => DAY_FOLDER.test(name))
			.map((name) => join(folder, name)),
	];
	const messages = folders.flatMap((one) =>
		names(one)
			.filter((name) => name.endsWith(".json"))
			.flatMap((name) => readMessage(join(one, name)) ?? []),
	);
	return messages.sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
}

function names(folder: string): string[] {
	try {
		return readdirSync(folder);
	} catch {
		// No such folder on this machine: it holds nothing.
		return [];
	}
}

/** The presences a mesh folder holds, for the addresses each peer goes by. */
function presencesIn(
	mesh: string,
): { addresses: string[]; session?: string }[] {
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
			return typeof read.session === "string"
				? [{ addresses, session: read.session }]
				: [{ addresses }];
		} catch {
			// Removed or half written as it was read: its peer is passed over.
			return [];
		}
	});
}

/** Each line of a file, read a chunk at a time, so a large log is never held whole. */
function eachLine(path: string, take: (line: string) => void): void {
	let file: number;
	try {
		file = openSync(path, "r");
	} catch {
		// Removed since it was listed: nothing to read.
		return;
	}
	try {
		const chunk = Buffer.alloc(CHUNK_BYTES);
		// A chunk may end inside a character, which the decoder keeps for the next.
		const decoder = new StringDecoder("utf8");
		let rest = "";
		for (;;) {
			const read = readSync(file, chunk, 0, CHUNK_BYTES, null);
			if (read === 0) break;
			const text = decoder.write(chunk.subarray(0, read));
			const lines = (rest + text).split("\n");
			rest = lines.pop() ?? "";
			for (const line of lines) take(line);
		}
		if (rest !== "") take(rest);
	} finally {
		closeSync(file);
	}
}

const STANDING_MARK = `"customType":"${STANDING_ENTRY}"`;
const STAMP = /"timestamp":"([^"]+)"/g;

/** The last time a log line says, which the entry's own stamp is. */
function stampOf(line: string): number | undefined {
	let last: string | undefined;
	for (const [, stamp] of line.matchAll(STAMP)) last = stamp;
	const when = last === undefined ? Number.NaN : Date.parse(last);
	return Number.isNaN(when) ? undefined : when;
}

/**
 * What one session's log says of its «waiting on» line: each change of
 * it, and the last moment the log holds.
 */
export function saidIn(path: string): { said: Said[]; ended: number } {
	const name = basename(path, ".jsonl");
	const session = name.slice(name.lastIndexOf("_") + 1);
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
	return { said, ended };
}

/** What a count was read from, what it made, and every wait and ask in it. */
export interface Read extends Counted {
	readonly machine: string;
	readonly at: string;
	readonly logs: number;
	readonly messages: number;
	readonly waits: readonly Wait[];
	readonly asks: readonly Ask[];
}

/** The count of the `days` UTC days up to `now`, from this machine's records. */
export function count(where: {
	readonly mesh: string;
	readonly sessions: string;
	/** The backup's index, which lists the logs with the machine's own. */
	readonly index: string;
	readonly now: number;
	readonly days: number;
}): Read {
	const since = (Math.floor(where.now / DAY_MS) - (where.days - 1)) * DAY_MS;
	const messages = messagesIn(where.mesh);
	const heard = new Set<string>();
	for (const message of messages) {
		heard.add(message.from);
		for (const group of message.to) {
			if (group.startsWith("@")) heard.add(group.slice(1));
		}
	}
	const logs = sessionLogs(since, {
		sessionsDir: where.sessions,
		indexPath: where.index,
	}).here;
	const waits = logs
		.flatMap((log) => {
			const { said, ended } = saidIn(log);
			return waitsOf(said, ended, heard);
		})
		.filter((wait) => wait.to >= since);
	const asks = asksOf(messages, aliasesIn(presencesIn(where.mesh)));
	return {
		machine: hostname(),
		at: new Date(where.now).toISOString(),
		logs: logs.length,
		messages: messages.length,
		...countOf({ waits, asks, messages }, where.now, where.days),
		waits,
		asks: asks.filter((ask) => ask.at >= since),
	};
}

function main(): void {
	const args = process.argv.slice(2);
	const option = (name: string) => {
		const index = args.indexOf(name);
		return index >= 0 ? args[index + 1] : undefined;
	};
	const counted = count({
		mesh: option("--mesh") ?? stateDir("mesh-workflow"),
		sessions: option("--sessions") ?? sessionsDir(),
		index: backupIndexPath(),
		now: Date.now(),
		days: Number(option("--days") ?? DAYS),
	});
	process.stdout.write(renderWaits(counted));
	process.stderr.write(
		`read ${counted.logs} logs and ${counted.messages} messages on ${counted.machine}\n`,
	);
	const json = option("--json");
	if (json) writeFileSync(json, `${JSON.stringify(counted, null, 1)}\n`);
}

if (import.meta.main) {
	main();
}
