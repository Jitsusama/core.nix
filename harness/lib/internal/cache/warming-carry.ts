/**
 * An idle session's warming as kept on disk while no pi runs it: the
 * last request it sent, when its cache entry was last refreshed and how
 * many warms it has had. A session writes it as it shuts down for
 * anything but a reload, a pi host warms it on while the session is
 * parked, and the session's next start takes it back.
 *
 * The carry holds the conversation, so it is compressed, readable only
 * by its owner, written whole (a reader never sees half of one) and
 * holds no header that could carry a credential; its writer leaves
 * those out. A warm the host sends while the session is parked is kept
 * in a folder of its own, as a line of the record a warm leaves, for
 * the session's next start to record in its log, which no other writer
 * touches.
 *
 * A carry no host warms on says which budget its requests drew on
 * (`drawsOn`), and its file is given the time its entry was last
 * refreshed: a live session on the same budget warms it on
 * (extensions/compaction-workflow/warm-neighbours.ts), and learns which
 * carry is due from the folder's listing, reading none until it sends.
 */

import {
	appendFileSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
} from "node:fs";
import {
	appendFile as appendFileOff,
	mkdir as mkdirOff,
	readFile as readFileOff,
	utimes as utimesOff,
} from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";
import { gunzip, gunzipSync, gzip, gzipSync } from "node:zlib";
import { isGone } from "../files/errno.ts";
import { stateDir } from "../paths.ts";
import { sayAttended } from "../priority/attended.ts";
import { isRecord } from "../record.ts";
import { scrubSecrets } from "../secrets/secrets.ts";
import { writeWhole, writeWholeOff } from "../write-whole.ts";

const gzipOff = promisify(gzip);
const gunzipOff = promisify(gunzip);

/** What a session's warming carries while no pi runs it. */
export interface WarmingCarry {
	readonly sessionId: string;
	/** The last request the session's own turn sent, as it was sent. */
	readonly payload: unknown;
	/** Its headers, with none that could hold a credential. */
	readonly headers: Readonly<Record<string, string | null>>;
	readonly provider: string;
	readonly modelId: string;
	/** When the request was sent. */
	readonly at: number;
	/** When its cache entry was last read or written, by a turn or a warm. */
	readonly refreshedAt: number;
	/** The warms it has had since the request. */
	readonly warms: number;
	/**
	 * The budget its requests drew on, null for the machine's default,
	 * said only by a session no pi host runs: another key reads another
	 * cache, so only a session drawing on the same sends its warms.
	 */
	readonly drawsOn?: string | null;
}

/** No pending warm is kept longer than this for a session that never starts. */
export const PENDING_WARMS_LIFETIME_MS = 7 * 24 * 60 * 60_000;

/** Readable and writable by the owner alone: it is the conversation. */
const OWNER_ONLY = 0o600;
const OWNER_ONLY_DIR = 0o700;

/** Where warming carries live. */
export function warmingCarryDir(): string {
	return join(stateDir("compaction-workflow"), "warming");
}

/** Where warms sent while a session was parked wait for its next start. */
export function pendingWarmsDir(): string {
	return join(stateDir("compaction-workflow"), "warming-pending");
}

/**
 * Where live neighbours claim a carry's warm, a file for each writing
 * of a carry and each budget: read by whoever would move a carry, so
 * it moves none a neighbour is warming on now.
 */
export function warmingClaimsDir(): string {
	return join(stateDir("compaction-workflow"), "warming-claims");
}

/** A session id as a file's name, with nothing that could leave the folder. */
export function nameFor(sessionId: string): string {
	return sessionId.replace(/[^A-Za-z0-9._-]/g, "_");
}

/** What a carry's file name ends with, after its session's name. */
export const CARRY_SUFFIX = ".json.gz";

const carryFile = (dir: string, sessionId: string) =>
	join(dir, `${nameFor(sessionId)}${CARRY_SUFFIX}`);

const pendingFile = (dir: string, sessionId: string) =>
	join(dir, `${nameFor(sessionId)}.jsonl`);

/** Write a session's carry whole, compressed and readable only by its owner. */
export function writeWarmingCarry(dir: string, carry: WarmingCarry): void {
	mkdirSync(dir, { recursive: true, mode: OWNER_ONLY_DIR });
	writeWhole(carryFile(dir, carry.sessionId), gzipSync(JSON.stringify(carry)), {
		mode: OWNER_ONLY,
	});
}

/**
 * Write a session's carry as `writeWarmingCarry` does, off the thread:
 * a host shuts down every conversation it parks, many at once as it
 * restarts, and their compressing and writing held its loop. Once
 * `signal` aborts the carry is no longer the writer's, so it isn't put
 * in place; whether it was.
 */
export async function writeWarmingCarryOff(
	dir: string,
	carry: WarmingCarry,
	signal?: AbortSignal,
): Promise<boolean> {
	await mkdirOff(dir, { recursive: true, mode: OWNER_ONLY_DIR });
	const packed = await gzipOff(JSON.stringify(carry));
	if (signal?.aborted) return false;
	const file = carryFile(dir, carry.sessionId);
	const written = await writeWholeOff(file, packed, {
		mode: OWNER_ONLY,
		signal,
	});
	if (written && carry.drawsOn !== undefined) {
		const refreshed = new Date(carry.refreshedAt);
		// Gone already means its session started and took it, which is fine.
		await utimesOff(file, refreshed, refreshed).catch(() => undefined);
	}
	return written;
}

/**
 * Where the carry of `sessionId` is kept in `dir`: its file, whose
 * time says when its cache entry was last refreshed.
 */
export function warmingCarryFile(dir: string, sessionId: string): string {
	return carryFile(dir, sessionId);
}

/**
 * The carry of `sessionId` that `packed`, a carry's file's bytes, holds,
 * read as a carry's file is read where it lies; nothing where they are
 * no carry of that session, or unzip past `most` bytes where one is
 * given. For bytes that came from another machine, as a session moved
 * while no pi ran it brings its carry (../carry/parked-warm.ts): they
 * are held to a bound there, where a carry's own file is its writer's.
 */
export function warmingCarryIn(
	packed: Buffer,
	sessionId: string,
	most?: number,
): WarmingCarry | null {
	try {
		const unpacked =
			most === undefined
				? gunzipSync(packed)
				: gunzipSync(packed, { maxOutputLength: most });
		return carryFrom(unpacked, sessionId);
	} catch {
		// Bytes that will not read are a carry nobody can use.
		return null;
	}
}

/**
 * A header whose name says it may carry a credential, never written down;
 * one whose value is shaped like a credential is left out as well.
 */
const CREDENTIAL_HEADER =
	/authorization|api[-_]?key|cookie|token|secret|password/i;

/**
 * `headers` with none that could carry a credential, as a carry holds
 * them: for its writer, and for whoever lays a carry whose file
 * another could have written (../carry/parked-warm.ts), since every
 * header a carry holds is sent with each warm of it.
 */
export function withoutCredentials(
	headers: Readonly<Record<string, string | null | undefined>>,
): Record<string, string | null> {
	const kept: Record<string, string | null> = {};
	for (const [name, value] of Object.entries(headers)) {
		if (value === undefined || CREDENTIAL_HEADER.test(name)) continue;
		if (scrubSecrets(value ?? "").kinds.length === 0) kept[name] = value;
	}
	return kept;
}

/** A session's carry, left where it is, or nothing when none reads as one. */
export function readWarmingCarry(
	dir: string,
	sessionId: string,
): WarmingCarry | null {
	let raw: Buffer;
	try {
		raw = readFileSync(carryFile(dir, sessionId));
	} catch {
		// No file is the usual case: nothing was kept for this session.
		return null;
	}
	return warmingCarryIn(raw, sessionId);
}

/**
 * A session's carry as `readWarmingCarry` reads it, off the thread: a
 * host reads each parked conversation's whole last request before each
 * warm, and reading and unpacking it there held its loop for seconds
 * while the disk was slow. A file that couldn't be read, rather than
 * none there, rejects, so the host can say so.
 */
export async function readWarmingCarryOff(
	dir: string,
	sessionId: string,
): Promise<WarmingCarry | null> {
	let raw: Buffer;
	try {
		raw = await readFileOff(carryFile(dir, sessionId));
	} catch (error) {
		// No file is the usual case: nothing was kept for this session.
		if (isGone(error)) return null;
		throw error;
	}
	try {
		return carryFrom(await gunzipOff(raw), sessionId);
	} catch {
		// A file that will not read is one nobody can use.
		return null;
	}
}

/**
 * The carry an unpacked file holds for `sessionId`, or nothing; throws on
 * one that won't parse. Its headers come back with the person's attended
 * mark taken off (`attended.ts`), whatever the file says: every warm sent
 * from a carry goes out while nobody waits on it, whether the session's
 * next start or a host warming it parked sends it, and a carry written
 * before the mark was taken off at capture still holds it.
 */
function carryFrom(unpacked: Buffer, sessionId: string): WarmingCarry | null {
	const carry: unknown = JSON.parse(unpacked.toString("utf8"));
	if (!isCarry(carry) || carry.sessionId !== sessionId) return null;
	const headers = { ...carry.headers };
	sayAttended(headers, false);
	return { ...carry, headers };
}

/** A session's carry taken back, its file removed, or nothing. */
export function takeWarmingCarry(
	dir: string,
	sessionId: string,
): WarmingCarry | null {
	const carry = readWarmingCarry(dir, sessionId);
	rmSync(carryFile(dir, sessionId), { force: true });
	return carry;
}

/** Keep a warm sent while the session was parked, for its next start. */
export function addPendingWarm(
	dir: string,
	sessionId: string,
	record: Readonly<Record<string, unknown>>,
): void {
	mkdirSync(dir, { recursive: true, mode: OWNER_ONLY_DIR });
	appendFileSync(pendingFile(dir, sessionId), `${JSON.stringify(record)}\n`, {
		mode: OWNER_ONLY,
	});
}

/** Keep a warm as `addPendingWarm` does, off the thread, as a host does. */
export async function addPendingWarmOff(
	dir: string,
	sessionId: string,
	record: Readonly<Record<string, unknown>>,
): Promise<void> {
	await mkdirOff(dir, { recursive: true, mode: OWNER_ONLY_DIR });
	await appendFileOff(
		pendingFile(dir, sessionId),
		`${JSON.stringify(record)}\n`,
		{ mode: OWNER_ONLY },
	);
}

/** The warms kept for a session while it was parked, taken once. */
export function takePendingWarms(
	dir: string,
	sessionId: string,
): Record<string, unknown>[] {
	const file = pendingFile(dir, sessionId);
	let text: string;
	try {
		text = readFileSync(file, "utf8");
	} catch {
		// None kept: its host sent no warm while it was parked.
		return [];
	}
	rmSync(file, { force: true });
	return text.split("\n").flatMap((line) => {
		try {
			const record: unknown = line === "" ? undefined : JSON.parse(line);
			return isRecord(record) ? [record] : [];
		} catch {
			// A line cut short by a crash as it was appended says nothing.
			return [];
		}
	});
}

/** Remove what was kept for sessions that have not started in a week. */
export function sweepPendingWarms(dir: string, now = Date.now()): void {
	let names: string[];
	try {
		names = readdirSync(dir);
	} catch {
		// Nothing has been kept yet, so there is nothing to sweep.
		return;
	}
	for (const name of names) {
		const file = join(dir, name);
		try {
			if (now - statSync(file).mtimeMs > PENDING_WARMS_LIFETIME_MS)
				rmSync(file, { force: true });
		} catch {
			// Taken by its session as it was looked at, which is the same end.
		}
	}
}

function isCarry(value: unknown): value is WarmingCarry {
	if (!isRecord(value) || !isRecord(value.headers)) return false;
	return (
		typeof value.sessionId === "string" &&
		"payload" in value &&
		typeof value.provider === "string" &&
		typeof value.modelId === "string" &&
		typeof value.at === "number" &&
		typeof value.refreshedAt === "number" &&
		typeof value.warms === "number" &&
		(value.drawsOn === undefined ||
			value.drawsOn === null ||
			typeof value.drawsOn === "string") &&
		Object.values(value.headers).every(
			(header) => typeof header === "string" || header === null,
		)
	);
}
