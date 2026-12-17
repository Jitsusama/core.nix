/**
 * What a presence says of its session's carries, as the session says
 * it and as a reader takes it: the failed-carry steps its harness
 * believes, what its carry leaves where it lies, and how a carry
 * ordered of it stands.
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

import { isRecord } from "../internal/record.ts";
import { scrubSecrets } from "../internal/secrets/secrets.ts";
import { cutWhole, oneLine } from "./one-line.ts";

/** How a carry ordered of a session stands. */
export type CarryState = "waiting" | "carrying" | "refused";

/** A carry ordered of a session, as its presence says it. */
export interface CarrySaid {
	/** The machine it would go to, as its order names it. */
	readonly to: string;
	/**
	 * When it was ordered, as an ISO string: the end of the millisecond
	 * its steer was put in, else when the session took it. One process
	 * says an order under one time; a session that starts again first
	 * takes the order anew, under the time it was put back. A reader
	 * tells a refusal from the one before it by `since`, when it was
	 * said, never by its words.
	 */
	readonly at: string;
	/**
	 * `waiting` from its taking, while a run or a hold is waited on;
	 * `carrying` from when its work begins to be carried until the
	 * session closes, or its carry is refused or found never to have
	 * left; `refused` until the next order taken, a start or the end.
	 */
	readonly state: CarryState;
	/** When it came to stand so, as an ISO string. */
	readonly since: string;
	/** Why it was refused, in the refusal's words; with `refused` alone. */
	readonly why?: string;
}

/**
 * The most characters of a machine's name or a refusal a presence
 * says, and the most a reader takes of either.
 */
const MOST_CHARS = 400;

const STATES: readonly unknown[] = ["waiting", "carrying", "refused"];

/** `text` on one line, MOST_CHARS at most. */
function short(text: string): string {
	return cutWhole(oneLine(text), MOST_CHARS);
}

/**
 * `text` on one line, its credentials out of sight, MOST_CHARS at most:
 * a carry's words as they are said wherever they are kept or cross.
 */
export function carryWords(text: string): string {
	return short(scrubSecrets(text).text);
}

/**
 * A carry as a presence says it, which every peer and node reads and
 * which crosses a link whole: its machine and its why on one line,
 * credentials out of sight, neither past MOST_CHARS, and a why only
 * where it was refused.
 */
export function carryToSay(carry: CarrySaid): CarrySaid {
	const { to, at, state, since, why } = carry;
	return {
		to: carryWords(to),
		at,
		state,
		since,
		...(state === "refused" && why !== undefined
			? { why: carryWords(why) }
			: {}),
	};
}

/** Whether `time` is a time as `toISOString` writes one. */
function readsAsTime(time: unknown): time is string {
	if (typeof time !== "string") return false;
	const at = new Date(time);
	return Number.isFinite(at.getTime()) && at.toISOString() === time;
}

/**
 * The carry a presence says is ordered of its session, held to its
 * shape, or no field where it says none or one out of shape: a state
 * no reader knows, or a time none can place, says nothing a reader
 * could act on. Its machine and its why are cut as their writer cuts
 * them: a presence written by another hand is read at no other length.
 */
export function carrySaid(value: unknown): { carry?: CarrySaid } {
	if (!isRecord(value)) return {};
	const { to, at, state, since, why } = value;
	if (typeof to !== "string" || !STATES.includes(state)) return {};
	if (!readsAsTime(at) || !readsAsTime(since)) return {};
	// On one line before it is asked whether it names a machine.
	const machine = short(to);
	if (machine === "") return {};
	return {
		carry: {
			to: machine,
			at,
			state: state as CarryState,
			since,
			...(state === "refused" && typeof why === "string"
				? { why: short(why) }
				: {}),
		},
	};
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
 * keeps the time it was first said with while one process holds it,
 * so its states there name one order: `put`, unless that is later
 * than now, which no node's steer is, else the clock as it was first
 * said. A `say` that throws stops nothing: the carry or the refusal
 * it goes with matters more.
 */
export function carrySaying(
	say: ((carry: CarrySaid | undefined) => void) | undefined,
	now: () => number,
): CarrySaying {
	const ordered = new WeakMap<object, string>();
	const tell = (carry: CarrySaid | undefined) => {
		try {
			say?.(carry);
		} catch {
			// A presence that can't be written leaves the order as it goes.
		}
	};
	return {
		stands(order, put, state, why) {
			const at = now();
			const since = new Date(at).toISOString();
			const first =
				ordered.get(order) ??
				(put !== undefined && put.getTime() <= at + 1
					? put.toISOString()
					: since);
			ordered.set(order, first);
			tell({
				to: order.to,
				at: first,
				state,
				since,
				...(why === undefined ? {} : { why }),
			});
		},
		none: () => tell(undefined),
	};
}

/** The failed-carry steps a session's harness believes, where it names any. */
export function stepsToSay(steps: readonly string[] | undefined): {
	carryFailedSteps?: readonly string[];
} {
	return steps && steps.length > 0 ? { carryFailedSteps: steps } : {};
}

/** What a session's carry leaves where it lies, where its harness names anything. */
export function leavesToSay(leaves: readonly string[] | undefined): {
	carryLeaves?: readonly string[];
} {
	return leaves && leaves.length > 0 ? { carryLeaves: leaves } : {};
}

/** The most words a presence is read as naming in one list. */
const MOST_WORDS = 16;

/**
 * The words `value` lists: its strings, each a short word of letters,
 * digits and dashes, so many at the most; none where it is no list.
 */
function wordsOf(value: unknown): string[] {
	if (!Array.isArray(value)) return [];
	return value
		.filter(
			(one): one is string =>
				typeof one === "string" && /^[a-z0-9-]{1,32}$/.test(one),
		)
		.slice(0, MOST_WORDS);
}

/** The failed-carry steps a presence names, and no field where none is. */
export function stepsSaid(value: unknown): { carryFailedSteps?: string[] } {
	const steps = wordsOf(value);
	return steps.length > 0 ? { carryFailedSteps: steps } : {};
}

/** What a presence says its session's carry leaves, and no field where it names nothing. */
export function leavesSaid(value: unknown): { carryLeaves?: string[] } {
	const leaves = wordsOf(value);
	return leaves.length > 0 ? { carryLeaves: leaves } : {};
}
