/**
 * The person's put-off of a to-do, kept at the desk it was given at:
 * a pi window's `/needs`. The launcher keeps the same word in a file
 * of its own beside its to-do daemon; a machine with neither keeps it
 * here, so a to-do put off in a pi window stays off that window's
 * list. A done is not kept here: it is the to-do daemon's to keep and
 * to hand to the to-do's session, and stands only once that session
 * settles the to-do.
 *
 * A word is kept by the to-do's key with the saying it was given on:
 * when its session first raised it, and a digest of what it says,
 * whether it is ready among it, as the launcher reads a saying: one
 * put off for later waits on the person again once he can do it. The
 * count of its sayings is apart. It holds for as long as the to-do under
 * that key is that saying, however long that is: nothing here reads a
 * word's age, and none is let go for it. A to-do raised anew or said
 * in other words waits on the person again.
 *
 * The file holds no word of the to-do's and none of the person's: a
 * key, two times and a digest. It is written whole, for its account
 * alone, under the harness's own state, which a fence keeps read-only,
 * so no fenced command takes a to-do off the person's list.
 */

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isRecord } from "../internal/record.ts";
import { writeWhole } from "../internal/write-whole.ts";
import type { SaidToDo } from "./presence-to-dos.ts";

/** The version of the file this writes. */
const VERSION = 1;

/** One put-off kept: on which saying it was given, and when. */
export interface KeptWord {
	/** When the to-do's session first raised it, or "" where it says none. */
	readonly raised: string;
	/** A digest of what the to-do said as the word was given. */
	readonly says: string;
	/** When the word was given. */
	readonly at: string;
}

/** The words kept, by each to-do's key. */
export type KeptWords = ReadonlyMap<string, KeptWord>;

/**
 * A digest of what `toDo` says to the person: its words, how long it
 * takes, whether he can do it now, when and where it is done and its
 * steps. Not the count of its sayings, nor how it will be known done.
 */
function saysOf(toDo: SaidToDo): string {
	const said = [
		toDo.title,
		toDo.why ?? null,
		toDo.minutes,
		toDo.ready,
		toDo.when ?? null,
		toDo.at ?? null,
		toDo.deadline ?? null,
		toDo.machine ?? null,
		toDo.steps ?? null,
	];
	return createHash("sha256").update(JSON.stringify(said)).digest("hex");
}

/** Whether `value` is a word as the file keeps one. */
function isKeptWord(value: unknown): value is KeptWord {
	return (
		isRecord(value) &&
		typeof value.raised === "string" &&
		typeof value.says === "string" &&
		typeof value.at === "string"
	);
}

/**
 * The words `file` keeps, none where there is no file yet, or nothing
 * known where it can't be read or parsed: a reader then lists every
 * to-do, and a writer keeps its hands off what it couldn't read.
 */
export function wordsKept(file: string): KeptWords | undefined {
	let text: string;
	try {
		text = readFileSync(file, "utf8");
	} catch (error) {
		return isRecord(error) && error.code === "ENOENT" ? new Map() : undefined;
	}
	try {
		const read: unknown = JSON.parse(text);
		const words = isRecord(read) ? read.words : undefined;
		if (!isRecord(words)) return undefined;
		return new Map(
			Object.entries(words).filter((entry): entry is [string, KeptWord] =>
				isKeptWord(entry[1]),
			),
		);
	} catch {
		// Torn or no JSON: nothing known, as an unread file is.
		return undefined;
	}
}

/**
 * Whether a word among `kept` stands on the to-do under `key` as it
 * is said now: given on this saying of it, however long ago.
 */
export function wordStands(
	kept: KeptWords,
	key: string,
	toDo: SaidToDo,
): boolean {
	const word = kept.get(key);
	return (
		word !== undefined &&
		word.raised === (toDo.raisedAt ?? "") &&
		word.says === saysOf(toDo)
	);
}

/**
 * Keep the person's put-off of the to-do under `key`, as it is said
 * now, in `file`, in place of any word on that key. It throws where
 * the file stands and can't be read, or can't be written.
 */
export function keepPutOff(
	file: string,
	key: string,
	toDo: SaidToDo,
	now: Date = new Date(),
): void {
	const kept = wordsKept(file);
	if (kept === undefined) {
		throw new Error(`${file} stands and couldn't be read`);
	}
	const words = Object.fromEntries([
		...kept,
		[
			key,
			{
				raised: toDo.raisedAt ?? "",
				says: saysOf(toDo),
				at: now.toISOString(),
			} satisfies KeptWord,
		],
	]);
	writeWhole(file, JSON.stringify({ v: VERSION, words }, null, 2), {
		mode: 0o600,
	});
}
