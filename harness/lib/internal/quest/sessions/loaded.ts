/**
 * Which quest a session has loaded, read from the session registry.
 *
 * In the library rather than the quest workflow, because other
 * extensions want the answer and extensions do not import one another:
 * a review round picks its roster by the quest it is working on. The
 * registry is the quest workflow's own record of each session, written
 * whenever a quest is loaded or put down, so reading it is asking the
 * workflow without reaching into it.
 */

import { readdir, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { type Booted, machineBooted } from "../../machine/booted.ts";
import { stateDir } from "../../paths.ts";
import {
	parseSessionRecord,
	type SessionRecord,
	wasLost,
} from "./session-registry.ts";

/** Where the quest workflow keeps one record per session. */
export function sessionRegistryDir(): string {
	return join(stateDir("quest-workflow"), "sessions");
}

/**
 * Session ids are uuids, so anything else is either corruption or an
 * attempt to escape the directory, and is never read.
 */
const SAFE_SESSION_ID = /^[A-Za-z0-9._-]+$/;

/**
 * The sessions nobody closed: those whose record is still open, and
 * those a crash or a signal took away, such as every session when the
 * machine shuts down. Restore offers the lost ones back, so what they
 * hold is still theirs. Only a quit or a swap is someone's choice.
 *
 * Given `lostSince`, a session lost before it no longer counts: one
 * nobody brought back in that long is one nobody is waiting on, and
 * on 11 November 197 such sessions, lost over eight days, held 405
 * trees between them. It is counted from the later of its end and the
 * machine's boot, as a park is: nobody could bring it back while the
 * machine was off, so a session a stop of sixteen days took read as
 * lost sixteen days, and the first sweep after the boot would have
 * taken its trees before restore had offered it once. Its end alone
 * counts where the machine won't say when it booted.
 *
 * Given it, a parked session counts too, from the later of its park
 * and the machine's boot. While its marker stands a parked session is
 * on the mesh, and holds its trees by that; a boot ends every marker,
 * so until it is woken its record is the one sign of it left. On 10
 * December a boot turned 55 parked sessions' trees from held to ended
 * in the first sweep after it. Its park alone counts where the
 * machine won't say when it booted. Nothing here says which boot a
 * park or a loss was in, so every later boot counts it again for as
 * long, and a record closed for good while parked still reads parked:
 * both keep a tree longer than they need, never shorter. With no
 * `lostSince` a parked session isn't counted at all.
 *
 * Given `ended`, a session its word names is left out
 * ({@link passedOver}).
 */
export async function sessionsNobodyClosed(
	dir: string = sessionRegistryDir(),
	lostSince?: number,
	booted: Booted = machineBooted,
	ended?: EndedAsk,
): Promise<ReadonlySet<string>> {
	const records = await everyRecord(dir);
	const counted = records
		.filter((record) => nobodyClosed(record, lostSince, booted))
		.map((record) => record.sessionId);
	const out = await passedOver(dir, counted, ended);
	return new Set(counted.filter((id) => !out.has(id)));
}

/** Another's word of which sessions ended, and how far it knows. */
export interface EndedWord {
	/** The sessions that ended, by id. */
	sessions: ReadonlySet<string>;
	/**
	 * When the word was asked for, in milliseconds since the epoch: it
	 * knows of nothing later.
	 */
	since: number;
}

/** Which sessions a record counts no more, by another's word of their end. */
export interface EndedAsk {
	/** The word, asked for only where some record it may pass over counts. */
	by(): Promise<EndedWord>;
	/**
	 * The sessions something other than a record shows, as the mesh and
	 * the hosts' rosters do: none of them is passed over, nor is the
	 * word asked for on their account.
	 */
	shown?(): Promise<ReadonlySet<string>>;
	/** Told of each session whose record was left out by it. */
	passed?(sessionId: string): void;
}

/**
 * Those of `counted`, sessions the records in `dir` count, that the
 * word of `ended` passes over: each it names that nothing else shows
 * and whose record was last written before the word was asked for. A
 * running session writes its record each minute and a restore or a
 * wake writes it at once, so a record written since is of a session
 * that came back after the word, which then says nothing of it. A
 * record that can't be dated is not passed over.
 */
async function passedOver(
	dir: string,
	counted: readonly string[],
	ended: EndedAsk | undefined,
): Promise<ReadonlySet<string>> {
	const out = new Set<string>();
	if (ended === undefined || counted.length === 0) return out;
	const shown = (await ended.shown?.()) ?? new Set<string>();
	const alone = counted.filter((id) => !shown.has(id));
	if (alone.length === 0) return out;
	const word = await ended.by();
	for (const id of alone) {
		if (!word.sessions.has(id) || !SAFE_SESSION_ID.test(id)) continue;
		try {
			const written = (await stat(join(dir, `${id}.json`))).mtimeMs;
			if (written >= word.since) continue;
		} catch {
			// Gone since the listing: nothing here says when it was written.
			continue;
		}
		out.add(id);
		ended.passed?.(id);
	}
	return out;
}

/** What bounds how long a parked session's folder keeps what it lies in. */
export interface ParkedFolders {
	/** A session parked before this, in milliseconds, keeps its folder no more. */
	since: number;
	/** Whether a quest, by its id, is concluded or retired. */
	sealed(quest: string): boolean;
	/** Told of each parked session whose folder is left out, and by which rule. */
	passed?(sessionId: string, why: "aged" | "sealed"): void;
}

/**
 * The working folders of every session that may work in one again:
 * those {@link sessionsNobodyClosed} names, and those parked, which a
 * wake takes up in the folder they left. A hosted conversation's folder
 * is no process's working folder, so this is the only sign of it. One
 * resumed by its log's file and gone on with in another folder is
 * recorded in its log's, so the folder its pi runs in is named too.
 *
 * Given `parks`, a parked session's folder counts only while its park
 * is no older than `parks.since` and its quest isn't sealed. With no
 * clock its record counted it for ever: on 16 December a Mac's
 * records still named three sessions parked 17, 21 and 28 November. No boot starts this clock again, as
 * one does a parked session's hold on the trees its record names: a
 * machine booted each week would otherwise free nothing.
 *
 * Given `ended`, a session its word names counts no folder
 * ({@link passedOver}).
 */
export async function foldersOfSessionsNobodyClosed(
	dir: string = sessionRegistryDir(),
	lostSince?: number,
	parks?: ParkedFolders,
	ended?: EndedAsk,
): Promise<string[]> {
	const records = await everyRecord(dir);
	const counted = records.filter((record) =>
		record.closedAt && record.endReason === "parked"
			? parkKeepsFolder(record, record.closedAt, parks)
			: nobodyClosed(record, lostSince),
	);
	const out = await passedOver(
		dir,
		counted.map((record) => record.sessionId),
		ended,
	);
	return counted
		.filter((record) => !out.has(record.sessionId))
		.flatMap((record) =>
			typeof record.ranIn === "string"
				? [record.cwd, record.ranIn]
				: [record.cwd],
		);
}

/** Whether a session parked at `closedAt` still keeps its folder. */
function parkKeepsFolder(
	record: SessionRecord,
	closedAt: string,
	parks: ParkedFolders | undefined,
): boolean {
	if (parks === undefined) return true;
	// A date that won't parse is not aged, as nothing can count from
	// it, and its quest still decides. The age is read first, as the
	// cheaper: a quest's status is a walk.
	const parked = Date.parse(closedAt);
	if (Number.isFinite(parked) && parked < parks.since) {
		parks.passed?.(record.sessionId, "aged");
		return false;
	}
	if (record.quest !== undefined && parks.sealed(record.quest)) {
		parks.passed?.(record.sessionId, "sealed");
		return false;
	}
	return true;
}

function nobodyClosed(
	record: SessionRecord,
	lostSince?: number,
	booted?: Booted,
): boolean {
	if (!record.closedAt) return true;
	const closed = Date.parse(record.closedAt);
	const lost = wasLost(record);
	if (lostSince === undefined) return lost;
	if (!lost && record.endReason !== "parked") return false;
	// Both are held from the boot where that came later: the boot ended
	// a park's marker, and with it the one sign the mesh had of the
	// session, and nobody could restore a lost one while the machine
	// was off.
	return Math.max(closed, booted?.() ?? Number.NEGATIVE_INFINITY) >= lostSince;
}

/** Every session record that reads, in no order. */
async function everyRecord(dir: string): Promise<SessionRecord[]> {
	let names: string[];
	try {
		names = await readdir(dir);
	} catch {
		// No registry is a machine where no session has loaded a quest.
		return [];
	}
	const records = await Promise.all(
		names
			.filter((name) => name.endsWith(".json"))
			.map(async (name) => {
				try {
					return parseSessionRecord(
						JSON.parse(await readFile(join(dir, name), "utf8")),
					);
				} catch {
					// Gone since the listing, or half written: a record that will
					// not read names no session anybody could trust.
					return undefined;
				}
			}),
	);
	return records.filter(
		(record): record is SessionRecord => record !== undefined,
	);
}

/**
 * The hyphae that sessions nobody closed are on, by long id, across
 * the registries at `dirs`. A session lost however long ago counts:
 * what asks this renames a record's folder, and a session brought
 * back holds the folder it was on by its path.
 */
export async function questsSessionsAreOn(
	dirs: readonly string[] = [sessionRegistryDir()],
): Promise<ReadonlySet<string>> {
	const on = new Set<string>();
	for (const dir of dirs) {
		for (const record of await everyRecord(dir)) {
			if (record.quest !== undefined && nobodyClosed(record))
				on.add(record.quest);
		}
	}
	return on;
}

/** Whether an error says only that nothing is there. */
function isMissing(error: unknown): boolean {
	return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/**
 * The quest a session's record names, or undefined where it names
 * none: no record is a session the quest workflow never saw, which is
 * a session with no quest loaded. A record that is there and can't be
 * read or parsed throws, for a caller that shows what it last read
 * rather than nothing.
 */
export async function questRecordedIn(
	sessionId: string,
	dir: string = sessionRegistryDir(),
): Promise<string | undefined> {
	if (!SAFE_SESSION_ID.test(sessionId)) return undefined;
	let text: string;
	try {
		text = await readFile(join(dir, `${sessionId}.json`), "utf8");
	} catch (error) {
		if (isMissing(error)) return undefined;
		throw error;
	}
	return parseSessionRecord(JSON.parse(text))?.quest;
}

/** The quest a session has loaded now, or undefined when it has none. */
export async function questLoadedIn(
	sessionId: string,
	dir: string = sessionRegistryDir(),
): Promise<string | undefined> {
	try {
		return await questRecordedIn(sessionId, dir);
	} catch {
		// A record that can't be read or will not parse names no quest
		// anybody could trust, and a roster choice is not worth failing a
		// round over.
		return undefined;
	}
}
