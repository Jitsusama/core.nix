/**
 * Who carries what a cell that ended itself left, kept where the
 * record of open work reads it: a tie in the ended cell's own hypha.
 *
 * A cell that ends unfinished waits on one answer to its remains
 * (remains.ts) and its hypha's Journey then says which cell answered
 * and holds them. On 18 December 2026 a cell ended so, its Journey
 * holding «GEC99M answered its remains [01d0913d] and holds them»,
 * and the record of open work the person reads listed its one open
 * line as nobody's. That record reads who carries a hypha from a tie
 * or from a word kept by hand, never from a Journey's prose, so every
 * such end read as work nobody holds until a hand mended it.
 *
 * The tie is written by the cell that ends, in its own hypha, as
 * `hypha tie` writes one: it `draws` from the hypha the answering
 * cell extends, which the record reads as carried by that hypha
 * while a cell is on it. The ending cell's process is the only one
 * running as the end is made, and it often holds no record of the
 * answerer's hypha, which another machine keeps; a tie is its
 * keeper's claim and may name a hypha this machine holds no record
 * of (internal/quest/fields/ties.ts). The answerer's hypha is read
 * from its presence, which says it on every machine.
 *
 * Nothing false is written: a cell that extends no hypha, one no
 * presence here speaks of and one on the ended cell's own hypha get
 * no tie, and the Journey says which. A tie that can't be written
 * stops no end, and the Journey says it was not.
 */

import { tagOf } from "../core/quest/said.ts";
import { isHyphaId } from "../internal/quest/creation/id.ts";
import { mutateQuestFrontMatter } from "../internal/quest/fields/mutate.ts";
import { TIES, withTie } from "../internal/quest/fields/ties.ts";

/** What a presence says of a cell, as far as its carrying is read. */
export interface CellSeen {
	readonly addresses: readonly string[];
	/** The hypha it extends, by its long id. */
	readonly quest?: string;
}

/**
 * The hypha that carries a cell's remains, or why none is named: the
 * cell that answered extends `none`, no presence here is `unheard`
 * of it, or it extends the ended cell's `own` hypha.
 */
export type Carrier =
	| { readonly hypha: string }
	| { readonly without: "none" | "unheard" | "own" };

/**
 * The hypha the cell `taker` extends, as `seen`, the presences here,
 * say it, for the remains of a cell on the hypha `own`. A presence
 * that names a hypha is taken before one of the same address that
 * names none, since a session that ended on an address says nothing
 * of the one that answers by it now.
 */
export function carrierOf(
	seen: readonly CellSeen[],
	taker: string,
	own: string,
): Carrier {
	const its = seen.filter((one) => one.addresses.includes(taker));
	if (its.length === 0) return { without: "unheard" };
	const hypha = its
		.map((one) => one.quest?.trim() ?? "")
		.find((one) => isHyphaId(one));
	if (hypha === undefined) return { without: "none" };
	// One hypha under either prefix its id may open with is the same.
	return tagOf(hypha) === tagOf(own) ? { without: "own" } : { hypha };
}

/** Whether the hypha at `dir` now keeps that it draws from `hypha`. */
function tied(dir: string, hypha: string, since: string): string | undefined {
	try {
		const wrote = mutateQuestFrontMatter(dir, (fm) => {
			const listed = withTie(fm._extra?.[TIES], {
				cause: "draws",
				to: hypha,
				since,
			});
			// Kept already, by an earlier end or a hand.
			if (listed === undefined) return undefined;
			return { ...fm, _extra: { ...fm._extra, [TIES]: listed } };
		});
		return wrote.ok ? undefined : wrote.guidance;
	} catch (err) {
		// A lock another writer holds, or a folder gone: said, not thrown.
		return err instanceof Error ? err.message : String(err);
	}
}

/** What the record lacks where no tie is written, as a clause. */
const NO_TIE = "so its record keeps no tie that says who carries them";

/**
 * Keep in the record of the hypha at `dir`, the ended cell's `own`,
 * that it draws from the hypha the cell `taker` extends, and say what
 * came of it as its Journey holds it. One tie is kept however often
 * this is asked, and nothing is written where no hypha is named.
 */
export function carriedSaid(ended: {
	readonly dir: string;
	readonly own: string;
	readonly taker: string;
	readonly seen: readonly CellSeen[];
	/** When, in milliseconds. */
	readonly now: number;
}): string {
	const { taker } = ended;
	const carrier = carrierOf(ended.seen, taker, ended.own);
	if ("without" in carrier) {
		return {
			none: `${taker} extends no hypha, ${NO_TIE}.`,
			unheard: `No presence here says which hypha ${taker} extends, ${NO_TIE}.`,
			own: `${taker} extends this hypha too, so it is tied to no other.`,
		}[carrier.without];
	}
	const drawn = `it draws from ${carrier.hypha}, the hypha ${taker} extends`;
	const unwritten = tied(
		ended.dir,
		carrier.hypha,
		new Date(ended.now).toISOString(),
	);
	return unwritten === undefined
		? `Its record keeps the tie that says so: ${drawn}.`
		: `The tie that says so, that ${drawn}, could not be written in its record (${unwritten.replace(/\.$/u, "")}).`;
}
