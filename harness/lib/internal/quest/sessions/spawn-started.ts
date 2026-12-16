/**
 * Whether the answer to a spawn says a session was started, read from
 * what the tool was asked and the details it answered with, by a
 * reader that knows nothing else of the spawn: a session that counts
 * the cells it started reads each answer as it passes.
 *
 * A spawn answers in many shapes, since a session is started by a
 * host, by another machine's node, by the desktop's launcher or in a
 * terminal, and the same action also reaches a session that already
 * runs, adopts one or opens one again on its own log. Only the first
 * four are starts. What this can't tell: a command that is no pi,
 * held on another machine, reads as a start; and one opened in a
 * terminal is known only where its first words wait under a key.
 */

import { isRecord } from "../../record.ts";

/** How an answer says a session was reached where it already runs. */
export const REACHED: ReadonlySet<string> = new Set([
	"hosted",
	"running",
	"woken",
]);

/** The keys an answer names the session it started under, first that holds. */
const NAMED_BY = ["held", "sessionId", "firstWordsKey"] as const;

/**
 * The session the spawn `input` asked for and `details` answer
 * started, by the id the answer names it with, or nothing where the
 * call was no spawn, was a dry run or a refusal, only reached,
 * adopted or reopened a session, or names none.
 */
export function spawnStarted(
	input: unknown,
	details: unknown,
): { readonly id: string } | undefined {
	if (!isRecord(input) || !isRecord(details)) return undefined;
	const action = input.action;
	if (typeof action !== "string") return undefined;
	if (action !== "spawn" && !action.startsWith("spawn-")) return undefined;
	if (input.dryRun === true || details.ok !== true) return undefined;
	// A dry run of a held start says no way it began, and a session
	// only reached was started by nothing.
	if (typeof details.how !== "string" || REACHED.has(details.how)) {
		return undefined;
	}
	// A host says `adopted` only of a session that had a log already,
	// whether it took it or held it before.
	const again =
		"adopted" in details ||
		typeof details.resumedSessionId === "string" ||
		details.fresh === false;
	if (again) return undefined;
	for (const key of NAMED_BY) {
		const id = details[key];
		if (typeof id === "string" && id !== "") return { id };
	}
	return undefined;
}
