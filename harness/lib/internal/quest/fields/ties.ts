/**
 * The ties a hypha's README names to other hyphae, each by its cause.
 *
 * Joel, 16 December 2026, of what the workflow should become: "we
 * definitely want to maintain strong assets, interconnectedness, and
 * even extend that further." A mycelium is a web and not a tree: where
 * two hyphae meet they fuse, which is anastomosis, and what one part
 * absorbs is translocated to the part that grows, from a source to a
 * sink. Until this field a hypha could name one other only, the one it
 * branched from, so work that came up beside another, fed it or leaned
 * on it could say so nowhere a reader would find it.
 *
 * A tie is the claim of the hypha that keeps it, as `works-to` is: any
 * hypha may be named, the one named is told nothing and owes nothing by
 * it, and a reader of either sees the tie from its own end. The hypha a
 * ramus branched from stays in the record's own field, and is said as a
 * tie beside these.
 *
 * Since the claim is its keeper's alone, the hypha named need not have
 * a record on the machine that writes it. A cell on a cloud machine
 * carries hyphae another machine of its realm keeps, and on 17 December
 * 2026 nine of thirty such carriers could not say so, each refused a
 * tie to a hypha its machine held no record of. So a tie may name any
 * hypha by its whole long id, and one whose hypha has no record here is
 * said as kept and unread here, never as broken.
 */

import { saidId, tagOf } from "../../../core/quest/said.ts";
import { isRecord } from "../../record.ts";

/** The field a README keeps them in. */
export const TIES = "ties";

/** Why a hypha is tied to another, in the word its README keeps. */
export type TieCause = "fuses" | "nourishes" | "draws";

/**
 * How each cause is said from the hypha that keeps the tie, and from
 * the one it names: it fused with that one, what it yields goes to that
 * one, or it lives on what that one yields.
 */
const CAUSE_SAID: Readonly<Record<TieCause, { out: string; back: string }>> = {
	fuses: { out: "fused with", back: "fused with it" },
	nourishes: { out: "nourishes", back: "nourishes it" },
	draws: { out: "draws from", back: "draws from it" },
};

/** The causes a refusal offers. */
export const TIE_CAUSES = "fuses, nourishes or draws";

/** The most ties a README keeps, so a hand's long list can't flood a show. */
export const MOST_TIES = 64;

/** One tie: why, to which hypha by its id, and since when. */
export interface Tie {
	readonly cause: TieCause;
	readonly to: string;
	readonly since: string;
}

/** The cause `word` names, or nothing where it names none. */
export function tieCause(word: string): TieCause | undefined {
	const asked = word.trim().toLowerCase();
	return Object.hasOwn(CAUSE_SAID, asked) ? (asked as TieCause) : undefined;
}

/**
 * The ties `said` lists, as a README's `ties` holds them, passing over
 * each entry with no cause this reads or no hypha named, so a hand's
 * slip loses one tie and not the list.
 */
export function tiesFrom(said: unknown): Tie[] {
	if (!Array.isArray(said)) return [];
	return said
		.flatMap((one): Tie[] => {
			const read = isRecord(one) ? tieOf(one) : undefined;
			return read ? [read] : [];
		})
		.slice(-MOST_TIES);
}

/**
 * `listed` with `tie` added at its end, or nothing where it already
 * holds one of the same cause to the same hypha. What is there stays
 * as written, a hand's entries included.
 */
export function withTie(listed: unknown, tie: Tie): unknown[] | undefined {
	if (tiesFrom(listed).some((one) => sameTie(one, tie))) return undefined;
	const kept = Array.isArray(listed) ? listed : [];
	return [...kept, { cause: tie.cause, to: tie.to, since: tie.since }].slice(
		-MOST_TIES,
	);
}

/**
 * `listed` without the tie of `cause` to `to`, or nothing where it
 * holds none. An entry this can't read is kept as written.
 */
export function withoutTie(
	listed: unknown,
	tie: Pick<Tie, "cause" | "to">,
): unknown[] | undefined {
	if (!Array.isArray(listed)) return undefined;
	const kept = listed.filter((one) => {
		const read = isRecord(one) ? tieOf(one) : undefined;
		return !(read && sameTie(read, tie));
	});
	return kept.length === listed.length ? undefined : kept;
}

/**
 * The id of the record `said` names among those this machine holds,
 * `held` by their ids: by its long id, or by its tag alone, which no
 * two hyphae share. Nothing where no record here goes by it.
 */
export function heldAs(
	said: string,
	held: ReadonlyMap<string, unknown>,
): string | undefined {
	if (held.has(said)) return said;
	const tag = tagOf(said);
	if (!tag) return undefined;
	return [...held.keys()].find((id) => tagOf(id) === tag);
}

/** What follows a tie whose hypha this machine holds no record of. */
const UNREAD = "(kept and unread here: this machine holds no record of it)";

/**
 * A tie as its own hypha says it on a machine that holds the records
 * `held`: as {@link saidTie} says it, and as kept and unread here where
 * none of them is the hypha it names.
 */
export function saidOwnTie(
	tie: Pick<Tie, "cause" | "to">,
	held: ReadonlyMap<string, unknown>,
): string {
	const said = saidTie(tie, saidId(tie.to));
	return heldAs(tie.to, held) ? said : `${said} ${UNREAD}`;
}

/** A tie as its own hypha says it: "nourishes FZ9MFJ". */
export function saidTie(tie: Pick<Tie, "cause">, to: string): string {
	return `${CAUSE_SAID[tie.cause].out} ${to}`;
}

/** A tie as the hypha it names says it: "FZ9MFJ nourishes it". */
export function saidTieBack(tie: Pick<Tie, "cause">, from: string): string {
	return `${from} ${CAUSE_SAID[tie.cause].back}`;
}

/** Whether two ties are one: the same cause to the same hypha. */
function sameTie(
	one: Pick<Tie, "cause" | "to">,
	other: Pick<Tie, "cause" | "to">,
): boolean {
	return one.cause === other.cause && one.to === other.to;
}

/** One entry read, or nothing where it is no tie. */
function tieOf(one: Record<string, unknown>): Tie | undefined {
	const { cause, to, since } = one;
	if (typeof cause !== "string" || typeof to !== "string") return undefined;
	const read = tieCause(cause);
	const named = to.trim();
	if (!read || named === "") return undefined;
	return {
		cause: read,
		to: named,
		since: typeof since === "string" ? since : "",
	};
}
