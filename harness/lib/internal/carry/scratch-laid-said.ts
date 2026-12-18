/**
 * What an arrival says on its own streams of the scratch it laid
 * (scratch-laid.ts), which end with the hold that ran it.
 */

import type { ScratchLaid } from "./scratch-laid.ts";

/**
 * What an arrival says on its own streams of `laid`, or nothing where
 * the archive was laid and nothing stayed. One that wasn't laid whole
 * ends on where the rest is: on `from`, the machine that carried it,
 * while that machine stands, or in the parts that stay here.
 */
export function laidSaid(laid: ScratchLaid, from: string): string | undefined {
	if (laid.laid && laid.stayed.length === 0) return undefined;
	const named = laid.stayed.map(({ path, why }) => `${path} (${why})`);
	const more = laid.more === undefined ? "" : `, and ${laid.more} more`;
	const stayed = `${named.join("; ")}${more}`;
	if (laid.laid) {
		return `its hypha's scratch was laid but for these, which stay as they stand here: ${stayed}`;
	}
	const rest = laid.partsHere
		? "is in the parts that stay here, and an arrival of it asked again lays on from them"
		: `is on ${from} while that machine stands`;
	return `its hypha's scratch wasn't laid whole: ${stayed}; what wasn't laid ${rest}`;
}
