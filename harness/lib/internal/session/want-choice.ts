/**
 * One answer an ask offers: its shape, its read from outside and its
 * saying on the bus.
 *
 * It lives here, apart from wants.ts, so that a field a choice gains
 * (what a press on it bids of a change) adds nothing to a file
 * already long.
 */

import { type ChoiceBid, choiceBidFrom } from "../../mesh/biddings.ts";

/** One answer an ask offers. */
export interface WantChoice {
	readonly value: string;
	readonly label: string;
	readonly description?: string;
	/**
	 * What the person's press on it asks their node to keep, on a look
	 * the harness laid for a review it holds (lib/mesh/looks/choice.ts).
	 */
	readonly bid?: ChoiceBid;
}

/**
 * One choice read from outside, or nothing when it is not one. A bid
 * that is not well made is dropped and the choice kept, so a press on
 * it bids nothing.
 */
export function choiceFrom(one: unknown): WantChoice | undefined {
	if (typeof one !== "object" || one === null) return undefined;
	const {
		value,
		label,
		description,
		bid: bidden,
	} = one as Record<string, unknown>;
	if (typeof value !== "string" || typeof label !== "string") {
		return undefined;
	}
	const bid = choiceBidFrom(bidden);
	return {
		value,
		label,
		...(typeof description === "string" ? { description } : {}),
		...(bid ? { bid } : {}),
	};
}

/**
 * The choice a want offers for `one` a look offers: its label as the
 * value picked, what follows it as its description, and what a press
 * on it bids where the look says so.
 */
export function choiceOfLook(one: {
	readonly label: string;
	readonly follows?: string;
	readonly bid?: ChoiceBid;
}): WantChoice {
	return {
		value: one.label,
		label: one.label,
		...(one.follows ? { description: one.follows } : {}),
		...(one.bid ? { bid: one.bid } : {}),
	};
}

/** One choice as said on the bus: its own fields and nothing beside. */
export function choiceSaid(one: WantChoice): WantChoice {
	return {
		value: one.value,
		label: one.label,
		...(one.description === undefined ? {} : { description: one.description }),
		...(one.bid === undefined ? {} : { bid: one.bid }),
	};
}
