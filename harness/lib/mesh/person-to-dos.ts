/**
 * The to-dos sessions have waiting on the person, as the machine's
 * node says them: `mycelium sessions -o json`, whose record of each
 * session holds its presence whole, and a presence says its session's
 * to-dos (presence-to-dos.ts). A pi window reads them there on every
 * machine, the ones with no launcher and no to-do daemon too, so a
 * to-do a session raised anywhere has a list the person can read it on
 * (the person, 24 November: "any interface i'm in should be directly
 * engagable to a meaningful level").
 *
 * Each is listed once, by its key, `<quest>:<id>`: what it is, the
 * session that says it and the machine that session runs on, and when
 * its session first raised it, which is the to-do's own time and never
 * the time of this read. It is read as the desktop's to-do daemon
 * reads it: held to its shape again, since a presence is its session's
 * own word, only of the quest its session has loaded, and only while
 * its session names it among those it still holds, where the presence
 * names those at all (`toDosHeld`).
 *
 * Nothing is kept between reads, so a to-do no session says now is
 * not listed: one settled, one whose session ended, parked with
 * another quest loaded or left the node. The to-do daemon keeps such
 * a to-do by a file of its own; this list is only what is said now.
 */

import { isRecord } from "../internal/record.ts";
import { oneLine } from "./one-line.ts";
import { type SaidToDo, toDosHeldSaid, toDosSaid } from "./presence-to-dos.ts";

/** The command line that prints every session the node knows of. */
export const TO_DOS_COMMAND = ["sessions", "-o", "json"] as const;

/** The most to-dos listed of every session's, sixteen sessions' worth. */
const MOST_TO_DOS = 256;

/** An address as a session goes by: letters and digits, twelve at most. */
const ADDRESS = /^[A-Za-z0-9]{1,12}$/;

/** One to-do a session has waiting on the person. */
export interface PersonToDo {
	/** Its quest, a colon and its own name within that quest. */
	readonly key: string;
	/** The address of the session that says it. */
	readonly saidBy: string;
	/** The machine that session runs on, where the node names one. */
	readonly saidOn?: string;
	/** When its session first raised it, where it says. */
	readonly since?: string;
	/** The to-do as its session's presence says it. */
	readonly toDo: SaidToDo;
}

/**
 * The sessions a node's answer holds: none where it printed nothing,
 * as a listing with no line holds no cell, or nothing known where what
 * it printed is no list of sessions.
 */
function sessionsOf(listing: string): readonly unknown[] | undefined {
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

/** The to-dos one session's record says now, each under its key. */
function saidBy(session: unknown): PersonToDo[] {
	if (!isRecord(session) || session.state === "ended") return [];
	const { address, machine, presence } = session;
	if (typeof address !== "string" || !ADDRESS.test(address)) return [];
	if (!isRecord(presence)) return [];
	const loaded = presence.quest;
	const held = toDosHeldSaid(presence.toDosHeld).toDosHeld;
	const on = typeof machine === "string" ? oneLine(machine) : "";
	return (toDosSaid(presence.toDos).toDos ?? []).flatMap((toDo) => {
		const key = `${toDo.quest}:${toDo.id}`;
		// A session says only its loaded quest's, and one it names as
		// held no longer is settled, whatever its list still says.
		if (toDo.quest !== loaded) return [];
		if (held !== undefined && !held.includes(key)) return [];
		return [
			{
				key,
				saidBy: address.toUpperCase(),
				...(on === "" ? {} : { saidOn: on }),
				...(toDo.raisedAt === undefined ? {} : { since: toDo.raisedAt }),
				toDo,
			},
		];
	});
}

/** When a to-do was raised, for ordering; one that doesn't say goes last. */
function raised(one: PersonToDo): number {
	const at = one.since === undefined ? Number.NaN : Date.parse(one.since);
	return Number.isNaN(at) ? Number.POSITIVE_INFINITY : at;
}

/**
 * The to-dos the node's `listing` of its sessions holds, each once,
 * those ready first and then the longest raised first; nothing where
 * the listing says something that is no list of the node's sessions. A key two sessions
 * say is the first's, as the node lists them.
 */
export function toDosListed(listing: string): PersonToDo[] | undefined {
	const sessions = sessionsOf(listing);
	if (sessions === undefined) return undefined;
	const byKey = new Map<string, PersonToDo>();
	for (const one of sessions.flatMap(saidBy)) {
		if (!byKey.has(one.key)) byKey.set(one.key, one);
	}
	return [...byKey.values()]
		.sort(
			(one, other) =>
				Number(other.toDo.ready) - Number(one.toDo.ready) ||
				raised(one) - raised(other) ||
				one.key.localeCompare(other.key),
		)
		.slice(0, MOST_TO_DOS);
}
