/**
 * What a follower of a session's log says of the message its model is
 * writing, for the program a history page reads
 * (scripts/pi-record.ts): the lines of type `writing`.
 *
 * While it follows, the reader lays its mark beside the log
 * (so-far.ts), which has the session write its message so far, and
 * says that message each time it changed:
 *
 *     {"type":"writing","at":MOMENT,"text":...,"thinking":...,"tool":NAME,"cut":true}
 *
 * the message so far whole each time, `thinking`, `tool` and `cut`
 * only where the session's file holds them, and `at` when the session
 * wrote it. Once it has said one, it says that the message is no
 * longer being written, once, `at` its own moment:
 *
 *     {"type":"writing","at":MOMENT,"gone":true}
 *
 * just before the entry line of a model's message that lands in the
 * log; when the session took its file away, as it does when the
 * message lands, the run is stopped or the session ends; and when no
 * session touched the file for {@link STALE_AFTER_MS}, as after a
 * crash. A file last touched before, or in the millisecond of, the
 * newest model's message said is that message's, and is never said.
 * An entry that is no model's message says no `gone`: the model
 * writes on under it.
 *
 * Nothing is said before `caught-up`, and nothing to an asker that
 * does not follow: the program looks only once nothing written is
 * unsaid. A reader that can lay no mark says none of these lines.
 */

import { isRecord } from "../record.ts";
import { layMark, liftMark, readSoFar, type SoFar } from "./so-far.ts";

/** How often a follower lays its mark again. */
export const MARK_EVERY_MS = 5_000;

/** How long after its last touch a message so far is still its session's. */
export const STALE_AFTER_MS = 30_000;

/** A line that says the message being written, or that it no longer is. */
export type WritingLine =
	| ({ readonly type: "writing" } & SoFar)
	| { readonly type: "writing"; readonly at: string; readonly gone: true };

/** What a follower says of the message being written. */
export interface SayingSoFar {
	/**
	 * `entry` is about to be said as landed: where it is a model's
	 * message and one so far was said, says that one gone first.
	 */
	landed(
		entry: Record<string, unknown>,
		say: (line: WritingLine) => void,
	): void;
	/** Lays the mark where it is due, and says what changed since the last look. */
	look(say: (line: WritingLine) => void): void;
	/** The follower leaves: its mark is taken away. */
	leave(): void;
}

/**
 * What is said of the message being written beside the log `log`
 * names, once it names one.
 */
export function sayingSoFar(
	log: () => string | undefined,
	now: () => number = Date.now,
): SayingSoFar {
	/** The line last said, where the message it says is still being written. */
	let shown: string | undefined;
	/** When the newest model's message said landed. */
	let landedAt = Number.NEGATIVE_INFINITY;
	let laid = Number.NEGATIVE_INFINITY;
	let marked: string | undefined;
	const gone = (say: (line: WritingLine) => void): void => {
		if (shown === undefined) return;
		shown = undefined;
		say({ type: "writing", at: new Date(now()).toISOString(), gone: true });
	};
	return {
		landed(entry, say) {
			if (entry.type !== "message" || !isRecord(entry.message)) return;
			if (entry.message.role !== "assistant") return;
			const at =
				typeof entry.timestamp === "string"
					? Date.parse(entry.timestamp)
					: Number.NaN;
			landedAt = Math.max(landedAt, Number.isNaN(at) ? now() : at);
			gone(say);
		},
		look(say) {
			const path = log();
			if (path === undefined) return;
			const moment = now();
			if (moment - laid >= MARK_EVERY_MS) {
				laid = moment;
				marked = layMark(path, moment) ? path : undefined;
			}
			const held = readSoFar(path);
			if (
				held === undefined ||
				moment - held.written >= STALE_AFTER_MS ||
				held.written < landedAt + 1
			) {
				gone(say);
				return;
			}
			const line = JSON.stringify({ type: "writing", ...held.soFar });
			if (line === shown) return;
			shown = line;
			say({ type: "writing", ...held.soFar });
		},
		leave() {
			if (marked !== undefined) liftMark(marked);
		},
	};
}
