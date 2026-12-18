/**
 * Which hyphae on this machine are given their new id now, and why
 * each of the rest keeps its old one for the time being.
 *
 * Only an ended hypha moves. The node shares a record between machines
 * by its id, so a folder renamed under a live share reads there as
 * every file deleted, and that deletion is carried to every machine
 * sharing it; an ended record is shared no longer, so each machine
 * renames its own copy and nothing crosses (G2E0EI, who holds the
 * share, 16 December 2026). A hypha still growing waits for the share
 * to carry a rename as the same record.
 *
 * A hypha that moves is named by its new id only in records that move
 * with it: a record that stays is not rewritten, since two machines
 * rewriting one shared file apart would each keep the other's copy
 * beside its own. So a hypha that a staying record names in its front
 * matter stays too, or that name would find nothing.
 */

import { basename } from "node:path";
import { saidId } from "../../../core/quest/said.ts";
import type { QuestStatus } from "../../../quest/types.ts";
import type { QuestEntry } from "../discovery/discovery.ts";
import { TIES, tiesFrom } from "../fields/ties.ts";
import { worksTo } from "../fields/works-to.ts";
import { newIdOf } from "./mentions.ts";

/** One hypha's record moving to its new id. */
export interface Move {
	from: string;
	to: string;
	/** The record's folder as it stands, named for `from`. */
	dir: string;
}

/** One hypha keeping its old id, and why. */
export interface Stay {
	id: string;
	why: string;
}

/** What a pass over this machine's records would do. */
export interface ReIdPlan {
	moves: Move[];
	stays: Stay[];
}

/** The statuses a record keeps once its hypha has ended. */
const ENDED: ReadonlySet<QuestStatus> = new Set(["concluded", "retired"]);

/** The hyphae `entry`'s front matter names by their long ids. */
function namedBy(entry: QuestEntry): string[] {
	const fm = entry.doc.frontMatter;
	const tied = tiesFrom(fm._extra?.[TIES]).map((tie) => tie.to);
	return [fm.parent, worksTo(fm), ...tied].filter(
		(id): id is string => typeof id === "string",
	);
}

/**
 * Why `entry` is left by what its own record says, or nothing: it has
 * not ended, or a record already stands under `taken`, its new id.
 */
function whyLeft(entry: QuestEntry, taken?: string): string | undefined {
	if (!ENDED.has(entry.doc.frontMatter.status)) return "it has not ended";
	return taken === undefined
		? undefined
		: `a record named ${taken} is here already`;
}

/**
 * Plan the pass over `quests`, every record this machine holds.
 * `held` says why a record that has ended must still be left where it
 * is (the node shares it, a process works inside it), or nothing.
 */
export function planReId(
	quests: ReadonlyMap<string, QuestEntry>,
	held: (entry: QuestEntry) => string | undefined,
): ReIdPlan {
	const moving = new Map<string, Move>();
	const stays = new Map<string, string>();
	for (const [id, entry] of quests) {
		// A pass stopped between a record's files and its folder left a
		// README naming the new id in a folder named for the old, which
		// is read here by its folder and only has its rename left.
		const from = newIdOf(id) === undefined ? basename(entry.dir) : id;
		const to = newIdOf(from);
		if (to === undefined || (from !== id && to !== id)) continue;
		// The index answers an id for its twin's record, so only a record
		// whose own id is the new one stands in its way.
		const taken = from === id && quests.get(to)?.doc.frontMatter.id === to;
		const why = whyLeft(entry, taken ? to : undefined);
		const reason = why ?? held(entry);
		if (reason === undefined) moving.set(from, { from, to, dir: entry.dir });
		else stays.set(from, reason);
	}
	// A hypha kept back keeps back those it names, so the loop runs
	// until a whole look over the records keeps nothing more back.
	let kept = true;
	while (kept) {
		kept = false;
		for (const [id, entry] of quests) {
			if (moving.has(id)) continue;
			for (const named of namedBy(entry)) {
				if (!moving.delete(named)) continue;
				stays.set(named, `${saidId(id)} names it and keeps its own id`);
				kept = true;
			}
		}
	}
	const byId = (a: { id: string }, b: { id: string }) =>
		a.id.localeCompare(b.id);
	return {
		moves: [...moving.values()].sort((a, b) => a.from.localeCompare(b.from)),
		stays: [...stays].map(([id, why]) => ({ id, why })).sort(byId),
	};
}
