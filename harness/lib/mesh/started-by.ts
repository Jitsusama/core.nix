/**
 * The cell that started a session, as its node says it.
 *
 * A quest keeps who asked for it only where a person typed in the
 * session that made it or that session had a quest loaded (extensions/
 * quest-workflow/verbs/seal-asked.ts). A cell another cell started
 * with words alone makes its quest with neither, so its record names
 * nobody, and on 16 December 2026 such a cell's reading said «names no
 * asker, which is read as the person» while its node held the cell
 * that started it. The node counted the start at its own socket, so
 * its word is read here: who the start is `by`, where that is a cell.
 *
 * Only the web a session ends by reads it (own-flow.ts, remains.ts):
 * the starter is a cell on its mission to put its remains to. It is
 * never read as whose ask the work is, which stays the record's and
 * the person's to say (started-own.ts).
 */

import { isRecord } from "../internal/record.ts";
import { askStarted, type StartedAnswer } from "../internal/reload/laid.ts";
import { isAddress } from "./address.ts";

/** How long a node gets to say who started a session, before nobody is named. */
const WITHIN_MS = 3_000;

/**
 * The cell a node's answer to `StartedOwn` says the start is by, or
 * nobody: for a start by the person, by one it can't name, and for an
 * answer that says none.
 */
export function starterIn(answer: unknown): string | undefined {
	if (!isRecord(answer) || !isRecord(answer.Ok)) return undefined;
	const started = answer.Ok.StartedOwn;
	if (!isRecord(started) || !isRecord(started.by)) return undefined;
	const { cell } = started.by;
	return typeof cell === "string" && isAddress(cell) ? cell : undefined;
}

/**
 * The cell the node at `socket` says started the hold this process
 * runs in, or nobody where the machine names no node, the node gives
 * no answer in time, or the start was not a cell's.
 */
export async function starterOf(
	socket: string | undefined,
	ask: (
		socket: string,
		withinMs: number,
	) => Promise<StartedAnswer> = askStarted,
): Promise<string | undefined> {
	if (socket === undefined) return undefined;
	try {
		const answer = await ask(socket, WITHIN_MS);
		return answer.ok ? starterIn(answer.said) : undefined;
	} catch {
		// A node that can't be asked names nobody: the web is then read
		// from the quests alone, as it is on a machine with no node.
		return undefined;
	}
}
