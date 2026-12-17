/**
 * The asks each want has said, by the id its answers name.
 *
 * An answer that names no raising could be one to any ask said under
 * its want's id, so where an id has said more than one nothing shows
 * which its writer read (`Wants.answer`, wants.ts). They are kept by
 * the id and not with the standing want: a want that ends and is said
 * again from its old start is known by its old id, and what that id
 * said before, the person may still be answering.
 *
 * Kept in memory alone, by the wants that count them: wants made anew,
 * as a session's are when its process starts, count from none.
 */

/** The asks said under each id, by the wants that say them. */
export interface AsksSaid {
	/** Count the ask raised as `raised` among those `id` has said. */
	said(id: string, raised: number): void;
	/** Whether `id` has said more than one ask. */
	several(id: string): boolean;
}

/** A count of the asks said under each id, begun at none. */
export function createAsksSaid(): AsksSaid {
	const byId = new Map<string, Set<number>>();
	return {
		said(id, raised) {
			byId.set(id, (byId.get(id) ?? new Set<number>()).add(raised));
		},
		several: (id) => (byId.get(id)?.size ?? 0) > 1,
	};
}
