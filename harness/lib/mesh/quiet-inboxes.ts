/**
 * Steer inboxes read only where one may hold a steer.
 *
 * Every running session looks, each minute, in the inbox of every
 * address of every parked peer for a steer that wakes it (parked.ts's
 * `wakeSteered`). Nearly every such inbox holds nothing or was never
 * made: on a machine of 501 presences on 18 December, 130 of them
 * parked, 64 inboxes stood and none held a steer, and each session
 * asked whether each peer was parked, by its marker's stat, and listed
 * each inbox off the thread, each minute all the same.
 *
 * A steer comes to lie in an inbox only by a name added to it, which
 * moves the folder's time, and an inbox is made only by a name added
 * under the root, which moves the root's. So an inbox that listed no
 * steer is listed again only once its folder says other than it did
 * then, and one that was not there is looked for again only once the
 * root does: a stat of the root a look, and one of each inbox that
 * stands. A folder vouches only where its time was a second old as it
 * was read, since within that second a coarse clock could give a later
 * change the same time. An inbox that holds a steer is read at each
 * ask, as before: whether it wakes its peer goes by more than the
 * folder.
 */

import { type Stats, statSync } from "node:fs";
import { readdir } from "node:fs/promises";
import { inboxOf, readyOf, type Steer, waitingSteers } from "./steer.ts";

/** How old a folder's time is before it is trusted to say any later change. */
const SETTLED_MS = 1000;

/** How many inboxes are remembered as holding nothing before all are let go. */
const MOST_REMEMBERED = 4096;

/**
 * How many looks one listing answers for before the inbox is listed
 * again whatever its folder says: a folder whose time did not move
 * with a name, as a disk that keeps times loosely may leave it, hides
 * a steer for half an hour of minute looks and no longer.
 */
export const LOOKS_VOUCHED = 30;

/** What said an inbox held no steer: its own folder, or the root it wasn't under. */
interface SaidBy {
	readonly inbox?: string;
	readonly root?: string;
	/** How many looks it has answered for since it was listed. */
	looks: number;
}

/** One look at the inboxes under a root. */
export interface InboxLook {
	/** Whether the inbox of `address` is known to hold no steer, by a stat at most. */
	holdsNone(address: string): boolean;
	/** The steers waiting in the inbox of `address`, read off the thread. */
	waiting(address: string): Promise<Steer[]>;
}

/** The inboxes under one root, with those that held nothing remembered. */
export interface QuietInboxes {
	/** A look, which asks the root once for all it is asked of. */
	look(): InboxLook;
}

/** How an inbox is read, for a test that counts the reads. */
export interface InboxReads {
	/** The names in a folder, or nothing where it won't list. */
	readonly list?: (inbox: string) => Promise<string[] | undefined>;
	/** The steers waiting in an inbox. */
	readonly read?: (inbox: string) => Promise<Steer[]>;
	/** The time, for a test of a folder that has or hasn't settled. */
	readonly now?: () => number;
}

/** A folder as a stat sees it: `none` where it isn't there, nothing where it can't be asked. */
function seen(folder: string): Stats | "none" | undefined {
	try {
		return statSync(folder, { throwIfNoEntry: false }) ?? "none";
	} catch {
		// Not this account's to stat, or under what is no folder: unknown.
		return undefined;
	}
}

/**
 * What a folder seen at `asked` says of the names it holds, where its
 * time had settled by then: judged by when it was seen, never by a
 * later clock, which a slow listing would let vouch for a name that
 * came in the second the folder was seen in.
 */
function vouched(
	at: Stats | "none" | undefined,
	asked: number,
): string | undefined {
	if (at === undefined || at === "none") return undefined;
	if (asked - at.mtimeMs < SETTLED_MS) return undefined;
	return `${at.ino}:${at.mtimeMs}:${at.ctimeMs}`;
}

/** The names in a folder, or nothing where it won't list. */
function namesIn(inbox: string): Promise<string[] | undefined> {
	return readdir(inbox).catch(() => {
		// Gone since its stat, or unreadable: its reader says what it holds.
		return undefined;
	});
}

/**
 * The inboxes under `root`, each read only where it may hold a steer:
 * one that listed none is answered from memory while its folder, or
 * the root where it had no folder, says what it said then.
 */
export function quietInboxes(
	root: string,
	reads: InboxReads = {},
): QuietInboxes {
	const list = reads.list ?? namesIn;
	const read = reads.read ?? waitingSteers;
	const now = reads.now ?? Date.now;
	const quiet = new Map<string, SaidBy>();
	const remember = (address: string, by: SaidBy | undefined): void => {
		if (by === undefined) quiet.delete(address);
		else {
			if (quiet.size >= MOST_REMEMBERED) quiet.clear();
			quiet.set(address, by);
		}
	};
	return {
		look() {
			const under = vouched(seen(root), now());
			return {
				holdsNone(address) {
					const was = quiet.get(address);
					if (was === undefined) return false;
					const stands =
						was.root !== undefined
							? was.root === under
							: was.inbox === vouched(seen(inboxOf(root, address)), now());
					if (!stands) return false;
					was.looks += 1;
					return was.looks < LOOKS_VOUCHED;
				},
				async waiting(address) {
					const inbox = inboxOf(root, address);
					// Seen before it is listed, so a name added since moves it on.
					const asked = now();
					const at = seen(inbox);
					const names = at === "none" ? [] : await list(inbox);
					if (names === undefined || readyOf(names).length > 0) {
						quiet.delete(address);
						return read(inbox);
					}
					const stamp = at === "none" ? under : vouched(at, asked);
					remember(
						address,
						stamp === undefined
							? undefined
							: at === "none"
								? { root: stamp, looks: 0 }
								: { inbox: stamp, looks: 0 },
					);
					return [];
				},
			};
		},
	};
}

/** The inboxes remembered under each root, for the life of this module. */
const remembered = new Map<string, QuietInboxes>();

/** The one memory of the inboxes under `root` that this process keeps. */
export function quietUnder(root: string): QuietInboxes {
	let kept = remembered.get(root);
	if (kept === undefined) {
		kept = quietInboxes(root);
		remembered.set(root, kept);
	}
	return kept;
}
