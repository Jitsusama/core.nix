/**
 * What a room's kept seat says of its stay (`room.ts`): the words its
 * own session is told, the answer to an ask to take up the newest
 * harness, what an earlier runtime already told, and what would
 * satisfy each check for whoever asked it from outside to begin again.
 */

import { isRecord } from "../../lib/internal/record.ts";

/**
 * How a stay for a moved tree ends, told to the session that moved
 * it: on 11 December two seats that had each cut a work branch in
 * their sprout's tree were asked to end their runs so they would
 * follow, and nothing they left out could have let them.
 */
const MOVED_ROADS =
	"It follows once that tree stands on the branch it was cut as again, as a switch back to it before a run ends leaves it, or once its work is moved to a room whose cut takes a tree that has moved; ending a run changes nothing while the tree stands elsewhere";

/** How a stay ends for a tree that holds no branch of its sprout's name. */
const NO_BRANCH_ROADS =
	"It follows once that tree holds a branch of that name again, or once its work is moved to a room that starts it afresh; ending a run changes nothing while it holds none";

/**
 * The roads that fit what a moved tree's reason says: a switch back
 * cures a tree on another branch and nothing else, and where what the
 * tree stands on can't be read there is no road to name.
 */
export function roadsOf(moved: string): string | undefined {
	if (moved.includes(" and stands on ")) return MOVED_ROADS;
	if (moved.includes(" holds no branch of that name")) return NO_BRANCH_ROADS;
	return undefined;
}

/** A check of a seat's start that nothing the seat waits for passes. */
export type Check = "room" | "record" | "folder" | "tree" | "begins" | "node";

/**
 * What would satisfy each check, told to whoever asked a seat from
 * outside to begin again (asked-again.ts): they can't end a run in it
 * or switch its tree, so each names whose hand mends it and how.
 */
const ASKED_MENDS: Readonly<Record<Check, string>> = {
	room: "What would satisfy it: its room's launcher saying it keeps a seat's conversation across a start, which is read as a seat starts, so whoever keeps its room starts it under such a launcher or moves its work to a room that has one; another ask changes nothing",
	record:
		"What would satisfy it: its room's launcher saying it begins a carried session where it arrived, and answering where this one's record lies, both read as a seat starts; until then its work moves by a carry or to a fresh session, and another ask changes nothing",
	folder:
		"What would satisfy it: nothing in place, since a folder removed, or removed and made again, is not the one it began in; its work moves to a fresh session in a folder that stands",
	tree: "What would satisfy it: its tree standing again on the branch it was cut as, which the session itself can switch back to, or its work moved to a room whose cut takes a tree that has moved",
	begins:
		"What would satisfy it: its hold begun in the folder its conversation was made in, or its room's launcher saying a start by its id begins where the conversation was made, which is read as a seat starts; so whoever keeps its room starts it again so, or moves its work to a room where either holds, and another ask changes nothing",
	node: "What would satisfy it: its node laid at a build that takes a seat's ask to be started again and takes it back; ask again after that",
};

/** What would satisfy `check`, as an asker from outside is told it. */
export function askedMends(check: Check): string {
	return ASKED_MENDS[check];
}

/**
 * What a kept seat's session is told of its stay: why, whether it
 * ends by itself as the seat's own work goes on, and how the session
 * can end it where it can.
 */
export interface Keeps {
	readonly why: string;
	readonly passing?: boolean;
	readonly roads?: string;
}

/** What every passing hold is told under: one telling for a lay. */
const PASSING = "passing";

/** A node's refusal as the session is told it: never the node's words. */
export const REFUSED =
	"its node wouldn't start it again, in words its log holds";

/**
 * The telling of a stay on `runs` while `laid` is laid, and what it
 * is told under: each lasting reason once for a lay, and one passing
 * hold, so a hold that came and went never silences what the session
 * itself must mend. A lasting stay is promised no start by itself.
 */
export function telling(
	keeps: Keeps,
	laid: string,
	runs: string,
): { of: string; text: string } {
	const head = `Another harness is laid for this machine than this session runs: ${laid} is laid, ${runs} runs.`;
	const roads = keeps.roads === undefined ? "" : ` ${keeps.roads}.`;
	return keeps.passing
		? {
				of: PASSING,
				text: `${head} The session starts again on it by itself, on this conversation, between runs, once nothing would be lost. It stays for now: ${keeps.why}.`,
			}
		: {
				of: keeps.why,
				text: `${head} This session keeps the code it runs until that changes: ${keeps.why}.${roads}`,
			};
}

/** Another harness laid, and what keeps a seat from it, if anything. */
export interface Stands {
	readonly laid: string;
	readonly why?: string;
}

/** The message a kept seat's own session is told its stay in. */
export const LAID_ELSEWHERE = "harness-laid-elsewhere";

/**
 * What a session that asks to take up the newest harness is answered
 * where its follower stands at `stands`: that nothing is reloaded,
 * and either that the seat starts again once the run has ended or
 * what keeps it. Until 11 December such an ask reloaded the folder the
 * seat already ran and said "Reloaded", so the session took itself for
 * current. It ends no work: nothing starts a turn after a start made
 * again, so the session is told to carry on, and the way to read its
 * folder's settings again is named, which a harness laid must not
 * keep it from.
 */
export function laidSaid(stands: Stands): string {
	const laid = `Another harness is laid for this machine than this session runs (${stands.laid}).`;
	return stands.why === undefined
		? `${laid} Nothing is reloaded: the session starts again on it by itself, on this conversation, once this run has ended and nothing it holds would be lost. Carry on with your work. To read this folder's settings again now, on the code it runs, call reload with onto "installed".`
		: `${laid} Nothing is reloaded, and it keeps the code it runs: ${stands.why}. To read this folder's settings again all the same, call reload with onto "installed".`;
}

/**
 * Whether `branch` holds a telling of `laid` under `of`: each start of
 * the runtime makes a follower that has told nothing, and a kept seat
 * that reloads would otherwise be told the same lay again.
 */
export function toldBefore(
	branch: readonly unknown[],
	laid: string,
	of: string,
): boolean {
	return branch.some(
		(entry) =>
			isRecord(entry) &&
			entry.type === "custom_message" &&
			entry.customType === LAID_ELSEWHERE &&
			isRecord(entry.details) &&
			entry.details.laid === laid &&
			entry.details.of === of,
	);
}
