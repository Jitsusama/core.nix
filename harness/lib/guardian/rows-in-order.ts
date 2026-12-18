/**
 * The rows that hold a session's acts for the person's word, in the
 * order they were held: the first is the row the person sees, each
 * later one waits behind it, and the row says how many wait.
 *
 * Each act held is a raising of its session's one approval
 * (wanted.ts), and a want says its topmost raising alone, so the
 * person's list showed the act held last. On 18 December a session
 * tried four acts in one call and its one row changed its words three
 * times in 2.3 seconds; another held a rerun and then the merge that
 * waits on it, their list showed the merge, and the rerun stood
 * unseen. So a row raised while another of its session stands is
 * raised behind it (lib/internal/session/raising-place.ts): the first
 * keeps its line, its start, its count and its answers, and each of
 * the rest comes up as that one is answered, its own ask under the
 * want's start and the count it was raised under.
 *
 * A row says, after its own words, how many wait behind it and that
 * each follows as a row of its own, and nothing where none does.
 * Only that sentence moves, and it is said in the row's whole, never
 * in its line. The person's daemon knows an ask by its session, its
 * kind, its start and its count (modules/agents/src/wants.rs,
 * `known`), none of which the sentence moves, so the row is the ask
 * it was and nothing rings for it. The daemon's sum of an ask reads
 * its whole (wants/summed.rs), so a row they put off returns as the
 * number moves: wanted where an act joins, since something new waits
 * on them, and not where one behind is taken back, which the sum
 * can't tell apart. Each such fall is a line in the journal, to be
 * counted by.
 *
 * The rows are counted again a moment after one leaves, so rows
 * lowered together, as a park lowers them or another line they type
 * ends them, are said no fewer between: whoever lowers several
 * lowers the last held first, so none behind is said as the one
 * before it goes. A yes they type takes the first alone.
 * A start that raises several kept rows says first how many are to
 * come ({@link rowsToCome}), so the first is said once, to the
 * letter as it was.
 */

import {
	type SessionRef,
	sessionKeyOf,
	sessionSlot,
} from "../core/session/index.ts";
import { journalCommand, sayInJournal } from "../internal/session/journal.ts";
import type { Wants } from "../internal/session/wants.ts";
import type { KeptRow } from "./kept-rows.ts";

/** A row that stands, as the order keeps it. */
interface Standing {
	/** What lowers its raising on its wants. */
	inner: () => void;
	/** Its line. */
	readonly said: string;
	/** Its whole, with no word of what waits behind it. */
	readonly whole: string | undefined;
	/** How many its whole says wait behind it. */
	says: number;
}

/**
 * A session's rows that stand, the first held first, kept through a
 * reload. One order a session, whatever its rows are raised through:
 * a close by id raises its rows through wants of its own making
 * (extensions/quest-workflow/sessions/one-ring.ts), over the same
 * approval.
 */
interface Order {
	rows: Standing[];
	/** How many more a start has yet to raise behind those that stand. */
	coming: number;
	/** Each row by what its session lowers it by. */
	readonly by: WeakMap<() => void, Standing>;
}

function orderOf(session: SessionRef): Order {
	return sessionSlot<Order>("pi:held-rows-in-order", session, () => ({
		rows: [],
		coming: 0,
		by: new WeakMap(),
	}));
}

/** What a row says after its own words while `behind` rows wait behind it. */
function behindSaid(behind: number): string {
	return behind === 1
		? "1 more act this session holds waits behind this one, and follows as a row of its own once this one is answered."
		: `${behind} more acts this session holds wait behind this one, and each follows as a row of its own once this one is answered.`;
}

/** A row's `whole` as it is said with `behind` rows waiting behind it. */
function wholeWith(
	whole: string | undefined,
	behind: number,
): string | undefined {
	if (behind === 0) return whole;
	return whole === undefined
		? behindSaid(behind)
		: `${whole} ${behindSaid(behind)}`;
}

/** What the journal is told of a row whose count fell, to be counted by. */
function fellLine(was: number, now: number, session: SessionRef): string {
	let id = "unnamed";
	try {
		id = typeof session === "string" ? session : sessionKeyOf(session);
	} catch {
		// A context a reload replaced names no session: the fall is counted all the same.
	}
	return `held rows: the count behind a row fell from ${was} to ${now} in session ${id}, so a row the person put off returns for it, with no bell`;
}

/**
 * Have each row of `order` say how many wait behind it now, where
 * that moved: said in place, so it keeps its start and its count.
 * One that says fewer is told to `fell`.
 */
function recount(
	wants: Wants,
	order: Order,
	fell?: (was: number, now: number) => void,
): void {
	order.rows.forEach((row, at) => {
		const behind = order.rows.length - 1 - at + order.coming;
		if (behind === row.says) return;
		const was = row.says;
		row.says = behind;
		const stood = wants.resay?.(
			row.inner,
			row.said,
			wholeWith(row.whole, behind),
		);
		if (stood && behind < was) fell?.(was, behind);
	});
}

/**
 * `wants` as the rows of `session` are raised on them: a row raised
 * while another stands goes behind the last of them, each row ahead
 * of it says one more waits, and what lowers it has those ahead say
 * one fewer, a moment on. Wants from before a raising could wait
 * behind another raise it over the rest, as they did: such a row is
 * kept in no order and counted by none.
 */
export function rowsInOrder(
	wants: Wants,
	session: SessionRef,
): Pick<Wants, "raise" | "namedAs"> {
	const order = orderOf(session);
	return {
		raise(kind, said, now, ask, asked, held, answer, more) {
			// A row whose want ended whole, or whose wants went with their
			// process, stands no more.
			order.rows = order.rows.filter(
				(row) => wants.namedAs?.(row.inner) !== undefined,
			);
			const last = order.rows.at(-1);
			order.coming = Math.max(0, order.coming - 1);
			const inner = wants.raise(
				kind,
				said,
				now,
				ask,
				wholeWith(asked, order.coming),
				held,
				answer,
				last === undefined ? more : { ...more, behind: last.inner },
			);
			if (last !== undefined && wants.saidNow?.(inner) !== false) return inner;
			const row: Standing = { inner, said, whole: asked, says: order.coming };
			order.rows.push(row);
			recount(wants, order);
			const lower = () => {
				const at = order.rows.indexOf(row);
				if (at >= 0) order.rows.splice(at, 1);
				inner();
				const fell = (was: number, to: number) =>
					sayInJournal(fellLine(was, to, session), journalCommand("info"));
				queueMicrotask(() => recount(wants, order, fell));
			};
			order.by.set(lower, row);
			return lower;
		},
		namedAs: (lower) => wants.namedAs?.(order.by.get(lower)?.inner ?? lower),
	};
}

/**
 * Say that a start of `session` is about to raise on `wants` each
 * row of `kept` that `held` says neither stands nor was left, so
 * each row raised says from its first word how many follow it.
 * Answers what the start calls once it has raised them: where one
 * couldn't be said, those raised then say the fewer that wait.
 */
export function rowsToCome(
	wants: Wants,
	session: SessionRef,
	kept: readonly KeptRow[],
	held: (key: string) => { lower?: unknown; left?: true } | undefined,
): () => void {
	const order = orderOf(session);
	order.coming = kept.filter((row) => {
		const has = held(row.key);
		return !row.left && has?.lower === undefined && has?.left !== true;
	}).length;
	return () => {
		order.coming = 0;
		recount(wants, order);
	};
}

/**
 * The count a row is said under again, or past, as `kept` says one,
 * and that it is raised `through` a start where `kept` says the
 * start its want was kept under.
 */
export function moreOf(
	kept: Pick<KeptRow, "raised" | "began"> & { readonly past?: number },
	through: boolean,
) {
	if (kept.past !== undefined) return { past: kept.past };
	if (kept.raised === undefined) return undefined;
	return through && kept.began !== undefined
		? { raised: kept.raised, through: true as const }
		: { raised: kept.raised };
}
