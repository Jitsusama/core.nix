/**
 * What a report says of the rows a shedding took (the library's
 * shed.ts), so that an answer over calls or turns never reads as
 * reaching further back than the ledger now does.
 */

import type { ShedMarks } from "../../lib/core/observability/ledger/index.ts";

/** The day a mark falls on, as a query would compare it. */
const dayOf = (mark: string): string => mark.slice(0, 10);

/**
 * The sentence for a report over `of`: nothing where no shedding has
 * taken any, since the ledger then holds every row it was given.
 */
export function shedSaid(
	marks: ShedMarks,
	of: "calls" | "turns",
): string | undefined {
	if (of === "calls") {
		return marks.calls === undefined
			? undefined
			: `Calls before ${dayOf(marks.calls)} were shed from the ledger, so this covers the calls since; the table calls_shed keeps how many of each tool each day held.`;
	}
	return marks.turns === undefined
		? undefined
		: `Turns before ${dayOf(marks.turns)} stand rolled, a row a day, session, model and kind with their tokens and cost summed: every total holds them, and nothing older says a turn by itself.`;
}

/** `view` with the sentence for `of` under it, where there is one. */
export function withShed(
	view: string,
	marks: ShedMarks,
	of: "calls" | "turns",
): string {
	const said = shedSaid(marks, of);
	return said === undefined ? view : `${view}\n\n${said}`;
}
