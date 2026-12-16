/**
 * A mechanism gone silent: its condition held, again and again, and it
 * never fired. Said once, by one session, until it fires again.
 *
 * Zero is the alarm. A mechanism that fires some of the time shows in
 * its counts; one that fires none of the time is the fault nothing else
 * shows, so that alone is raised. {@link SILENT_AFTER} holdings in
 * {@link SILENCE_WINDOW_MS} with no firing among them make a silence:
 * one holding can go unanswered for a reason that is no fault (a warm
 * held back for a call, an event loop that stalled), and three is soon
 * reached on a machine whose mechanism is off.
 *
 * Every session on the machine counts into one file, so every session
 * would find the same silence. The one that makes the mechanism's mark,
 * a file made only where none is there, is the one told to raise it; a
 * firing takes the mark away, so the next silence is raised afresh. A
 * session that could tell nobody gives the mark back
 * ({@link silenceUntold}), so the next to find the silence raises it.
 * The mark does not age: a silence somebody was told of is not said
 * again, however long it lasts.
 */

import { access, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { type Held, heldSince, keepHeld } from "./kept.ts";

/** How many holdings with no firing make a silence. */
export const SILENT_AFTER = 3;

/** How far back a silence is looked for. */
export const SILENCE_WINDOW_MS = 24 * 60 * 60_000;

/** A mechanism's silence, as whoever raises it is told. */
export interface Silence {
	readonly mechanism: string;
	/** How many times its condition held in the window, none firing. */
	readonly held: number;
	/** When the first of those held, as an ISO time. */
	readonly since: string;
	/** What the mechanism last said of itself, where it said anything. */
	readonly why?: string;
}

/** The file in `folder` that says `mechanism`'s silence has been raised. */
export function silentMark(folder: string, mechanism: string): string {
	return join(folder, `${mechanism}.silent`);
}

/**
 * `mechanism`'s silence among `rows` at `now`, or nothing where it
 * fired in the window or held too seldom to say.
 */
export function silenceOf(
	rows: readonly Held[],
	mechanism: string,
	now: number,
): Silence | undefined {
	const since = now - SILENCE_WINDOW_MS;
	const held = rows.filter(
		(row) => row.mechanism === mechanism && Date.parse(row.at) >= since,
	);
	const first = held[0];
	if (first === undefined || held.length < SILENT_AFTER) return undefined;
	if (held.some((row) => row.fired > 0)) return undefined;
	const why = held.reduce<string | undefined>(
		(latest, row) => row.why ?? latest,
		undefined,
	);
	return {
		mechanism,
		held: held.length,
		since: first.at,
		...(why !== undefined && { why }),
	};
}

/**
 * Give back `mechanism`'s mark in `folder`: the session that made it
 * could tell nobody, so the silence is still to be raised. Never
 * throws.
 */
export async function silenceUntold(
	folder: string,
	mechanism: string,
): Promise<void> {
	await rm(silentMark(folder, mechanism), { force: true }).catch(
		() => undefined,
	);
}

/**
 * Keep `row` in `folder`, and answer its mechanism's silence where
 * this holding is the one that should raise it: the mechanism has not
 * fired in the window before `row`, and no session has raised that
 * yet. A row that fired ends a silence raised before it. Never throws,
 * and answers nothing where the row could not be kept.
 */
export async function countHeld(
	folder: string,
	row: Held,
): Promise<Silence | undefined> {
	try {
		if (!(await keepHeld(folder, row))) return undefined;
		const mark = silentMark(folder, row.mechanism);
		if (row.fired > 0) {
			await rm(mark, { force: true });
			return undefined;
		}
		// Raised already: nothing is read to find it again.
		if (
			await access(mark).then(
				() => true,
				() => false,
			)
		) {
			return undefined;
		}
		const now = Date.parse(row.at);
		const rows = await heldSince(folder, now - SILENCE_WINDOW_MS);
		const silence = silenceOf(rows, row.mechanism, now);
		if (silence === undefined) return undefined;
		// Made only where none is there, so one session of many raises it.
		await writeFile(mark, `${row.at}\n`, { flag: "wx", mode: 0o600 });
		return silence;
	} catch {
		// The mark is there, so the silence has been raised, or the folder
		// stopped taking writes: either way there is nothing to raise.
		return undefined;
	}
}
