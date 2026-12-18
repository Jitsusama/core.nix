/**
 * What is kept of the boots that ended (boots-ended.ts), in a file
 * beside the session records: `boots-ended.json`, written whole by
 * rename as the restore file is, by whichever pi reads the records.
 * Two that write at once write the same reading or the later one's;
 * a boot's end only moves later and a boot read as the last stays so,
 * so neither takes anything from the other.
 */

import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { currentBootToken } from "../../boot-token.ts";
import { stateDir } from "../../paths.ts";
import { isRecord } from "../../record.ts";
import { atomicWriteFile } from "../io.ts";
import {
	type BootEnded,
	type BootsEnded,
	type BootsSaid,
	bootsSeen,
	NO_BOOTS,
	offeredBack,
	type PersonsWord,
} from "./boots-ended.ts";
import { parseSessionRecord, type SessionRecord } from "./session-registry.ts";

/** The version of the file's shape. */
const BOOTS_FILE_VERSION = 1;

/** Where the boots are kept, in the folder that holds the records' own. */
export function bootsEndedPath(
	folder: string = stateDir("quest-workflow"),
): string {
	return join(folder, "boots-ended.json");
}

/** One boot as the file keeps it, or nothing where it reads as none. */
function bootIn(value: unknown): BootEnded | undefined {
	if (!isRecord(value)) return undefined;
	const { end, seenFrom, letGo } = value;
	return {
		...(typeof end === "string" && !Number.isNaN(Date.parse(end))
			? { end }
			: {}),
		...(typeof seenFrom === "string" && seenFrom !== "" ? { seenFrom } : {}),
		...(letGo === true ? { letGo } : {}),
	};
}

/**
 * What the file at `path` keeps of the boots, or nothing kept where it
 * is missing or reads as another shape: the records then say which
 * boot ended last, as they did before any was kept.
 */
export function readBootsEnded(path: string = bootsEndedPath()): BootsEnded {
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(path, "utf8"));
	} catch {
		// No file yet, or a torn one: nothing is kept.
		return NO_BOOTS;
	}
	if (!isRecord(said) || !isRecord(said.boots)) return NO_BOOTS;
	const boots: Record<string, BootEnded> = {};
	for (const [token, value] of Object.entries(said.boots)) {
		const boot = bootIn(value);
		if (boot !== undefined) boots[token] = boot;
	}
	const forgotten = Array.isArray(said.forgotten)
		? said.forgotten.filter((id): id is string => typeof id === "string")
		: [];
	return { boots, forgotten };
}

/**
 * Read what is kept at `path`, see `records` by it from `thisBoot`
 * ({@link bootsSeen}) and keep what that makes, written only where it
 * says something new. Best-effort: a file that can't be written leaves
 * the last one, and this reading is answered all the same.
 */
export function keepBootsEnded(
	path: string,
	records: readonly SessionRecord[],
	thisBoot: string | undefined,
	said: BootsSaid = {},
): BootsEnded {
	const known = readBootsEnded(path);
	const seen = bootsSeen(known, records, thisBoot, said);
	const text = (kept: BootsEnded) =>
		`${JSON.stringify({ v: BOOTS_FILE_VERSION, ...kept }, null, 2)}\n`;
	if (text(seen) === text(known)) return seen;
	try {
		mkdirSync(dirname(path), { recursive: true });
		atomicWriteFile(path, text(seen));
	} catch {
		// The next reading keeps it; until then the records alone say.
	}
	return seen;
}

/**
 * What the person said of the offer in the file at `path`, which
 * whatever shows the offer keeps: `putOff`, the token of the boot whose
 * offer they put off, and `forgotten`, the ids of sessions they
 * forgot. Nothing said where the file is missing or reads as neither.
 */
export function personsWordAt(path: string): PersonsWord {
	let said: unknown;
	try {
		said = JSON.parse(readFileSync(path, "utf8"));
	} catch {
		// Nothing shows the offer here, or it has kept nothing yet.
		return {};
	}
	if (!isRecord(said)) return {};
	const { putOff, forgotten } = said;
	return {
		...(typeof putOff === "string" && putOff !== "" ? { putOff } : {}),
		...(Array.isArray(forgotten)
			? {
					forgotten: forgotten.filter(
						(id): id is string => typeof id === "string",
					),
				}
			: {}),
	};
}

/** What a session's id may contain, as a record's file is named. */
const SAFE_SESSION_ID = /^[A-Za-z0-9._-]+$/;

/** Where one session's standing with restore is read. */
export interface OfferedAt {
	/** The folder of session records. */
	readonly registry: string;
	/** The file the boots are kept in; the one beside `registry` by default. */
	readonly boots?: string;
	/** This boot's token; the machine's own unless given. */
	readonly thisBoot?: string | undefined;
}

/** Whether `record` is still offered back, by the boots kept beside `at.registry`. */
export function recordStillOffered(
	record: SessionRecord,
	at: OfferedAt,
): boolean {
	const thisBoot = "thisBoot" in at ? at.thisBoot : currentBootToken();
	if (thisBoot === undefined) return false;
	const kept = readBootsEnded(at.boots ?? bootsEndedPath(dirname(at.registry)));
	return offeredBack(record, thisBoot, kept);
}

/**
 * Whether restore still offers `session` back, by its record in
 * `at.registry` and the boots kept beside it ({@link offeredBack}).
 * False for a session with no record that reads, and where this boot
 * can't be told from another.
 */
export function restoreStillOffers(session: string, at: OfferedAt): boolean {
	if (!SAFE_SESSION_ID.test(session)) return false;
	let record: SessionRecord | undefined;
	try {
		record = parseSessionRecord(
			JSON.parse(readFileSync(join(at.registry, `${session}.json`), "utf8")),
		);
	} catch {
		// No record, or a torn one, names no session restore could offer.
		return false;
	}
	return record !== undefined && recordStillOffered(record, at);
}
