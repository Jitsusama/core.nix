/**
 * What a wait for word (mesh_sense) had read, as its session keeps it,
 * as a move writes it down and as it is read back: none of what is
 * read back is trusted, since another version or a spoiled file may
 * have written it.
 *
 * A cell keeps two things of each want it has read. Its mark of the
 * node's record (`Seen`) is the node's own: a count and a time, which
 * say nothing once the node takes the want anew, as it does when the
 * session's pi begins again, its presence gone with the quit, or when
 * the node lost what it held. What each unit held (`Stood`) is the
 * node's to say and no node's own, so it outlasts both, and a first
 * reading of a want taken anew is word only where a unit holds
 * something else. Until 17 December 2026 only the marks were kept,
 * and a read that found no record yet dropped them: each start of a
 * seat on a harness newly laid ended its wait on the first reading of
 * each sense, a turn apiece as they came seconds apart, each naming
 * nothing as changed, as a cell holding two senses said of three
 * starts that morning.
 */

import { isSenseId, unitRefusal } from "../../../lib/mesh/sense.ts";
import {
	type Held,
	heldOf,
	markOf,
	news,
	type Sensed,
	saysSomething,
	type Tray,
} from "../../../lib/mesh/sensed.ts";
import { letPass } from "./sense-judged.ts";

/** How each record the cell has read stood then, by its want's id. */
export type Seen = Record<string, string>;

/** What each unit of each want held as the cell last read it, by the want's id. */
export type Stood = Record<string, Held>;

/** What a session keeps of the records it has read. */
export interface Reading {
	/** The records read so far, so a wait says only what is new. */
	seen?: Seen;
	/** What each want's units held then, so one taken anew says only what moved. */
	stood?: Stood;
	/** The ids of the senses the conversation said itself, where known. */
	own?: ReadonlySet<string>;
	/** Keeps what each want's units held where it outlasts the process (sense-stood-kept.ts). */
	keep?: (stood: Stood) => void;
}

/** The most wants a carried wait's record of what was read may name. */
const SEEN_MOST = 64;

/** The most units one want of a carried wait is read back as holding. */
const UNITS_MOST = 50;

/** What a digest of what a unit holds looks like. */
const DIGEST = /^[0-9a-f]{1,64}$/u;

/**
 * The records among `records` that are word to the cell keeping
 * `reading`, which then keeps them as read; `whole` when they are
 * every record standing. What a want's units held is kept until its
 * record says something again, however the node's records come and
 * go, and let go only with a want the conversation no longer holds.
 */
export function readNow(
	reading: Reading,
	records: readonly Sensed[],
	whole: boolean,
): Sensed[] {
	const word = news(reading.seen, records, reading.stood);
	const seen: Seen = whole ? {} : { ...reading.seen };
	const stood: Stood = { ...reading.stood };
	for (const one of records) {
		seen[one.want] = markOf(one);
		if (saysSomething(one)) stood[one.want] = heldOf(one);
	}
	const { own } = reading;
	reading.seen = seen;
	reading.stood =
		whole && own !== undefined
			? Object.fromEntries(Object.entries(stood).filter(([id]) => own.has(id)))
			: stood;
	reading.keep?.(reading.stood);
	return word;
}

/** Keep nothing more of the want `id`, which its cell lowered. */
export function forget(reading: Reading, id: string): void {
	if (reading.seen) Reflect.deleteProperty(reading.seen, id);
	if (reading.stood) Reflect.deleteProperty(reading.stood, id);
	reading.keep?.(reading.stood ?? {});
}

/** What `reading` holds of what each want's units held, as a wait is written down. */
export function stoodOf(reading: Reading): { readonly stood?: Stood } {
	const { stood } = reading;
	return stood !== undefined && Object.keys(stood).length > 0
		? { stood: { ...stood } }
		: {};
}

/**
 * What a carried wait says each want's units held, or nothing where
 * it says none: a wait written by a version from before it was kept
 * is told each record as it stands.
 */
export function stoodIn(value: unknown): Stood | undefined {
	if (typeof value !== "object" || value === null) return undefined;
	const stood: Stood = {};
	for (const [id, units] of Object.entries(value).slice(0, SEEN_MOST)) {
		if (!isSenseId(id) || typeof units !== "object" || units === null) continue;
		const held: Record<string, string> = {};
		for (const [unit, digest] of Object.entries(units).slice(0, UNITS_MOST)) {
			const reads =
				unitRefusal(unit) === undefined &&
				typeof digest === "string" &&
				DIGEST.test(digest);
			if (reads) held[unit] = digest;
		}
		stood[id] = held;
	}
	return stood;
}

/** The senses a carried wait says were its conversation's own, if it says. */
export function ownIn(value: unknown): ReadonlySet<string> | undefined {
	if (!Array.isArray(value)) return undefined;
	const own = value
		.slice(0, SEEN_MOST)
		.filter((id): id is string => typeof id === "string" && isSenseId(id));
	// A wait is begun only on a sense of its conversation's, so a list
	// naming none readable is a spoiled one: every record is told, rather
	// than a wait that could tell of nothing.
	return own.length > 0 ? new Set(own) : undefined;
}

/** What a carried wait says was read, each entry a want's id and a mark. */
export function seenIn(value: unknown): Seen {
	if (typeof value !== "object" || value === null) return {};
	const seen: Seen = {};
	for (const [id, mark] of Object.entries(value).slice(0, SEEN_MOST)) {
		if (isSenseId(id) && typeof mark === "string") seen[id] = mark;
	}
	return seen;
}

/** How long a wait taken up leaves a first read that answered nothing. */
const FIRST_AGAIN_MS = 60_000;

/** The most times a wait taken up reads again before its first answer. */
const FIRST_MOST = 5;

/**
 * The tray of `waiting` with its first read tried again where it
 * answers nothing, as a wait under way asks again of a node away: a
 * wait taken up reads as its pi starts, when the mesh may not have
 * made its presence and its node may be laid again. Known wrong: one
 * that named its time may so say it went unread minutes past it.
 */
export function patientAtFirst(waiting: {
	readonly tray: Tray;
	readonly pause?: (ms: number, signal: AbortSignal) => Promise<void>;
}): Tray {
	const { tray, pause = letPass } = waiting;
	let first = true;
	return {
		wait: (seconds, after, signal) => tray.wait(seconds, after, signal),
		read: async (after, signal) => {
			let read = await tray.read(after, signal);
			if (!first) return read;
			first = false;
			const stop = signal ?? new AbortController().signal;
			for (let tries = 0; tries < FIRST_MOST; tries++) {
				if (stop.aborted || !("unanswered" in read)) break;
				await pause(FIRST_AGAIN_MS, stop);
				if (stop.aborted) break;
				read = await tray.read(after, signal);
			}
			return read;
		},
	};
}
