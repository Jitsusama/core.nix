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
	readonly asking?: { look: Look };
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
 * nothing of what it asks, and is left out.
 */
export function looksAsking(wants: Wants): Look[] {
	return raisedOn(wants).flatMap((one) => {
		const look = one.asking?.look;
		if (look === undefined) return [];
		const asks = (look.choices?.length ?? 0) > 0 || look.wants?.words === true;
		const stands = wants.relook?.(one.lower, (same) => same) ?? true;
		return asks && stands ? [look] : [];
	});
}
