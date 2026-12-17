/**
 * Who a node holds and how each stands, read from its list of sessions
 * asked for two fields of each.
 *
 * A session's look asks this every minute and keeps only each one's id
 * and state. The node's sessions whole were 1,514,243 bytes for 206 of
 * them on the desktop, each with its title, plan and trees; its list of
 * those two fields was 27,051 bytes for the same 206, gathered in
 * 3.6 ms (K205V7, 16 December 2026).
 */

import { isRecord } from "../internal/record.ts";
import type { Held, NodeSessions } from "./node.ts";

/** The kind of record a node keeps for a session. */
export const SESSION_KIND = "session";

/** The fields of a session a look needs: who it is and how it stands. */
export const STATE_FIELDS: readonly string[] = ["id", "state"];

const HELD: readonly Held[] = ["busy", "idle", "ended", "unreachable"];

/**
 * The sessions a node's list names, by id, as it judges each, or
 * nothing when the line is no list: a refusal, or an answer in another
 * form. A record with no id, or in a state unknown here, is passed
 * over, so a node older than the fields, which says each record whole,
 * reads the same.
 */
export function statesFrom(line: string): NodeSessions | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(line);
	} catch {
		// Not an answer this reader knows, so the node is taken as not
		// answering rather than as holding nobody.
		return undefined;
	}
	if (!isRecord(answer) || !Array.isArray(answer.records)) return undefined;
	return heldAmong(answer.records);
}

/** Each of `said` that names a session and a state known here, by id. */
export function heldAmong(said: readonly unknown[]): NodeSessions {
	const held = new Map<string, Held>();
	for (const one of said) {
		if (!isRecord(one) || typeof one.id !== "string") continue;
		const state = HELD.find((each) => each === one.state);
		if (state) held.set(one.id, state);
	}
	return held;
}
