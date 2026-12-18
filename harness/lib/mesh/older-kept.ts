/**
 * The older addresses a peer goes on answering to: those of a hypha
 * whose record says one of its sessions extended it, and none its last
 * presence held that no record bears out.
 *
 * A peer remembers what its last presence answered to, since a reload
 * or a log rolled over may no longer find it through the records
 * (peer.ts). Remembered so, an address was never asked after again: one
 * taken wrongly once stood through every start. On 18 December 2026 a
 * parked session woke answering to a hypha another cell had extended
 * and ended under, because that hypha's summary named the parked
 * session's id and a README's text holding an id was read as listing
 * it (address.ts). It was handed a question and two notes put to the
 * ended cell alone, and had it acted on them it would have run another
 * cell's order.
 *
 * So each remembered address is asked of its hypha's record before the
 * peer first answers to it. Where the record is at hand and lists
 * neither this session nor the one its log rolled from, the address is
 * let go, and the peer is told once, to say so in its log: what lies
 * for that address is read by nobody here, and stays where the mesh
 * keeps it for a cell that ended. Where the record lists one of them
 * the address is kept for good. Where no record is at hand, as for a
 * hypha not yet shared to this machine, or one whose README a share
 * has yet to lay whole, the address is kept and asked after again at a
 * later look, never let go on a record nobody could read.
 *
 * A record lists a session among the sessions of its README's front
 * matter, unless a machine's file beside it says it took that one out,
 * or among those any machine's file beside it holds: a session carried
 * here from a room is listed in that room's file, which only that
 * room wrote. A log knows the one session it rolled from, so a session
 * rolled over twice keeps an older hypha only where its record lists
 * it or the one before it.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { LeftUnread } from "../internal/carry/beside-record.ts";
import { listedSessions } from "../internal/quest/documents/frontmatter.ts";
import { everySeatsSessions } from "../internal/quest/sessions/seat-sessions.ts";
import { questAddress, sessionAddress } from "./address.ts";

/** What a hypha's record, as it lies on this machine, says of some sessions. */
type RecordSays = "listed" | "unlisted" | "unread";

/**
 * How long after the records were asked they are asked again for an
 * address still unsettled: the minute between two looks, so a peer
 * refreshed at each message reads no folder for each one.
 */
const ASKED_AGAIN_MS = 60_000;

/**
 * How old a folder's time is before it is trusted to say any later
 * change: within that a coarse clock could give a later one the same.
 */
const SETTLED_MS = 1000;

/** What the record of the hypha at `dir` says of `sessions`, any of them. */
function recordSays(dir: string, sessions: readonly string[]): RecordSays {
	let readme: ReturnType<typeof listedSessions>;
	try {
		readme = listedSessions(readFileSync(join(dir, "README.md"), "utf8"));
	} catch {
		// No README yet, or none that reads: the record is not at hand.
		return "unread";
	}
	if (readme === undefined) return "unread";
	let seats: ReturnType<typeof everySeatsSessions>;
	try {
		seats = everySeatsSessions(dir);
	} catch (error) {
		// A machine's file that can't be read may list any of them.
		if (error instanceof LeftUnread) return "unread";
		throw error;
	}
	const held = new Set(
		seats.flatMap((seat) => seat.sessions.map((one) => one.id)),
	);
	const tookOut = new Set(seats.flatMap((seat) => seat.gone));
	const inReadme = new Set(readme.map((one) => one.id));
	return sessions.some(
		(one) => held.has(one) || (inReadme.has(one) && !tookOut.has(one)),
	)
		? "listed"
		: "unlisted";
}

/** What this machine needs to judge a peer's remembered addresses. */
export interface OlderKeptAt {
	/** The folder of hyphae, one folder each with its README. */
	readonly quests: string;
	/** This session, and the one its log rolled from where it rolled. */
	readonly sessions: readonly string[];
	/** The time, for a test of a later look. */
	readonly now: () => number;
	/**
	 * Told the addresses just let go, once each, to say so in its log.
	 * One that throws costs only the saying.
	 */
	readonly letGo?: (addresses: readonly string[]) => void;
}

/** A peer's older addresses, judged by the records. */
export interface OlderKept {
	/**
	 * `older` without each address whose hypha's record, at hand, lists
	 * none of its sessions. `signing` is its loaded hypha's, which its
	 * own session record gives it and no README is asked for.
	 */
	keeps(older: readonly string[], signing: string | undefined): string[];
	/** Addresses a reading of the records found listing it: asked after no more. */
	borneOut(addresses: readonly string[]): void;
}

/** The judge of one peer's older addresses, for as long as the peer lives. */
export function olderKept(at: OlderKeptAt): OlderKept {
	// Its sessions' own addresses are theirs whatever a record says.
	const own = new Set(at.sessions.map(sessionAddress));
	const borne = new Set<string>();
	const gone = new Set<string>();
	// The folders of the hyphae going by each address, as last listed,
	// with the root's time then and whether that time could be trusted.
	let folders = new Map<string, string[]>();
	let listed: { mtimeMs: number; settled: boolean } | undefined;
	let asked: number | undefined;

	/** List the hyphae again where the root says it changed, or may have. */
	const list = (): void => {
		let mtimeMs: number;
		try {
			mtimeMs = statSync(at.quests).mtimeMs;
		} catch {
			// No folder of hyphae: no record is at hand.
			folders = new Map();
			listed = undefined;
			return;
		}
		if (listed?.settled && listed.mtimeMs === mtimeMs) return;
		const found = new Map<string, string[]>();
		try {
			for (const id of readdirSync(at.quests)) {
				const address = questAddress(id);
				found.set(address, [...(found.get(address) ?? []), id]);
			}
		} catch {
			// Unlisted, every address stays unsettled until it lists.
			return;
		}
		folders = found;
		listed = { mtimeMs, settled: Date.now() - mtimeMs > SETTLED_MS };
	};

	/** What the records at hand say of `address`: listed by any, unlisted by all, or unread. */
	const judged = (address: string): RecordSays => {
		const said = (folders.get(address) ?? []).map((id) =>
			recordSays(join(at.quests, id), at.sessions),
		);
		if (said.includes("listed")) return "listed";
		return said.length > 0 && said.every((one) => one === "unlisted")
			? "unlisted"
			: "unread";
	};

	return {
		keeps(older, signing) {
			const settled = (address: string) =>
				own.has(address) || address === signing || borne.has(address);
			const unsettled = older.filter(
				(address) => !settled(address) && !gone.has(address),
			);
			const now = at.now();
			const asks =
				unsettled.length > 0 &&
				(asked === undefined || now - asked >= ASKED_AGAIN_MS);
			const went: string[] = [];
			if (asks) {
				asked = now;
				list();
				for (const address of new Set(unsettled)) {
					const says = judged(address);
					if (says === "listed") borne.add(address);
					if (says === "unlisted") went.push(address);
				}
			}
			for (const address of went) gone.add(address);
			if (went.length > 0) {
				try {
					at.letGo?.(went);
				} catch {
					// Unsaid in its log; the address is let go all the same.
				}
			}
			return older.filter((address) => settled(address) || !gone.has(address));
		},
		borneOut(addresses) {
			for (const address of addresses) {
				borne.add(address);
				gone.delete(address);
			}
		},
	};
}
