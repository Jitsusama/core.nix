/**
 * What laying a head costs a running session's cache.
 */

/** What a restart did to the cache a running session's request reads. */
export interface LayCost {
	/** Why the provider writes again, the head's reasons first; none where it reads. */
	readonly reasons: readonly string[];
	/** What its next request leads with as its last did, for a lay that costs nothing. */
	readonly kept: string;
}

/** What the restart between two requests cost: nothing, read from neither yet. */
export function layCost(_before: unknown, _after: unknown): LayCost {
	return { reasons: [], kept: "" };
}

/** The cost as the one sentence a writer reads. */
export function sayLayCost(_cost: LayCost): string {
	return "";
}
