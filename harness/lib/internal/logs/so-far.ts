/**
 * The message a session's model is writing, as far as it has got, kept
 * in a file beside the session's log while a reader follows that log.
 *
 * A session's log gains a model's message only whole, so a page that
 * follows the log shows nothing of a long reply until it ends. The
 * session has the message at each word, so while a reader follows its
 * log it writes the message so far beside it, and the reader says it
 * (so-far-said.ts) until the message lands as an entry.
 *
 * Two files, named for the log with its `.jsonl` taken off:
 *
 * - `.followed`, the follower's mark: empty, laid by the reader as it
 *   follows and laid again every few seconds. A session writes only
 *   while the mark's time is no older than {@link FOLLOWED_FOR_MS}, so
 *   a session nobody follows looks at one name a second while its
 *   model writes, and writes nothing.
 * - `.so-far.json`, the session's: one JSON object, `at` (when it was
 *   written, as an entry's `timestamp` is), `text` (every text part
 *   joined as it will read once landed), and where there is one
 *   `thinking` (the model's own thinking words, never a thought its
 *   provider withheld), `tool` (the name of the newest call, and none
 *   of what it was called with) and `cut`. It holds nothing its
 *   message's entry will not hold.
 *
 * The session's file is written whole to a name beside it and renamed
 * over, so a reader never meets a part of one, with the log's own
 * mode, in the log's folder, so whoever can read it can read the log.
 * Of the text, and of the thinking, the newest
 * {@link SO_FAR_MOST_BYTES} are kept, cut on a whole character, and
 * `cut` says the start was dropped.
 *
 * Neither file is opened through a link: a name beside a log could be
 * made one by whatever can write the folder.
 */

import {
	closeSync,
	constants,
	fchmodSync,
	fstatSync,
	lstatSync,
	lutimesSync,
	openSync,
	readSync,
	renameSync,
	rmSync,
	statSync,
	writeSync,
} from "node:fs";
import { isRecord } from "../record.ts";
import { opened } from "./recall-lines.ts";

/** The most kept of a message's text so far, and of its thinking, in bytes. */
export const SO_FAR_MOST_BYTES = 256 * 1024;

/** How long after a follower laid its mark a session takes its log as followed. */
export const FOLLOWED_FOR_MS = 15_000;

/**
 * The most of a file read as a message so far: both bounds, where
 * every byte is a character JSON writes as six, and the rest of it.
 */
const READ_MOST_BYTES = 16 * SO_FAR_MOST_BYTES;

/** The mode of a file beside a log that isn't written yet, as pi writes one. */
const UNWRITTEN_MODE = 0o600;

/** How a file is made that must not stand already, nor be a link. */
const MADE_FLAGS =
	constants.O_WRONLY |
	constants.O_CREAT |
	constants.O_EXCL |
	constants.O_NOFOLLOW;

/** A message as far as it is written. */
export interface SoFar {
	/** When the session wrote it. */
	readonly at: string;
	/** Its text parts joined, as they will read once it lands. */
	readonly text: string;
	/** What the model thought, in its own words. */
	readonly thinking?: string;
	/** The newest tool it calls, by name. */
	readonly tool?: string;
	/** Set where the start of its text or its thinking was dropped. */
	readonly cut?: true;
}

/** `log` with its ending taken off, which its two files are named from. */
function stemOf(log: string): string {
	return log.endsWith(".jsonl") ? log.slice(0, -".jsonl".length) : log;
}

/** Where the message so far of the session writing `log` is kept. */
export function soFarFile(log: string): string {
	return `${stemOf(log)}.so-far.json`;
}

/** Where a follower of `log` lays its mark. */
export function markOf(log: string): string {
	return `${stemOf(log)}.followed`;
}

/** The newest of `text` within the bound, and whether its start was dropped. */
function newestOf(text: string): {
	readonly kept: string;
	readonly cut: boolean;
} {
	// A character is three bytes at the most for each unit of its string.
	if (text.length * 3 <= SO_FAR_MOST_BYTES) return { kept: text, cut: false };
	const bytes = Buffer.from(text, "utf8");
	if (bytes.length <= SO_FAR_MOST_BYTES) return { kept: text, cut: false };
	let from = bytes.length - SO_FAR_MOST_BYTES;
	// Past the rest of a character the bound fell inside.
	while (from < bytes.length && ((bytes[from] ?? 0) & 0xc0) === 0x80) from += 1;
	return { kept: bytes.subarray(from).toString("utf8"), cut: true };
}

/** Each part of `content` of `type` whose `named` field is a string, joined. */
function joined(
	content: readonly unknown[],
	type: string,
	named: string,
): string {
	return content
		.map((part) => {
			if (!isRecord(part) || part.type !== type || part.redacted === true)
				return "";
			const words = part[named];
			return typeof words === "string" ? words : "";
		})
		.join("");
}

/**
 * What is said of `message` so far: nothing where it is no model's, or
 * holds no word, thought or call yet.
 */
export function soFarOf(message: unknown): Omit<SoFar, "at"> | undefined {
	if (!isRecord(message) || message.role !== "assistant") return undefined;
	const content = Array.isArray(message.content) ? message.content : [];
	const text = newestOf(joined(content, "text", "text"));
	const thinking = newestOf(joined(content, "thinking", "thinking"));
	const tool = content
		.map((part) =>
			isRecord(part) && part.type === "toolCall" ? part.name : undefined,
		)
		.filter((name) => typeof name === "string" && name !== "")
		.at(-1);
	if (text.kept === "" && thinking.kept === "" && tool === undefined)
		return undefined;
	return {
		text: text.kept,
		...(thinking.kept === "" ? {} : { thinking: thinking.kept }),
		...(typeof tool === "string" ? { tool } : {}),
		...(text.cut || thinking.cut ? { cut: true as const } : {}),
	};
}

/** The mode `log` has, or a new log's where it isn't written yet. */
function modeOf(log: string): number {
	try {
		return statSync(log).mode & 0o777;
	} catch {
		return UNWRITTEN_MODE;
	}
}

/**
 * Writes `soFar` as the message so far of the session writing `log`:
 * whole, to a name beside it that is then renamed over it. Throws
 * where the folder takes no file.
 */
export function writeSoFar(log: string, soFar: SoFar): void {
	const path = soFarFile(log);
	const part = `${path}.part`;
	const mode = modeOf(log);
	rmSync(part, { force: true });
	const fd = openSync(part, MADE_FLAGS, mode);
	try {
		// The mask may have taken from the mode asked for.
		fchmodSync(fd, mode);
		writeSync(fd, JSON.stringify(soFar));
	} finally {
		closeSync(fd);
	}
	renameSync(part, path);
}

/**
 * Says the message so far beside `log` is still its session's at `at`,
 * with nothing written. Throws where the file is gone.
 */
export function touchSoFar(log: string, at: number): void {
	lutimesSync(soFarFile(log), at / 1000, at / 1000);
}

/** Takes away the message so far beside `log`, where one stands. */
export function dropSoFar(log: string): void {
	try {
		rmSync(soFarFile(log), { force: true });
		rmSync(`${soFarFile(log)}.part`, { force: true });
	} catch {
		// A file that can't be taken away goes stale, and is said gone.
	}
}

/** A message so far as read, and when its file was last written or touched. */
export interface HeldSoFar {
	readonly soFar: SoFar;
	/** In milliseconds. */
	readonly written: number;
}

/**
 * The message so far kept beside `log`, or nothing where no file is
 * there, it is a link, it runs past what one may hold, or it is not
 * such an object. Only the fields a message so far has are read.
 */
export function readSoFar(log: string): HeldSoFar | undefined {
	const file = opened(soFarFile(log));
	if (file === undefined) return undefined;
	try {
		if (file.size > READ_MOST_BYTES) return undefined;
		const bytes = Buffer.alloc(file.size);
		const got = readSync(file.fd, bytes, 0, file.size, 0);
		const read: unknown = JSON.parse(bytes.subarray(0, got).toString("utf8"));
		if (!isRecord(read)) return undefined;
		const { at, text, thinking, tool, cut } = read;
		if (typeof at !== "string" || typeof text !== "string") return undefined;
		return {
			soFar: {
				at,
				text,
				...(typeof thinking === "string" ? { thinking } : {}),
				...(typeof tool === "string" ? { tool } : {}),
				...(cut === true ? { cut: true as const } : {}),
			},
			written: fstatSync(file.fd).mtimeMs,
		};
	} catch {
		// No JSON, or gone between its opening and its reading.
		return undefined;
	} finally {
		closeSync(file.fd);
	}
}

/**
 * Lays the follower's mark beside `log` as of `at`, and says whether
 * it stands: not where the folder takes no file, or a link stands
 * where the mark would.
 */
export function layMark(log: string, at: number): boolean {
	const mark = markOf(log);
	try {
		try {
			closeSync(openSync(mark, MADE_FLAGS, UNWRITTEN_MODE));
		} catch (error) {
			if ((error as NodeJS.ErrnoException).code !== "EEXIST") return false;
		}
		if (!lstatSync(mark).isFile()) return false;
		lutimesSync(mark, at / 1000, at / 1000);
		return true;
	} catch {
		return false;
	}
}

/** Takes the follower's mark beside `log` away, as its follower leaves. */
export function liftMark(log: string): void {
	try {
		rmSync(markOf(log), { force: true });
	} catch {
		// A mark that can't be taken away runs out by itself.
	}
}

/**
 * Until when the mark beside `log` says a reader follows it, in
 * milliseconds, or nothing where no mark is laid.
 */
export function followedUntil(log: string): number | undefined {
	try {
		const mark = lstatSync(markOf(log));
		return mark.isFile() ? mark.mtimeMs + FOLLOWED_FOR_MS : undefined;
	} catch {
		return undefined;
	}
}

/**
 * Takes away what an earlier run of the session writing `log` left
 * beside it: its message so far, and a mark whose time ran out by
 * `now`, which a follower that was killed leaves.
 */
export function clearSoFar(log: string, now: number): void {
	dropSoFar(log);
	const until = followedUntil(log);
	if (until !== undefined && until <= now) liftMark(log);
}
