/**
 * The looks a session has standing as wants, on a machine whose look
 * list no launcher reads (extensions/mesh-workflow/look-want.ts raises
 * them). Kept here so what judges a run's end reads them too: a look
 * the person can answer is an ask already, and the line a run ends on
 * must not say it a second time.
 */

import { sessionCell } from "../../core/session/index.ts";
import type { Wants } from "../../internal/session/wants.ts";
import type { Look } from "./looks.ts";

/** A look raised as a want: what it opens, its thread, and its lowering. */
export interface Raised {
	readonly kind: string;
	readonly target: string;
	readonly thread?: string;
	/** Its title, where the load that raised it kept one. */
	readonly title?: string;
	/** The showing of the look the want was raised for, where it has one. */
	readonly showing?: number;
	/**
	 * What it offers the person to answer with, and the look its answer
	 * is told of, the newest said on this raising. A list kept through a
	 * reload from a copy of before 14 December says neither.
	 */
	readonly offer?: string;
	/**
	 * `at` is when the look was last said on this raising, by this
	 * machine's clock and never by the look's own record, which any
	 * session may have written: none where it was raised again for a
	 * look whose record dates it later than now.
	 */
	readonly asking?: { look: Look; at?: number };
	readonly lower: () => void;
}

/** A look standing as a want that asks the person something back. */
export interface Asking {
	readonly look: Look;
	/** When it was last said on its raising, where that is known. */
	readonly at?: number;
	/** What lowers its raising, which names it. */
	readonly lower: () => void;
}

/** The session cell keeping the looks each session's wants hold. */
const RAISED = "agentic-harness.mesh-look-wants";

/**
 * The looks raised on `wants`, kept in the session's cell rather than
 * the module, so a reload still lowers what an earlier load raised, and
 * by the wants they stand on, so no session lowers another's (council
 * 000035, D).
 */
export function raisedOn(wants: Wants): Raised[] {
	const cell = sessionCell<WeakMap<Wants, Raised[]>>(RAISED);
	const byWants = cell.get() ?? new WeakMap<Wants, Raised[]>();
	cell.set(byWants);
	const there = byWants.get(wants);
	if (there) return there;
	const made: Raised[] = [];
	byWants.set(wants, made);
	return made;
}

/**
 * The looks standing on `wants` that ask the person something back,
 * by a choice or his own words, each as it was last laid. One whose
 * want ended whole, as his answer to a gate ends its kind, stands no
 * more; one kept by a copy from before a raising kept its look says
 * nothing of what it asks, and is left out, as is every one where the
 * wants can't say what stands: a look taken wrongly as the ask would
 * leave a line unsaid.
 */
export function looksAsking(wants: Wants): Asking[] {
	return raisedOn(wants).flatMap((one) => {
		const { asking, lower } = one;
		if (asking === undefined) return [];
		const { look, at } = asking;
		const asks = (look.choices?.length ?? 0) > 0 || look.wants?.words === true;
		const stands = wants.relook?.(lower, (same) => same) ?? false;
		return asks && stands
			? [{ look, lower, ...(at === undefined ? {} : { at }) }]
			: [];
	});
}

/** What hears of a look's want lowered, by what lowered it. */
type Left = (lower: () => void) => void;

/** The session cell keeping what each session's wants tell of a look gone. */
const LEFT = "agentic-harness.mesh-look-left";

/**
 * Have `heard` told each look on `wants` whose want is lowered other
 * than by the person's answer: its time, its change merging, the
 * session taking it back or laying another in its place. A line that
 * rode the look (extensions/away-workflow/here.ts) would else be asked
 * by nothing. The newest to ask is the one told, so a reload's load
 * takes the place of the one before.
 */
export function onLookLeft(wants: Wants, heard: Left): void {
	const cell = sessionCell<WeakMap<Wants, Left>>(LEFT);
	const byWants = cell.get() ?? new WeakMap<Wants, Left>();
	cell.set(byWants);
	byWants.set(wants, heard);
}

/** Tell whoever asked that the look `lower` lowered left unanswered. */
export function lookLeft(wants: Wants, lower: () => void): void {
	sessionCell<WeakMap<Wants, Left>>(LEFT).get()?.get(wants)?.(lower);
}
