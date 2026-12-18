/**
 * What an idle session rests on, for whoever reads it for the peers
 * it names: the `Blocked:` or `Waiting:` line its last run ended
 * with, and the `Blocked:` that still stands for its person.
 *
 * A block stands through a reply to a peer that ends unmarked, or on
 * a `Waiting:` that says nothing of it
 * (extensions/away-workflow/block-stands.ts), so the last run of a
 * session that rests blocked need not say the block. Read from the
 * run alone, a session that answered one peer would wait no longer on
 * the peer its block names.
 */

import { restingLine } from "./ending.ts";
import { readKept } from "./kept-wants.ts";

/**
 * What the session `session` rests on, its last run having ended
 * saying `text`: that run's resting line and the line of the block
 * its file says stands, each on a line of its own, or nothing where
 * there is neither.
 */
export function restsOn(text: string, session: string): string | undefined {
	const line = restingLine(text);
	const block = readKept(session)?.find((kept) => kept.kind === "blocked");
	const both = [line, block?.said].filter((one) => one !== undefined);
	return both.length === 0 ? undefined : both.join("\n");
}
