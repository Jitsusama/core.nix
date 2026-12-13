/**
 * What a wait for word (mesh_sense) had read, as a move writes it down
 * and as it is read back: none of it is trusted, since another version
 * or a spoiled file may have written it.
 */

import { isSenseId } from "../../../lib/mesh/sense.ts";
import type { Tray } from "../../../lib/mesh/sensed.ts";
import { letPass } from "./sense-judged.ts";

/** How each record the cell has read stood then, by its want's id. */
export type Seen = Record<string, string>;

/** The most wants a carried wait's record of what was read may name. */
const SEEN_MOST = 64;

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
