/**
 * One answer a look offers, and how a pointing's labels become the
 * choices its file keeps.
 *
 * A choice's shape lives here, apart from looks.ts, so that a field a
 * choice gains (what a press on it bids of a change) adds nothing to
 * a file already long.
 */

import type { ChoiceBid } from "../biddings.ts";

/** One answer a look offers, as the launcher shows it and steers it back. */
export interface LookChoice {
	readonly value: string;
	readonly label: string;
	/** What follows once he picks it, in a sentence. */
	readonly follows?: string;
	/**
	 * What his press on it asks his node to keep, on a row the harness
	 * laid for a review it holds: the launcher asks it before it steers
	 * the pick back. No session's own look says one.
	 */
	readonly bid?: ChoiceBid;
}

/**
 * What a press on each choice bids of a change, in the order of the
 * choices, where the harness lays the look itself.
 */
export type ChoiceBids = readonly (ChoiceBid | undefined)[];

/** What a pointing says of the answers it offers, each list in step. */
interface ChoicesSaid {
	readonly choices?: readonly string[];
	readonly follows?: readonly string[];
	readonly bids?: ChoiceBids;
}

/**
 * The choices a look's file keeps for what a pointing offers: each
 * label as its own value, with what follows it and what a press on it
 * bids where the pointing says either.
 */
export function choicesKept(said: ChoicesSaid): LookChoice[] {
	return (said.choices ?? []).map((one, at) => {
		const follows = said.follows?.[at]?.trim();
		const bid = said.bids?.[at];
		return {
			value: one.trim(),
			label: one.trim(),
			...(follows ? { follows } : {}),
			...(bid ? { bid } : {}),
		};
	});
}
