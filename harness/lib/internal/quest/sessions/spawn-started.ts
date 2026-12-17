/**
 * Whether the answer to a spawn says a session was started, read from
 * what the tool was asked and the details it answered with, by a
 * reader that knows nothing else of the spawn: a session that counts
 * the cells it started reads each answer as it passes.
 *
 * A spawn, which the tool now says as inoculating a session onto a
 * hypha, answers in many shapes, since a session is started by a
 * host, by another machine's node, by the desktop's launcher or in a
 * terminal, and the same action also reaches a session that already
 * runs, adopts one, opens one again on its own log, or only prints or
 * plans the command. Only the first four are starts, whichever hypha
 * the session loads. What this can't tell: a command that is no pi,
 * held on another machine, reads as a start; and one opened in a
 * terminal is known only where its first words wait under a key.
 */

import { keptAction } from "../../../core/quest/said.ts";
import { isRecord } from "../../record.ts";

/** How an answer says a session was reached where it already runs. */
export const REACHED: ReadonlySet<string> = new Set([
	"hosted",
	"running",
	"woken",
]);

/**
 * How an answer says a terminal opened nothing: the command was
 * printed for the person to run, or only planned (lib/terminal/open.ts).
 */
const UNOPENED: ReadonlySet<string> = new Set(["printed", "planned"]);

/** The keys an answer names the session it started under, first that holds. */
const NAMED_BY = ["held", "sessionId", "firstWordsKey"] as const;

/**
 * A command that opens a session again on a log it has: `--session`
 * and what it names, or pi's own flags to continue or resume one. A
 * fresh session is given its id with `--session-id`, which is none.
 */
const OPENS_AGAIN =
	/(?:^|\s)(?:--session|--continue|--resume|-c|-r)(?:=|\s|$)/u;

/** Whether `said`, what was asked or answered, opens a session again. */
function opensAgain(said: Record<string, unknown>): boolean {
	return typeof said.command === "string" && OPENS_AGAIN.test(said.command);
}

/**
 * The session the spawn `input` asked for and `details` answer
 * started, by the id the answer names it with and the machine where
 * it names one, or nothing where the call was no spawn, was a dry run
 * or a refusal, only reached, adopted or reopened a session, opened
 * no terminal, or names none.
 */
export function spawnStarted(
	input: unknown,
	details: unknown,
): { readonly id: string; readonly machine?: string } | undefined {
	if (!isRecord(input) || !isRecord(details)) return undefined;
	if (typeof input.action !== "string") return undefined;
	// Said as `inoculate` since the tool took the mycelium's words, and
	// as `spawn` or `spawn-tab` before; the answer may hold either.
	const action = keptAction(input.action);
	if (action !== "spawn" && !action.startsWith("spawn-")) return undefined;
	if (input.dryRun === true || details.ok !== true) return undefined;
	// A dry run of a held start says no way it began, and a session
	// only reached was started by nothing.
	const how = details.how;
	if (typeof how !== "string" || REACHED.has(how) || UNOPENED.has(how)) {
		return undefined;
	}
	// A host says `adopted` only of a session that had a log already,
	// whether it took it or held it before; a restart by a command of
	// the caller's own says so only in the command.
	const again =
		"adopted" in details ||
		typeof details.resumedSessionId === "string" ||
		details.fresh === false ||
		opensAgain(input) ||
		opensAgain(details);
	if (again) return undefined;
	const machine = details.machine;
	for (const key of NAMED_BY) {
		const id = details[key];
		if (typeof id === "string" && id !== "") {
			return { id, ...(typeof machine === "string" ? { machine } : {}) };
		}
	}
	return undefined;
}
