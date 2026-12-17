/**
 * What the switches here are read by: a switch's file and its text,
 * and the ids a session has been known by, which a line naming one
 * of them still finds after the session's log rolls over.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../lib/internal/paths.ts";
import { isRecord } from "../../lib/internal/record.ts";
import {
	carriedBy,
	ROLLOVER_CARRY,
} from "../../lib/internal/session/rollover.ts";

/**
 * What a roll's record keeps the session's earlier ids under: the
 * first switch's name, which logs already rolled hold them by.
 */
const CARRY_NAME = "reply-note";

/** Most earlier ids kept, which is more rolls than a switch outlives. */
const IDS_KEPT = 8;

/** Modes whose session a person can read: a terminal, and a hosted conversation. */
export const READ_MODES: ReadonlySet<string> = new Set(["tui", "rpc"]);

/** The ids a session is known by: its own, then those it had before. */
export type SessionIds = (ctx: ExtensionContext) => readonly string[];

/** The file of the switch called `name`. */
export function switchFile(name: string): string {
	return join(stateDir("convention-context"), name);
}

/** What the switch called `name` says, or nothing where there is none. */
export function switchText(name: string): string {
	try {
		return readFileSync(switchFile(name), "utf8");
	} catch {
		// No switch, or one that won't read: it names no session.
		return "";
	}
}

/**
 * Keep the ids this session has had, through each rollover of its
 * log, whose fresh log has another id: the ids are carried in the
 * roll's record and read back once for each log.
 */
export function trackSessionIds(pi: ExtensionAPI): SessionIds {
	let known: readonly string[] = [];

	// A log about to roll over names the ids this session has had, so
	// a line that names one still finds the session on its fresh log.
	pi.events?.on(ROLLOVER_CARRY, (data: unknown) => {
		if (known.length === 0) return;
		if (!isRecord(data) || !isRecord(data.carried)) return;
		data.carried[CARRY_NAME] = known;
	});

	return (ctx) => {
		// The roll's record is read once for each log, not at every run.
		if (known[0] !== ctx.sessionManager.getSessionId()) known = idsOf(ctx);
		return known;
	};
}

/** The session's id, then the ids it had before its log rolled over. */
function idsOf(ctx: ExtensionContext): string[] {
	const sessions = ctx.sessionManager;
	const carried = carriedBy(sessions.getBranch(), CARRY_NAME);
	const earlier = Array.isArray(carried)
		? carried.filter((id): id is string => typeof id === "string")
		: [];
	return [...new Set([sessions.getSessionId(), ...earlier])].slice(0, IDS_KEPT);
}
