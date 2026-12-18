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
import { join } from "node:path";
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
	/** Whether it is listed now only because it answered for its last look. */
	spent?: boolean;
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
	/** Told the line said of a steer a folder's time had hidden. */
	readonly say?: (line: string) => void;
}

/**
 * What is said, once a find, of a steer that lay in an inbox whose
 * folder still said what it said when the inbox listed none: found
 * only because a listing answers for thirty looks, and laid `ago`
 * milliseconds before, where its file says when.
 */
export function hiddenSaid(inbox: string, ago: number | undefined): string {
	const lay =
		ago === undefined
			? "for a time its file does not say"
			: `for ${Math.round(ago / 1000)} s`;
	return `This machine's steer inbox ${inbox} held a steer ${lay} that its folder's time did not show: the disk it lies on does not move a folder's time with a name added, so a look found it only at the listing made each ${LOOKS_VOUCHED} looks. Tell the harness's owner which disk that inbox lies on.\n`;
}

/** How long ago a file was laid, or nothing where it can't be asked. */
function laidAgo(file: string, now: number): number | undefined {
	try {
		return now - statSync(file).mtimeMs;
	} catch {
		// Taken or gone since it was listed: when it was laid is not known.
		return undefined;
	}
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
	const say = reads.say ?? ((line: string) => process.stderr.write(line));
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
					if (was.looks < LOOKS_VOUCHED) return true;
					was.spent = true;
					return false;
				},
				async waiting(address) {
					const inbox = inboxOf(root, address);
					// Seen before it is listed, so a name added since moves it on.
					const asked = now();
					const at = seen(inbox);
					const names = at === "none" ? [] : await list(inbox);
					const [ready] = names === undefined ? [] : readyOf(names);
					if (names === undefined || ready !== undefined) {
						const was = quiet.get(address);
						// Listed only because its listing was spent, and its folder
						// says what it said then: the folder's time hid the steer.
						if (
							ready !== undefined &&
							was?.spent === true &&
							was.inbox !== undefined &&
							was.inbox === vouched(at, asked)
						) {
							say(hiddenSaid(inbox, laidAgo(join(inbox, ready), asked)));
						}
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
