/**
 * What a record says of a tree being cut, and whether a tree stands
 * where its record's path doesn't read.
 *
 * Two roads left a tree standing that no record named. A cut was written
 * down only once its provider answered, so a session killed inside a cut
 * that takes minutes left whatever stood by then to nobody: a record is
 * now written first, marked as being cut (`cut-afresh.ts`). And a reading
 * dropped every record whose path didn't read, though the folder above
 * it may only have been unreadable, or the tree may stand as more than
 * the folder its record names, as a container does whose checkout went:
 * the tree's provider is asked now, and a record nobody can speak for
 * stays on disk.
 *
 * Apart from the memory and the broker, which both read it: it imports
 * neither, so each can.
 */

import { existsSync, lstatSync } from "node:fs";
import { isGone } from "../../internal/files/errno.ts";
import type { Owner } from "../process/index.ts";
import type { HeldTree, TreeProvider } from "./broker.ts";
import type { TreeRequest } from "./tree.ts";

/** A cut under way: when it began, and the process that began it. */
export interface CutMark {
	/** When the cut began, in milliseconds since the epoch. */
	at: number;
	/** The process cutting it, where the machine says when it started. */
	by?: Owner;
}

/** What a tree's record holds while the tree is cut. */
export interface BeingCut {
	/**
	 * A cut of it under way, written before its provider is asked and
	 * cleared once the provider answers, so a tree a killed cut left
	 * part-made is named. One that stays is a cut that was killed, or
	 * that failed with something standing: the next ask for the tree has
	 * its provider finish it, and a sweep judges it as any tree once its
	 * cutter has ended. Kept through every other write of the record as
	 * the disk says it under the lock, never as a caller's copy does.
	 */
	cutting?: CutMark;
}

/**
 * What a provider may say of where its trees stand. Each is optional,
 * so a provider written before them is one that can't say.
 */
export interface TreeStanding {
	/**
	 * Where a tree cut for this request will stand, asked before the cut
	 * so its record can be written first; nothing where that isn't known
	 * until it is cut. Cheap and synchronous, and it makes nothing. One
	 * without it has its tree written down only once the cut answers.
	 */
	willStandAt?(request: TreeRequest): string | undefined;
	/**
	 * Whether the tree a record names stands, asked only where nothing
	 * reads at the record's path: true keeps the record, as for a tree
	 * that is more than that folder, false drops it, and nothing leaves
	 * it on disk, unlisted. Cheap and synchronous: every reading of the
	 * records asks it. One without it is asked of the folder alone
	 * ({@link folderStands}).
	 */
	stands?(held: HeldTree): boolean | undefined;
}

/** What rewriting a record does to its mark: sets one, or clears it. */
export type CutSaid = CutMark | "whole";

/** Whether a tree stands, is gone, or nobody here can say. */
export type Standing = "stands" | "gone" | "untold";

/**
 * Whether `held`'s record says the tree is being cut. A record is a
 * file anybody may edit, so only a dated mark reads as one.
 */
export function isBeingCut(held: HeldTree): boolean {
	const mark: unknown = held.cutting;
	return (
		typeof mark === "object" &&
		mark !== null &&
		"at" in mark &&
		typeof mark.at === "number" &&
		Number.isFinite(mark.at)
	);
}

/**
 * What a record written now says of a cut, as a field to spread: `said`
 * where its writer begins a cut or ends one, else what the key's `own`
 * record says as read under the lock.
 */
export function cutNow(
	own: HeldTree | undefined,
	said: CutSaid | undefined,
): BeingCut {
	if (said === "whole") return {};
	const kept = own !== undefined && isBeingCut(own) ? own.cutting : undefined;
	const mark = said ?? kept;
	return mark === undefined ? {} : { cutting: mark };
}

/**
 * Whether the folder at `path` stands, by the disk alone: false only
 * where the disk says nothing is there, and nothing where it can't be
 * looked at, as under a folder this process may not search.
 */
export function folderStands(path: string): boolean | undefined {
	try {
		lstatSync(path);
		return true;
	} catch (error) {
		return isGone(error) ? false : undefined;
	}
}

/**
 * Whether the tree `held` names stands. A path that reads stands, and so
 * does a tree being cut, whose folder may not be made yet. Past those
 * `says` is asked, the tree's provider where one is loaded, and only
 * its no reads as gone: with nobody to ask, nobody can say.
 */
export function treeStanding(
	held: HeldTree,
	says: ((held: HeldTree) => boolean | undefined) | undefined,
): Standing {
	if (existsSync(held.path) || isBeingCut(held)) return "stands";
	let said: boolean | undefined;
	try {
		said = says?.(held);
	} catch {
		// A provider that can't answer has said nothing.
		said = undefined;
	}
	if (said === undefined) return "untold";
	return said ? "stands" : "gone";
}

/**
 * Whether a tree stands, as the provider in `roster` that cut it says:
 * what a memory asks of a record whose path doesn't read. A provider
 * that can't say is asked of the folder alone, and one not loaded
 * answers nothing, so its record stays. A tree whose record names one
 * of `uncut`, ids no provider bears, as a carried tree's does, is its
 * folder and nothing more, so the folder answers for it.
 */
export function standsBy(
	roster: () => readonly TreeProvider[],
	uncut: readonly string[] = [],
): (held: HeldTree) => boolean | undefined {
	return (held) => {
		if (uncut.includes(held.providerId)) return folderStands(held.path);
		const by = roster().find((provider) => provider.id === held.providerId);
		if (by === undefined) return undefined;
		return by.stands === undefined ? folderStands(held.path) : by.stands(held);
	};
}
