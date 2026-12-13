/**
 * What a wait for word (mesh_sense) had read, as a move writes it down
 * and as it is read back: none of it is trusted, since another version
 * or a spoiled file may have written it.
 */

import { isSenseId } from "../../../lib/mesh/sense.ts";

/** How each record the cell has read stood then, by its want's id. */
export type Seen = Record<string, string>;

/** The most wants a carried wait's record of what was read may name. */
const SEEN_MOST = 64;

/** The senses a carried wait says were its conversation's own, if it says. */
export function ownIn(value: unknown): ReadonlySet<string> | undefined {
	if (!Array.isArray(value)) return undefined;
	const own = value
		.slice(0, SEEN_MOST)
		.filter((id): id is string => typeof id === "string" && isSenseId(id));
	// A wait is begun only on a sense of its conversation's, so a list
	// naming none readable is a spoiled one: every record is told, rather
	// than a wait that could tell of nothing.
	return own.length > 0 ? new Set(own) : undefined;
}

/** What a carried wait says was read, each entry a want's id and a mark. */
export function seenIn(value: unknown): Seen {
	if (typeof value !== "object" || value === null) return {};
	const seen: Seen = {};
	for (const [id, mark] of Object.entries(value).slice(0, SEEN_MOST)) {
		if (isSenseId(id) && typeof mark === "string") seen[id] = mark;
	}
	return seen;
}
