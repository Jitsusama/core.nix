/**
 * One pass over a quests root: every ended hypha there that may move
 * is given its new id, and the rest are said with why they were left.
 *
 * What holds an ended record back is read here, from two places this
 * machine keeps. The node shares a record for as long as a file named
 * for its id stands in the folder the node keeps its shares in, and a
 * share ended by a record's end can be made again by hand, so that
 * folder is read as the pass is planned and again under each record's
 * lock. Where that folder is another account's, as on a cloud machine,
 * the node is asked of each record at those two moments instead. And a
 * session nobody closed that is still on a record holds
 * its folder's path, which a rename would take from under it.
 *
 * A machine's configuration can name a hypha by its whole id, in a
 * file a rename doesn't reach. One it names by the old id and not by
 * the new one is left too, since the name would find nothing after.
 * And a pass can be held to some records alone: the one asked for, or
 * the ones its caller kept whole first.
 *
 * A record keeps more than its own folder: its scratch lies in a
 * folder of its id elsewhere. An ended record's is taken away at its
 * end, so one is seldom there, and where one still stands it is
 * renamed after the record so it is not left under a name nothing
 * reads.
 */

import { existsSync, renameSync } from "node:fs";
import { join } from "node:path";
import { count } from "../../../ui/count.ts";
import { newPass } from "../discovery/discovery-reads.ts";
import { discoverQuestsUncached } from "../discovery/discovery-walk.ts";
import { applyMove } from "./apply.ts";
import { type Kept, keepWhole } from "./kept.ts";
import { newIdOf } from "./mentions.ts";
import { type Move, planReId, type Stay } from "./plan.ts";

/** What a pass is asked. */
export interface PassAsked {
	/** The quests root whose records it goes over. */
	readonly root: string;
	/**
	 * The folders this machine's nodes keep their shares in, one a
	 * realm: a record whose id names a `.json` file in one is shared.
	 */
	readonly shared: readonly string[];
	/**
	 * Whether this machine's node says it still shares a record, asked
	 * of the node where the folders of its shares can't be read.
	 */
	readonly nodeShares?: (id: string) => boolean;
	/** The long ids of the hyphae that sessions nobody closed are on. */
	readonly sessionsOn: ReadonlySet<string>;
	/**
	 * The folders that keep one folder a record under its id, beside
	 * the record itself, as the scratch folders do.
	 */
	readonly beside?: readonly string[];
	/**
	 * The hyphae this machine's configuration names by their whole
	 * ids, each with where it names it.
	 */
	readonly named?: ReadonlyMap<string, string>;
	/**
	 * The only records this pass may move, by their old ids, where it
	 * is held to some.
	 */
	readonly only?: ReadonlySet<string>;
	/** Whether to move the records, or only say what would move. */
	readonly write: boolean;
}

/** What a pass did, or would do. */
export interface PassSaid {
	readonly write: boolean;
	/** The records moved, or that would be. */
	readonly moves: readonly Move[];
	/** The records left, each with why. */
	readonly stays: readonly Stay[];
	/** The files rewritten and the mentions in them, where it wrote. */
	readonly files: number;
	readonly mentions: number;
}

/** Why a share keeps the record `id` where it is, or nothing. */
function sharedStill(asked: PassAsked, id: string) {
	const filed = asked.shared.some((folder) =>
		existsSync(join(folder, `${id}.json`)),
	);
	return filed || asked.nodeShares?.(id) === true
		? "this machine's node shares it"
		: undefined;
}

/** What every record the configuration keeps back is said to be left for. */
const NAMED = "this machine's configuration names it by this id";

/**
 * Why the machine's configuration keeps the record `id` where it is,
 * or nothing: it names the id, and not the id the record would take.
 */
function namedStill(asked: PassAsked, id: string) {
	const where = asked.named?.get(id);
	const to = newIdOf(id);
	if (where === undefined) return undefined;
	if (to !== undefined && asked.named?.has(to)) return undefined;
	return `${NAMED}, in ${where}`;
}

/** Why a pass held to some records leaves the record `id`, or nothing. */
function unasked(asked: PassAsked, id: string) {
	return asked.only === undefined || asked.only.has(id)
		? undefined
		: "this pass was not asked to move it";
}

/**
 * Rename what a moved record keeps under its id in each folder beside
 * it, leaving one whose new name is taken already.
 */
function moveBeside(beside: readonly string[], move: Move): void {
	for (const folder of beside) {
		const from = join(folder, move.from);
		const to = join(folder, move.to);
		if (existsSync(from) && !existsSync(to)) renameSync(from, to);
	}
}

/** Go over the root once. */
export function reIdPass(asked: PassAsked): PassSaid {
	const { quests } = discoverQuestsUncached(asked.root, newPass()).index;
	const plan = planReId(quests, (entry) => {
		const id = entry.doc.frontMatter.id;
		return (
			sharedStill(asked, id) ??
			(asked.sessionsOn.has(id) ? "a session is still on it" : undefined) ??
			namedStill(asked, id) ??
			unasked(asked, id)
		);
	});
	const said = { write: asked.write, files: 0, mentions: 0 };
	if (!asked.write) return { ...said, moves: plan.moves, stays: plan.stays };
	const moving = new Set(plan.moves.map((move) => move.from));
	const moves: Move[] = [];
	const stays = [...plan.stays];
	for (const move of plan.moves) {
		const applied = applyMove(move, moving, () =>
			sharedStill(asked, move.from),
		);
		if ("left" in applied) {
			stays.push({ id: move.from, why: applied.why });
			continue;
		}
		moveBeside(asked.beside ?? [], move);
		moves.push(move);
		said.files += applied.files;
		said.mentions += applied.mentions;
	}
	return { ...said, moves, stays };
}

/**
 * Go over the root to move its records, keeping each whole in `into`
 * first. What was kept is what moves: a record that ended since the
 * copies were made is left for the next pass, which keeps it first.
 * Where a copy reads other than its record nothing moves, and what
 * would have is said with the copy that differs. `copy` is how one
 * folder is copied, as {@link keepWhole} takes it.
 */
export function reIdPassKept(
	asked: Omit<PassAsked, "write">,
	into: string,
	copy?: (from: string, to: string) => void,
): { said: PassSaid; whole?: Kept } {
	const would = reIdPass({ ...asked, write: false });
	if (would.moves.length === 0) return { said: { ...would, write: true } };
	const whole = keepWhole(would.moves, into, copy);
	if ("differs" in whole) return { said: would, whole };
	const only = new Set(would.moves.map((move) => move.from));
	return { said: reIdPass({ ...asked, only, write: true }), whole };
}

/** The reasons records were left for, each with how many it left. */
function reasons(stays: readonly Stay[]): string[] {
	const counted = new Map<string, number>();
	// A reason that names the hypha keeping one back is one of a kind,
	// as is one that says where the configuration names it, so those
	// are counted together under what they share.
	const kind = (why: string) => {
		if (why.endsWith("names it and keeps its own id"))
			return "a hypha that keeps its own id names it";
		return why.startsWith(`${NAMED}, in `) ? NAMED : why;
	};
	for (const { why } of stays)
		counted.set(kind(why), (counted.get(kind(why)) ?? 0) + 1);
	return [...counted].map(([why, held]) => `  ${held}: ${why}`);
}

/** The printout of one root's pass. */
export function formatPass(root: string, said: PassSaid): string {
	const moved = count(said.moves.length, "hypha", "hyphae");
	const left = count(said.stays.length, "hypha", "hyphae");
	const first = said.write
		? `${root}: ${moved} given a new id, in ${count(said.files, "file")} and ${count(said.mentions, "mention")}; ${left} left as they are.`
		: `${root}: ${moved} would be given a new id; ${left} would be left as they are.`;
	const each = said.moves.map((move) => `  ${move.from} -> ${move.to}`);
	return `${[first, ...reasons(said.stays), ...each].join("\n")}\n`;
}
