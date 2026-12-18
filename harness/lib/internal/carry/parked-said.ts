/**
 * What a done file says of a session that left at rest, as the
 * machine it lands on reads it: `landsParked`, that its landing may
 * park it with no pi started, and `parked`, what its park kept that
 * no log holds (parked-lands.ts says what the landing does with each).
 *
 * The machine it left writes both (parked-along.ts). A done file lies
 * in the hypha's scratch, which a fenced command of the hypha can
 * write, so each field is read as a done file's other fields are: by
 * its own kind, within a bound, and nothing here is believed for more
 * than it is. Only `landsParked: true` asks a parked landing, and a
 * `parked` any part of which doesn't hold up asks none: the session
 * then lands awake, as every arrival did before, which costs it a
 * start where a wrong park would leave it resting unheard.
 *
 * The file its holder woke it on where it left, `wake`, is that
 * machine's own and is never read here.
 */

import { isRecord } from "../record.ts";

/** The most addresses a parked session answers to that are read. */
const MOST_ADDRESSES = 64;

/** The longest address, time or flag word read. */
const MOST_WORD = 256;

/** The most words of the flags its next start is given again. */
const MOST_FLAGS = 8;

/** A file's name beside the done file: no path, no flag, nothing hidden. */
const BESIDE = /^[A-Za-z0-9_][A-Za-z0-9._-]{0,254}$/;

/** A file a parked session's done file names beside it, with its bytes where said. */
export interface NamedBeside {
	readonly file: string;
	/** The bytes it held as it was written, where its done file says. */
	readonly bytes?: number;
}

/** What a session's park kept, as its done file says it. */
export interface ParkedCame {
	/** The mesh addresses it answers to, its signature first. */
	readonly addresses: readonly string[];
	/** When it parked where it left, as an ISO time. */
	readonly parkedAt: string;
	/** The idle limit it parked under, in milliseconds. */
	readonly afterMs?: number;
	/** It parked between turns of a run, to go on in its next start. */
	readonly goesOn?: true;
	/** The instant a timed wake of it falls, as an ISO time. */
	readonly wakesAt?: string;
	/** Its cache carry, exactly as it lay where it left. */
	readonly warm?: NamedBeside;
	/** The warms sent while it was parked, a line each. */
	readonly pendingWarms?: NamedBeside;
	/** The flags its next start is given again, as it was started with them. */
	readonly flags: readonly string[];
}

/** What a done file says of how its session lands. */
export type ParkedSaid =
	| { readonly lands: "awake" }
	| { readonly lands: "parked"; readonly parked: ParkedCame }
	| { readonly lands: "unread"; readonly why: string };

/**
 * What `done`, a done file as it was read, says of landing its
 * session parked: nothing of it, which is every done file from before
 * the word and every session that left to go on; a park that holds
 * up; or why what it says of one doesn't.
 */
export function parkedSaidIn(done: unknown): ParkedSaid {
	if (!isRecord(done) || done.landsParked !== true) return { lands: "awake" };
	const said = done.parked;
	if (!isRecord(said)) {
		return unread("it says landsParked and names no parked object");
	}
	const addresses = wordsIn(said.addresses, MOST_ADDRESSES);
	if (addresses === undefined || addresses.length === 0) {
		return unread(
			`its addresses are not a list of one to ${MOST_ADDRESSES} words`,
		);
	}
	const parkedAt = instantIn(said.parkedAt);
	if (parkedAt === undefined) return unread("its parkedAt is no time");
	const { afterMs, goesOn } = said;
	if (afterMs !== undefined && !isCount(afterMs)) {
		return unread("its afterMs is no count of milliseconds");
	}
	if (goesOn !== undefined && goesOn !== true) {
		return unread("its goesOn is said and isn't true");
	}
	const wakesAt = said.wakesAt === undefined ? "" : instantIn(said.wakesAt);
	if (wakesAt === undefined) return unread("its wakesAt is no time");
	const warm = besideIn(said.warm, said.warmBytes);
	if (warm === "unread") {
		return unread("its warm names no file beside it, or no count of bytes");
	}
	const pendingWarms = besideIn(said.pendingWarms, said.pendingWarmsBytes);
	if (pendingWarms === "unread") {
		return unread(
			"its pendingWarms names no file beside it, or no count of bytes",
		);
	}
	const flags = said.flags === undefined ? [] : wordsIn(said.flags, MOST_FLAGS);
	if (flags === undefined) {
		return unread(`its flags are not a list of at most ${MOST_FLAGS} words`);
	}
	return {
		lands: "parked",
		parked: {
			addresses,
			parkedAt,
			...(afterMs === undefined ? {} : { afterMs }),
			...(goesOn === true ? { goesOn } : {}),
			...(wakesAt === "" ? {} : { wakesAt }),
			...(warm === undefined ? {} : { warm }),
			...(pendingWarms === undefined ? {} : { pendingWarms }),
			flags,
		},
	};
}

function unread(why: string): ParkedSaid {
	return {
		lands: "unread",
		why: `Its done file's parked doesn't hold up: ${why}.`,
	};
}

/** A whole count that is no less than nought. */
function isCount(value: unknown): value is number {
	return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

/** A word: text of a bounded length that holds no control character. */
function isWord(value: unknown): value is string {
	return (
		typeof value === "string" &&
		value.length > 0 &&
		value.length <= MOST_WORD &&
		!holdsControl(value)
	);
}

/** Whether `text` holds a control character: one below a space, or delete. */
function holdsControl(text: string): boolean {
	for (let at = 0; at < text.length; at++) {
		const code = text.charCodeAt(at);
		if (code < 0x20 || code === 0x7f) return true;
	}
	return false;
}

/** `value` as a list of at most `most` words, or nothing. */
function wordsIn(value: unknown, most: number): string[] | undefined {
	if (!Array.isArray(value) || value.length > most) return undefined;
	return value.every(isWord) ? [...value] : undefined;
}

/** A time as RFC 3339 writes one, which a node takes for a wake's. */
const INSTANT =
	/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,9})?(Z|[+-]\d{2}:\d{2})$/;

/** `value` as an instant a clock can read, as it was written, or nothing. */
function instantIn(value: unknown): string | undefined {
	return typeof value === "string" &&
		INSTANT.test(value) &&
		!Number.isNaN(Date.parse(value))
		? value
		: undefined;
}

/** A file named beside the done file with its bytes, none said, or one unread. */
function besideIn(
	name: unknown,
	bytes: unknown,
): NamedBeside | undefined | "unread" {
	if (name === undefined) return bytes === undefined ? undefined : "unread";
	if (typeof name !== "string" || !BESIDE.test(name)) return "unread";
	if (bytes === undefined) return { file: name };
	return isCount(bytes) ? { file: name, bytes } : "unread";
}
