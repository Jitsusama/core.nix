/**
 * `pi-carry begins`, answered for a room's launcher without the
 * program behind pi-carry.
 *
 * A launcher asks `pi-carry begins --session ID` before every start
 * of a session by its id, the wake of a parked session among them, and
 * pi doesn't start until it answers. For nearly every such start the
 * answer is nothing, since the session was never carried; through the
 * program it still cost that program's whole load, 0.53 to 0.69 s on
 * a room of 48 cores at a load of 59, a fifth of a wake (18 December
 * 2026). So pi-carry's first file asks here before it loads the
 * program, and this file loads only the reading itself (begins.ts),
 * where pi keeps a session's record and the two exit codes:
 * tests/package/shipping/begins-loads-little.test.ts names each file.
 *
 * Only the launcher's own ask is answered here, word for word. Any
 * other, a call for help or one asked wrongly among them, is left to
 * the program, which says how to ask in the one place that knows
 * every flag (asked-to-read.ts).
 */

import { sessionsDir } from "../paths.ts";
import { beginsOf } from "./begins.ts";
import { NO_BEGINNING } from "./help.ts";

/** A session's id as a done file's name may hold it. */
export const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** Where an answer goes and how it ends, which a test names. */
export type BeginsAnswers = {
	/** pi's sessions folder. */
	readonly sessions: string;
	/** Writes `text` where a launcher reads the answer. */
	readonly say: (text: string) => void;
	/** Ends the process with `code`. */
	readonly ends: (code: number) => never;
};

/** This process's own answering: its stdout and its exit. */
function asThisProcess(): BeginsAnswers {
	return {
		sessions: sessionsDir(),
		say: (text) => {
			process.stdout.write(text);
		},
		ends: (code) => process.exit(code),
	};
}

/**
 * Answers where a start made again begins `session`, and ends. It
 * prints the folder alone on a line, or nothing where a plain start
 * reads what there is (exit 0 each), or a line of why where no start
 * is led to the session (exit {@link NO_BEGINNING}).
 */
export function beginsAnswered(
	session: string,
	at: BeginsAnswers = asThisProcess(),
): never {
	const begins = beginsOf(at.sessions, session);
	if (begins === undefined) return at.ends(0);
	if ("why" in begins) {
		const why = `No start made again is led to ${session}: ${begins.why}.`;
		at.say(`${JSON.stringify({ kind: "failed", why })}\n`);
		return at.ends(NO_BEGINNING);
	}
	at.say(`${begins.folder}\n`);
	return at.ends(0);
}

/**
 * Answers a `begins` asked as a launcher asks it, `--session ID` and
 * nothing more being the `words` after the form, and ends
 * ({@link beginsAnswered}). It returns, having said nothing, for any
 * other words, which the program reads.
 */
export function beginsAskedAlone(
	words: readonly string[],
	at?: BeginsAnswers,
): void {
	const [flag, session] = words;
	if (words.length !== 2 || flag !== "--session") return;
	if (session === undefined || !SESSION_ID.test(session)) return;
	beginsAnswered(session, at);
}
