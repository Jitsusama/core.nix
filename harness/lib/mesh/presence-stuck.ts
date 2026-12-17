/**
 * A session's own stuck word in its presence: why it can't go on by
 * itself, since when, that the word is its own, and on what.
 *
 * A node says of a session what that session can't know of itself:
 * that its process went, that its carry failed. What a session does
 * know, nobody read: a run that ended on a failed call, calls refused
 * in a row, a question nobody answered. So it says the one word here,
 * in the shape a node's record says its own, field for field: `why`
 * a word of a closed set, `since` in whole milliseconds since the
 * epoch, `by` whose word it is, and `of` one line of what it is stuck
 * on, left out where there is no more to say than the word.
 *
 * The key is absent while the session is not stuck, and never said of
 * a pause: a session paused stands as its person left it. A node keeps
 * and weighs every presence that moves, so the word is written when
 * its why, its since or its line changes and at no other time.
 *
 * A presence is read by every peer and is whatever its session's
 * machine wrote, so the word is held to its shape as it is said and
 * again as it is read; `of` may be a command as typed or an error's
 * message, so it is said with its credentials out of sight.
 */

import { isRecord } from "../internal/record.ts";
import { scrubSecrets } from "../internal/secrets/secrets.ts";
import { cutWhole, oneLine } from "./one-line.ts";

/** Why a session says it is stuck: the closed set, in the order ties go by. */
export const STUCK_WHYS = [
	"turn-failed",
	"calls-refused",
	"call-held",
	"peer-silent",
	"job-late",
	"step-silent",
] as const;

/** One of the words a session says it is stuck for. */
export type StuckWhy = (typeof STUCK_WHYS)[number];

/** The most characters `of` holds, as a node's own word holds. */
export const STUCK_OF_MOST = 120;

/** What `cutWhole` ends a cut line with, counted within the most. */
const CUT_MARK = "...";

/** The latest instant a date holds, in milliseconds since the epoch. */
const LAST_INSTANT = 8.64e15;

/** That a session is stuck, as its own presence says it. */
export interface Stuck {
	readonly why: StuckWhy;
	/** Since when, in whole milliseconds since the epoch. */
	readonly since: number;
	/** Whose word it is: in a presence, only ever its session's. */
	readonly by: "session";
	/** What it is stuck on, in one line; missing where the word says all. */
	readonly of?: string;
}

/** What a presence says of its session being stuck. */
export interface SaysStuck {
	/**
	 * That its session can't go on by itself, by its own word
	 * (presence-stuck.ts). Missing while it is not stuck, while it is
	 * paused, once it parked or ended, and from a peer whose harness
	 * doesn't say.
	 */
	readonly stuck?: Stuck;
}

/** Whether `value` is a word a session says it is stuck for. */
function isWhy(value: unknown): value is StuckWhy {
	return (STUCK_WHYS as readonly unknown[]).includes(value);
}

/** The first line of `value` that says anything, cut to the most. */
function lineOf(value: unknown, hide: boolean): string {
	if (typeof value !== "string") return "";
	const first = value.split("\n").find((line) => oneLine(line) !== "") ?? "";
	const line = oneLine(hide ? scrubSecrets(first).text : first);
	return [...line].length > STUCK_OF_MOST
		? cutWhole(line, STUCK_OF_MOST - CUT_MARK.length)
		: line;
}

/** `value` held to the word's shape, its line's credentials hidden or not. */
function held(value: unknown, hide: boolean): Stuck | undefined {
	if (!isRecord(value) || !isWhy(value.why)) return undefined;
	const since =
		typeof value.since === "number" ? Math.floor(value.since) : Number.NaN;
	if (!(since >= 0 && since <= LAST_INSTANT)) return undefined;
	const of = lineOf(value.of, hide);
	return { why: value.why, since, by: "session", ...(of ? { of } : {}) };
}

/**
 * The word a session says for `value`, or nothing where it is none:
 * always its own, whatever `by` it was handed.
 */
export function stuckToSay(value: unknown): Stuck | undefined {
	return held(value, true);
}

/**
 * The word a presence read from disk says, held to its shape; nothing
 * for one said as any other's word than its session's.
 */
export function stuckSaid(value: unknown): SaysStuck {
	const stuck =
		isRecord(value) && value.by === "session" ? held(value, false) : undefined;
	return stuck ? { stuck } : {};
}

/** The word a session's peer holds between the times it is told one. */
export interface StuckHeld {
	/**
	 * Take `word` as what the session says now, or that it is not
	 * stuck where it is none. True only where why, since or the line
	 * moved, so its caller writes nothing for a word that stands.
	 */
	told(word: unknown): boolean;
	/** What its presence says: nothing while `quiet`, as in a pause. */
	said(quiet: boolean): SaysStuck;
}

/** A peer's hold on its session's stuck word, saying none to begin. */
export function stuckHeld(): StuckHeld {
	let stuck: Stuck | undefined;
	return {
		told(word) {
			const next = stuckToSay(word);
			if (
				next?.why === stuck?.why &&
				next?.since === stuck?.since &&
				next?.of === stuck?.of
			) {
				return false;
			}
			stuck = next;
			return true;
		},
		said: (quiet) => (stuck && !quiet ? { stuck } : {}),
	};
}
