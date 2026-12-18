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
 * machine's own and is never read here. Its `addresses` are read to
 * tell a park that holds up and written nowhere: the landing marks
 * the session with those its node took with its presence.
 *
 * Where it is to wake at a time, `wakesAt`, its will says who signs
 * it and when it last heard (`willCell`, `willSince`), the two said
 * together and never without the time: a pack from before them says
 * the time alone. The landing keeps the will only where its signer is
 * an address the session's own presence names (parked-lands.ts).
 *
 * Its `flags` reach a pi started outside any fence, by its node at a
 * wake or by the landing itself where it doesn't park. So only the
 * flags that choose a model are kept, each with a word a node would
 * take as a model's or a provider's name ({@link isName}): its node
 * judges a wake's command so, and a word it would refuse must not
 * reach the pi a refused landing starts.
 */

import { isRecord } from "../record.ts";
import { againCommand } from "../reload/laid.ts";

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
	/**
	 * The will that wake was kept with, where it travelled: the address
	 * it signs with, and when what last flowed to it was written, in
	 * milliseconds (lib/mesh/own-wake.ts's `Will`).
	 */
	readonly will?: { readonly cell: string; readonly since: number };
	/** Its cache carry, exactly as it lay where it left. */
	readonly warm?: NamedBeside;
	/** The warms sent while it was parked, a line each. */
	readonly pendingWarms?: NamedBeside;
	/**
	 * The flags its next start is given again: of those it was started
	 * with, each that chooses its model, then its word.
	 */
	readonly flags: readonly string[];
}

/** The flag whose word lists models, by name or by pattern. */
const LISTS_MODELS = "--models";

/** What a model's or a provider's name is written in, and a pattern's star. */
const NAME = /^[A-Za-z0-9_:][A-Za-z0-9._\-/:]*$/;
const PATTERN = /^[A-Za-z0-9_:*][A-Za-z0-9._\-/:*]*$/;

/**
 * Whether `word` names what `flag` chooses, as a node takes one in
 * the command of a wake (mycelium's `reopens_a_session`): a name of
 * letters, digits and `._-/:` that opens with none of `-`, `/` and `.`
 * and holds neither `..` nor `//`, so never a flag or a path;
 * for the flag that lists models, such names parted by `,`, each of
 * which may hold `*`.
 */
function isName(flag: string, word: string): boolean {
	const names = flag === LISTS_MODELS ? word.split(",") : [word];
	const shape = flag === LISTS_MODELS ? PATTERN : NAME;
	return names.every(
		(name) => shape.test(name) && !name.includes("..") && !name.includes("//"),
	);
}

/**
 * Of `flags`, each that chooses a model and its word, as two words
 * (laid.ts's `againCommand`); nothing where a word is no name.
 */
function modelFlags(flags: readonly string[]): string[] | undefined {
	const kept = againCommand("", flags).slice(3);
	for (let at = 0; at < kept.length; at += 2) {
		if (!isName(kept[at] ?? "", kept[at + 1] ?? "")) return undefined;
	}
	return kept;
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
	const addresses = addressesIn(said.addresses);
	if (addresses === undefined) {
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
	const will = willIn(said.willCell, said.willSince, wakesAt !== "");
	if (will === "unread") {
		return unread(
			"its will says no address that signs it with a time it last heard at, or says them of no wakesAt",
		);
	}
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
	const words = said.flags === undefined ? [] : wordsIn(said.flags, MOST_FLAGS);
	if (words === undefined) {
		return unread(`its flags are not a list of at most ${MOST_FLAGS} words`);
	}
	const flags = modelFlags(words);
	if (flags === undefined) {
		return unread(
			"its flags choose a model by a word that is no model's or provider's name",
		);
	}
	return {
		lands: "parked",
		parked: {
			addresses,
			parkedAt,
			...(afterMs === undefined ? {} : { afterMs }),
			...(goesOn === true ? { goesOn } : {}),
			...(wakesAt === "" ? {} : { wakesAt }),
			...(will === undefined ? {} : { will }),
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

/**
 * `value` as the addresses a session answers to, one to
 * {@link MOST_ADDRESSES} words, or nothing.
 */
export function addressesIn(value: unknown): string[] | undefined {
	const words = wordsIn(value, MOST_ADDRESSES);
	return words === undefined || words.length === 0 ? undefined : words;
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

/**
 * The will a timed wake travelled with: its signer and when it last
 * heard, none where neither is said, or one unread where one is said
 * without the other or either of no time it wakes at (`timed`).
 */
function willIn(
	cell: unknown,
	since: unknown,
	timed: boolean,
): ParkedCame["will"] | "unread" {
	if (cell === undefined && since === undefined) return undefined;
	const heard = typeof since === "number" && Number.isFinite(since);
	return timed && isWord(cell) && heard && since >= 0
		? { cell, since }
		: "unread";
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
