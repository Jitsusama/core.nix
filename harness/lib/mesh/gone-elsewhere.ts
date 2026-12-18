/**
 * Sessions that lived on a linked machine and have gone, as this
 * machine's node keeps them. When one ends, or its machine stops telling
 * of it, the node removes its stub presence and keeps its last body for
 * seven days in its claims folder, a file a linked machine:
 * `<machine>.gone`, one JSON object keyed by session id, each
 * `{"at": <ms>, "presence": <body>}` (KP0L6A, 3 December, mycelium
 * a9df31cd, to be pinned in its PROTOCOL.md). A session let go is laid
 * at the file's end in place, beginning a line of its own, so a write
 * cut short leaves a torn tail until that machine next lets a session
 * go; such a file still says each session whole before its tear.
 *
 * No ended presence is left in the mesh, so a reply to such a session
 * would be written where nothing reads it while its sender took it as
 * sent. Read only for an address no presence holds, so the files' size
 * is paid only then.
 *
 * A session being carried to another machine is let go the same way:
 * the machine it leaves stops telling of it minutes before the one it
 * lands on tells of it. Its last presence says that its work was being
 * carried and where to (presence-carry.ts), so that is read here too,
 * and a sender is told of a carry rather than of an end.
 *
 * That last presence says more of what became of the session, and a
 * sender refused for it is told that too ({@link LastSaid}): the end
 * the session said of itself, the mark the node laid as its machine's
 * link dropped, which says nothing of whether it still runs, and who
 * started it.
 */

import { readdirSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, join } from "node:path";
import { sessionRealm } from "../internal/machine/realm.ts";
import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import { carrySaid } from "./presence-carry.ts";

/** The ending a gone session's file names, after its linked machine. */
const GONE = ".gone";

/** What a gone session's last presence said of it, as the node kept it. */
export interface LastSaid {
	/** The session's id, as the node keys it. */
	readonly session: string;
	/** Every address that presence listed. */
	readonly addresses: readonly string[];
	/** When the session said it ended, as an ISO string; none where it said no end. */
	readonly ended?: string;
	/**
	 * Since when the node had marked its machine out of reach as it let
	 * the session go, in ms since the epoch: the link dropped with no
	 * end said.
	 */
	readonly unreachableSince?: number;
	/** The address of the cell the node says started it. */
	readonly startedBy?: string;
}

/** A session on another machine the node was told has gone. */
export interface GoneElsewhere {
	/** The machine it lived on, as its presence last named it. */
	readonly machine: string;
	/** When the node was told, in ms since the epoch. */
	readonly at: number;
	/**
	 * The carry its last presence said its work was in: the machine it
	 * was going to, as that presence named it, and since when, as an ISO
	 * string. None where it said no carry, or one only waited on or
	 * refused, which never left.
	 */
	readonly carrying?: { readonly to: string; readonly since: string };
	/** What its last presence said of it, where it was asked for ({@link goneAsLastSaid}). */
	readonly last?: LastSaid;
}

/**
 * The variable a machine whose node runs as an account of its own names
 * that node's claims folder in, its realm already applied: a room's node
 * keeps its state under its own home, which the worker's lanes can't
 * read, so they would find no session gone (KP0L6A, 3 December).
 */
export const CLAIMS_VARIABLE = "MYCELIUM_CLAIMS";

/**
 * The node's claims folder for the session's realm: the one the machine
 * names in {@link CLAIMS_VARIABLE} where it is an absolute path, and
 * otherwise the machine's own realm keeps its state in `mycelium`, and
 * another in `mycelium/<name>`, as core starts each realm's node.
 */
export function nodeClaims(env: NodeJS.ProcessEnv = process.env): string {
	const named = env[CLAIMS_VARIABLE];
	if (named && isAbsolute(named)) return named;
	const state = env.XDG_STATE_HOME || join(homedir(), ".local", "state");
	const realm = sessionRealm(env);
	return join(
		state,
		"mycelium",
		...(realm.kind === "other" ? [realm.name] : []),
		"claims",
	);
}

/**
 * The latest gone session in `claims` that went by `address`, or none:
 * none when no node keeps a folder there, or no file names it.
 */
export function goneElsewhere(
	address: string,
	claims: string,
): GoneElsewhere | undefined {
	const latest = latestGone(address, claims);
	if (latest === undefined) return undefined;
	const { machine, at, carrying } = latest;
	return { machine, at, ...(carrying ? { carrying } : {}) };
}

/**
 * The latest gone session in `claims` that went by `address`, as
 * {@link goneElsewhere} says it, with what its last presence said.
 */
export function goneAsLastSaid(
	address: string,
	claims: string,
): GoneElsewhere | undefined {
	const latest = latestGone(address, claims);
	if (latest === undefined) return undefined;
	const { machine, at, carrying, last } = latest;
	return { machine, at, ...(carrying ? { carrying } : {}), last };
}

/** The latest session the files of `claims` hold that went by `address`. */
function latestGone(address: string, claims: string): GoneSession | undefined {
	let names: string[];
	try {
		names = readdirSync(claims);
	} catch {
		// No node runs here, so none was told of a session elsewhere.
		return undefined;
	}
	let latest: GoneSession | undefined;
	for (const name of names) {
		if (!name.endsWith(GONE)) continue;
		const link = name.slice(0, -GONE.length);
		for (const gone of goneIn(join(claims, name), link)) {
			if (!gone.last.addresses.includes(address)) continue;
			if (latest === undefined || gone.at > latest.at) latest = gone;
		}
	}
	return latest;
}

/**
 * How long the node must have kept a session gone before what it asked
 * is no longer asked again: a link dropping a moment, or a machine's
 * presence read a tick late, says for that long that a live session has
 * gone (round 000015 on #2788, B).
 */
export const GONE_FOR_MS = 2 * 60 * 1000;

/**
 * Whether a session gone elsewhere went after it said what it said at
 * `said`, an ISO time: never where that time can't be read, so a message
 * whose time is garbled is taken as from a session still there (round
 * 000015 on #2788, C).
 */
export function wentAfter(gone: GoneElsewhere, said: string): boolean {
	const at = Date.parse(said);
	return Number.isFinite(at) && gone.at > at;
}

/**
 * Whether a session the node keeps gone is to be taken as gone for what
 * it said at `said`: it went after, and the node has kept it gone for
 * {@link GONE_FOR_MS}, so a question it asked is held back only past a
 * moment's gap in its presence (round 000015 on #2788, B).
 */
export function goneSince(
	gone: GoneElsewhere,
	said: string,
	now = Date.now(),
): boolean {
	return wentAfter(gone, said) && now - gone.at >= GONE_FOR_MS;
}

/** A gone session with what its last presence said, its addresses among it. */
interface GoneSession extends GoneElsewhere {
	readonly last: LastSaid;
}

/** What a gone session's last presence said beside its addresses. */
function lastSaid(
	session: string,
	addresses: readonly string[],
	presence: Record<string, unknown>,
): LastSaid {
	const ended = textOr(presence.ended);
	const since = presence.unreachableSince;
	const startedBy = textOr(presence.startedByAs);
	return {
		session,
		addresses,
		...(ended !== undefined && Number.isFinite(Date.parse(ended))
			? { ended }
			: {}),
		...(typeof since === "number" && Number.isFinite(since)
			? { unreachableSince: since }
			: {}),
		...(startedBy !== undefined && isAddress(startedBy) ? { startedBy } : {}),
	};
}

/**
 * The sessions one `.gone` file holds, those it says in another shape
 * left out; of a file torn at its end, those whole before the tear,
 * and none from a file removed or torn in its first line.
 */
function goneIn(file: string, link: string): GoneSession[] {
	let kept: unknown;
	try {
		kept = wholeBeforeTear(readFileSync(file, "utf8"));
	} catch {
		// Removed, or torn before any session's line ended: it says no
		// session whole until the node next writes it.
		return [];
	}
	if (!isRecord(kept)) return [];
	return Object.entries(kept).flatMap(([session, entry]) => {
		if (!(isRecord(entry) && typeof entry.at === "number")) return [];
		const presence = entry.presence;
		if (!(isRecord(presence) && Array.isArray(presence.addresses))) return [];
		const addresses = presence.addresses.filter(
			(address): address is string => typeof address === "string",
		);
		const machine =
			textOr(presence.relayedFrom) ?? textOr(presence.machine) ?? link;
		const { carry } = carrySaid(presence.carry);
		const carrying =
			carry?.state === "carrying"
				? { carrying: { to: carry.to, since: carry.since } }
				: {};
		const last = lastSaid(session, addresses, presence);
		return [{ machine, at: entry.at, ...carrying, last }];
	});
}

/**
 * What a `.gone` file's text says: all of it, or where that doesn't
 * parse, what stands before its last newline, closed, since a write
 * cut short tears only the last line. Throws where neither parses.
 */
function wholeBeforeTear(text: string): unknown {
	try {
		return JSON.parse(text);
	} catch {
		// Torn: every line before the last ends a whole session.
		const whole = text.slice(0, Math.max(text.lastIndexOf("\n"), 0));
		return JSON.parse(`${whole.replace(/,$/, "")}}`);
	}
}

function textOr(value: unknown): string | undefined {
	return typeof value === "string" && value !== "" ? value : undefined;
}
