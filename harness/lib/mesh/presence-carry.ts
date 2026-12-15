/**
 * What a presence says of its session's carries, as the session says
 * it and as a reader takes it: the steps its harness believes in a word
 * that a carry failed, and how a carry ordered of it stands.
 *
 * A node that orders a carry keeps the turn of the two machines until
 * it sees the session where it went, or gone and back where it was, or
 * an hour has passed. A session that refuses never leaves, so it is
 * never seen gone: on 15 December 2026 one that refused in writing
 * within a second held its two machines' turn for the hour. So a
 * session says in its presence, as it changes, that an order is in
 * hand, that its work is being carried, or that it refused and why,
 * and whoever ordered it reads the end from the session's own word.
 */

/** How a carry ordered of a session stands. */
export type CarryState = "waiting" | "carrying" | "refused";

/** A carry ordered of a session, as its presence says it. */
export interface CarrySaid {
	/** The machine it would go to, as its order names it. */
	readonly to: string;
	/**
	 * When it was ordered, as an ISO string: the end of the millisecond
	 * its steer was put in, as its refusal is stamped, else when the
	 * session took it.
	 */
	readonly at: string;
	/**
	 * `waiting` from its taking, while a run or a hold is waited on;
	 * `carrying` from when its work begins to be carried until the
	 * session closes; `refused` until the next order, a start or the end.
	 */
	readonly state: CarryState;
	/** When it came to stand so, as an ISO string. */
	readonly since: string;
	/** Why it was refused, in the refusal's words; with `refused` alone. */
	readonly why?: string;
}

/**
 * A carry as a presence says it, which every peer and node reads and
 * which crosses a link whole: its machine and its why on one line,
 * credentials out of sight, neither past MOST_CHARS, and a why only
 * where it was refused.
 */
export function carryToSay(carry: CarrySaid): CarrySaid {
	return carry;
}

/**
 * The carry a presence says is ordered of its session, held to its
 * shape, or no field where it says none or one out of shape: a state
 * no reader knows, or a time none can place, says nothing a reader
 * could act on.
 */
export function carrySaid(value: unknown): { carry?: CarrySaid } {
	return value === undefined ? {} : {};
}

/** How an ordered carry's standing is said as it changes. */
export interface CarrySaying {
	/**
	 * `order` stands as `state` from now. `put` is the end of the
	 * millisecond its steer was put in, where its name gave one.
	 */
	stands(
		order: { readonly to: string },
		put: Date | undefined,
		state: CarryState,
		why?: string,
	): void;
	/** No order stands: one said is taken back. */
	none(): void;
}

/**
 * Says through `say` how each order stands, as it changes. An order
 * keeps the time it was first said with, so its three states name one
 * order: `put`, unless that is later than now, which no node's steer
 * is, else the clock as it was first said. A `say` that throws stops
 * nothing: the carry or the refusal it goes with matters more.
 */
export function carrySaying(
	say: ((carry: CarrySaid | undefined) => void) | undefined,
	now: () => number,
): CarrySaying {
	const unsaid = () => void [say, now];
	return { stands: unsaid, none: unsaid };
}

/** The failed-carry steps a session's harness believes, where it names any. */
export function stepsToSay(steps: readonly string[] | undefined): {
	carryFailedSteps?: readonly string[];
} {
	return steps && steps.length > 0 ? { carryFailedSteps: steps } : {};
}

/** The most failed-carry steps a presence is read as naming. */
const MOST_STEPS = 16;

/**
 * The failed-carry steps a presence names: its strings, each a short
 * word of letters, digits and dashes, and no field where none is.
 */
export function stepsSaid(value: unknown): { carryFailedSteps?: string[] } {
	if (!Array.isArray(value)) return {};
	const steps = value
		.filter(
			(one): one is string =>
				typeof one === "string" && /^[a-z0-9-]{1,32}$/.test(one),
		)
		.slice(0, MOST_STEPS);
	return steps.length > 0 ? { carryFailedSteps: steps } : {};
}
