/**
 * What a lead's row says of the hyphae under it: each mission's row
 * gains `parent`, the one hypha its record puts it under, and a row
 * with rows beneath it gains `under`, what they spent and landed.
 *
 * A row counted a hypha's own spend and changes alone. A lead whose
 * work was built by cells on hyphae of their own so read as near
 * nothing: on 18 December one lead's row said one change against some
 * $558 in seven days, with some 25 merged changes built for it on
 * hyphae it or the mesh had started. «is every dollar giving me
 * value» had no answer at a lead.
 *
 * A hypha is under one hypha: the one its README names as leading it,
 * else the hypha its asker's address is the tag of
 * (lib/internal/quest/fields/asker.ts), else the one the cell its work
 * split from names the same way (split-from.ts). A tie adds no
 * parent, so no row is counted under two. `under` is EVERY DEPTH
 * beneath a row by `parent`, its own left out, and it holds counts and
 * dollars only, never a list: a day's file held 1,467 rows on 18
 * December and its reader refuses a file past 4 MiB.
 *
 * Hyphae under each other in a loop, as one under a second that is
 * under the first, are each counted once: every row of the loop says
 * what the others and the rows beneath them came to with `whole`
 * false, and the loop's rows are counted as unplaced, beside the rows
 * that name an asker or a maker no hypha this machine keeps answers
 * to.
 *
 * What it gets wrong, which a reader of the figures is owed first. A
 * hub that started many cells reads their whole spend under it,
 * whatever each was for. A hypha with no spend in the window is no
 * row, so what it landed is under nobody, though the rows beneath it
 * are still counted under the rows above it. And an asker or a maker
 * is read as a hypha's tag, which a cell's address is only for a cell
 * on its own hypha: a session on another's hypha names that hypha,
 * never one of its own, and one that signs with its session's address
 * names none.
 */

import { tagOf } from "../../lib/core/quest/said.ts";
import type { QuestIndex } from "../../lib/internal/quest/discovery/discovery.ts";
import { ASKER } from "../../lib/internal/quest/fields/asker.ts";
import {
	SPLIT_FROM,
	splitFromOf,
} from "../../lib/internal/quest/fields/split-from.ts";
import { isAddress } from "../../lib/mesh/address.ts";
import type { MissionRow, MissionsUnder } from "./missions.ts";

/** What a hypha's record says of who it is under. */
export interface HyphaAbove {
	/** The hypha its README names as leading it, by its whole id. */
	readonly leading?: string;
	/** The cell its README says asked for it, by address. */
	readonly asker?: string;
	/** The cell its README says its work split from, by address. */
	readonly splitFrom?: string;
}

/** What each hypha a machine keeps says of who it is under, by its whole id. */
export type HyphaeAbove = ReadonlyMap<string, HyphaAbove>;

/** The rows with what each is under and what is under it, and how many are unplaced. */
export interface RowsPlaced {
	readonly rows: MissionRow[];
	/**
	 * How many rows name an asker or a maker that no hypha this machine
	 * keeps answers to, or sit in a loop of hyphae each under the next.
	 */
	readonly unplaced: number;
}

/**
 * What every hypha in `index` says of who it is under: the hypha
 * leading it, its asker where the line holds one name, and the cell
 * its work split from. A tie is none of them.
 */
export function hyphaeAbove(index: QuestIndex): HyphaeAbove {
	return new Map(
		[...index.quests].map(([id, { doc }]): [string, HyphaAbove] => {
			const said = doc.frontMatter;
			const asker = splitFromOf(said._extra?.[ASKER]);
			const splitFrom = splitFromOf(said._extra?.[SPLIT_FROM]);
			return [
				id,
				{
					...(said.parent ? { leading: said.parent } : {}),
					...(asker === undefined ? {} : { asker }),
					...(splitFrom === undefined ? {} : { splitFrom }),
				},
			];
		}),
	);
}

/**
 * The one hypha of `kept` each tag is the tag of, in capitals; a tag
 * two of them share is nobody's, since nothing says which was meant.
 */
function byTag(kept: HyphaeAbove): ReadonlyMap<string, string | undefined> {
	const ids = new Map<string, string | undefined>();
	for (const id of kept.keys()) {
		const tag = tagOf(id);
		if (tag !== undefined) ids.set(tag, ids.has(tag) ? undefined : id);
	}
	return ids;
}

/** The hypha each kept hypha is under, and those that name a cell none answers to. */
interface Above {
	readonly parent: ReadonlyMap<string, string>;
	readonly unanswered: ReadonlySet<string>;
}

/** Who each hypha of `kept` is under, as its record says by the first line that names one. */
function aboveOf(kept: HyphaeAbove): Above {
	const tags = byTag(kept);
	const parent = new Map<string, string>();
	const unanswered = new Set<string>();
	for (const [id, said] of kept) {
		// The person's own name fits an address's shape and names no cell.
		const cells = [said.asker, said.splitFrom].flatMap((cell) =>
			cell !== undefined && isAddress(cell) ? [cell.toUpperCase()] : [],
		);
		const above =
			said.leading ?? cells.flatMap((cell) => tags.get(cell) ?? [])[0];
		if (above !== undefined) parent.set(id, above);
		else if (cells.length > 0) unanswered.add(id);
	}
	return { parent, unanswered };
}

/** Nothing under a row yet. */
const NOTHING_UNDER: MissionsUnder = {
	quests: 0,
	here: 0,
	said: 0,
	live: 0,
	merged: 0,
	unknown: 0,
	open: 0,
	unread: 0,
	whole: true,
};

/** What is `under` a row once `row` is counted beneath it too. */
function withBeneath(under: MissionsUnder, row: MissionRow): MissionsUnder {
	return {
		quests: under.quests + 1,
		here: under.here + row.here,
		said: under.said + row.said,
		live: under.live + row.live.length,
		merged: under.merged + row.merged.length,
		unknown: under.unknown + row.unknown.length,
		open: under.open + row.open,
		unread: under.unread + row.unread,
		whole: under.whole && row.whole,
	};
}

/**
 * `rows` as given, each with the hypha it is under and what the rows
 * beneath it at every depth came to, as the records in `kept` say. A
 * row whose hypha `kept` doesn't hold says neither, and is not
 * unplaced: nothing here says whom it names.
 */
export function rowsPlaced(
	rows: readonly MissionRow[],
	kept: HyphaeAbove,
): RowsPlaced {
	const { parent, unanswered } = aboveOf(kept);
	const spent = new Set(rows.map((row) => row.quest));
	const under = new Map<string, MissionsUnder>();
	const looped = new Set<string>();
	for (const row of rows) {
		// Up from the row, a hypha at a time, each met once: a walk that
		// comes back to where it began is a loop the row is part of.
		const met = new Set([row.quest]);
		let above = parent.get(row.quest);
		while (above !== undefined && !met.has(above)) {
			if (spent.has(above)) {
				under.set(above, withBeneath(under.get(above) ?? NOTHING_UNDER, row));
			}
			met.add(above);
			above = parent.get(above);
		}
		if (above === row.quest) looped.add(row.quest);
	}
	return {
		rows: rows.map((row) => {
			const above = parent.get(row.quest);
			const beneath = looped.has(row.quest)
				? { ...(under.get(row.quest) ?? NOTHING_UNDER), whole: false }
				: under.get(row.quest);
			return {
				...row,
				...(above === undefined ? {} : { parent: above }),
				...(beneath === undefined ? {} : { under: beneath }),
			};
		}),
		unplaced: rows.filter(
			(row) => unanswered.has(row.quest) || looped.has(row.quest),
		).length,
	};
}
