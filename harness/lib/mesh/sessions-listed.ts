/**
 * The sessions a machine's node knows of, as it prints them:
 * `mycelium sessions -o json`, one answer whose record of each session
 * holds its presence whole. What a pi window lists of every session,
 * on any machine, is read from it: the to-dos sessions have waiting on
 * the person (person-to-dos.ts), and which sessions the node holds
 * only a relayed record of (relayed-sessions.ts).
 */

import { isRecord } from "../internal/record.ts";

/** The command line that prints every session the node knows of. */
export const SESSIONS_COMMAND = ["sessions", "-o", "json"] as const;

/**
 * The sessions a node's answer holds: none where it printed nothing,
 * as a listing with no line holds no cell, or nothing known where what
 * it printed is no list of sessions.
 */
export function sessionsOf(listing: string): readonly unknown[] | undefined {
	if (listing.trim() === "") return [];
	let answer: unknown;
	try {
		answer = JSON.parse(listing);
	} catch {
		// What is no JSON is no answer this reads, which its caller says.
		return undefined;
	}
	const ok = isRecord(answer) ? answer.Ok : undefined;
	const sessions = isRecord(ok) ? ok.Sessions : undefined;
	return Array.isArray(sessions) ? sessions : undefined;
}
