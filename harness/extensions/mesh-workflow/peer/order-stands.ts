/**
 * An ordered carry that stands through its refusal.
 *
 * A refused order is spent (../ordered-carry.ts): the session looks at
 * it no more, and whoever ordered it must ask again. A machine being
 * emptied asks each minute for as long as its program runs, and a
 * session that refused for a job out stayed behind once that gave up.
 *
 * An order that says how long it stands (`standsUntil`, which its node
 * writes and waits out) is kept where it is refused, for the session
 * that refused it, and the session is told it stands. It is looked at
 * again at each tick of the looks' clock, by asking only what holds
 * the session, which writes and says nothing; the first look that
 * finds nothing takes the order up again, the same order, so its done
 * file is that carry's. Taken up and refused again, it rests a tick,
 * then two, then four, up to {@link MOST_RESTS}, since taking it up
 * may end a run. Its node is told the reasons a taking up meets: a
 * refusal that says what the one written before it said is not
 * written again.
 *
 * It is let go at its time, which is never later than
 * {@link ORDER_STANDS_MOST_MS} after its steer was put; by a later
 * order that is judged, not one turned down as it was taken or left
 * for a carry under way; by a carry that goes; and where who ordered
 * it withdraws it for the machine it named (`ordered-carry-withdrawn`,
 * put after the order), as its node does once the machine it was
 * emptying stays after all. A withdrawal counts for an order in hand
 * as for one at rest: refused after it, the order is not kept.
 *
 * Known wrongs: a withdrawal doesn't stop a carry already under way; a
 * look that begins before the order's time may carry after it, by as
 * long as a run is waited on; a refusal for what a look can't read, as
 * a harness too far behind its install, is said on screen at each
 * taking up; what its presence and its refusal's file say stays as the
 * last refusal written left them, though what holds it has changed;
 * and a refusal may lie beside the done file of the taking up that
 * went, where the done file is the later word.
 */

import { sessionAddress } from "../../../lib/mesh/address.ts";
import type { OrderedCarry } from "../../../lib/mesh/steer-who.ts";
import {
	createOrderedCarrying,
	type OrderedCarryHost,
	type OrderedCarrying,
	opening,
	wordsOf,
} from "../ordered-carry.ts";

/**
 * The longest an order stands past the putting of its steer, whatever
 * time it names: twice the thirty minutes one emptying of a machine
 * asks for. A steer says whom it claims, never who wrote it, so a time
 * years off must not keep a carry waiting for as long as the pi runs.
 */
export const ORDER_STANDS_MOST_MS = 60 * 60_000;

/** The most ticks an order rests between two takings up. */
const MOST_RESTS = 8;

/** An order taken back: the machine it named, who ordered it, and when. */
export interface OrderWithdrawn {
	readonly to: string;
	readonly by: string;
	/** When its steer was put: it takes back no order put after it. */
	readonly put?: Date;
}

/** An order that stands now: where it carries to, for whom, until when. */
export interface OrderStands {
	readonly to: string;
	readonly by: string;
	/** The session asked it of itself, as its inbox marked it. */
	readonly itself?: true;
	readonly until: Date;
}

/** Ordered carries, one of which may stand through its refusal. */
export interface OrderStanding extends OrderedCarrying {
	/** The order kept for this session now, if one stands. */
	stands(): OrderStands | undefined;
	/** Look again at an order kept, taking it up where nothing holds it. */
	look(): Promise<void>;
	/** Who ordered it took it back: one kept or in hand is let go. */
	withdrawn(off: OrderWithdrawn): void;
}

/** The last reason an order's node was told, shared by its takings up. */
interface Told {
	last?: string;
}

/** One taking up of an order, from its first look to its end. */
interface Take {
	readonly ordered: OrderedCarry;
	readonly told: Told;
	/** Why it was refused, if it was. */
	refused?: string;
	/** Its carry went. */
	went?: true;
	/** Who ordered it took it back meanwhile. */
	withdrawn?: true;
}

/** An order kept through its refusal. */
interface Kept {
	readonly ordered: OrderedCarry;
	/** When it stands until, in milliseconds. */
	readonly until: number;
	/** The session that refused it: another's is not carried by it. */
	readonly session: string | undefined;
	/** What puts it back for a seat that starts again first. */
	readonly back: ((ended: boolean) => void) | undefined;
	readonly told: Told;
	/** How often it was taken up again and refused. */
	readonly retaken: number;
	/** The ticks it rests before it is looked at again. */
	rests: number;
}

/** Ordered carries over `host`, none kept. */
export function createOrderStanding(host: OrderedCarryHost): OrderStanding {
	const now = host.now ?? Date.now;
	let kept: Kept | undefined;
	const inHand = new Set<Take>();
	// The taking up whose holds were read last. A refusal is its own: the
	// ordering reads an order's holds before anything refuses it, and
	// reads no other order's until that refusal has begun.
	let judging: Take | undefined;
	// Each taking up's place in the order they began, and the latest
	// judged: one judged earlier and written later replaces nothing.
	let begun = 0;
	let judged = 0;
	let looking = false;
	// By the order itself, which the ordering hands its host as it took it.
	const takeOf = (ordered: object) =>
		[...inHand].find((one) => one.ordered === ordered);
	const inner = createOrderedCarrying({
		...host,
		holds: (ended, ordered) => {
			judging = takeOf(ordered) ?? judging;
			return host.holds(ended, ordered);
		},
		carry: async (ordered, notBefore, atRest) => {
			await host.carry(ordered, notBefore, atRest);
			const one = takeOf(ordered);
			if (one) one.went = true;
		},
		refuse: async (why, at) => {
			const one = judging;
			if (one === undefined) return host.refuse(why, at);
			one.refused = why;
			if (one.told.last === why) return;
			// Told once it is written: one that fails is written next time.
			await host.refuse(why, at);
			one.told.last = why;
		},
	});

	const say = (ordered: OrderedCarry, rest: string) => {
		const session = host.session();
		const { a } = wordsOf(ordered, session && sessionAddress(session));
		try {
			host.tell(`${opening(a)} ${rest}`);
		} catch {
			// The screen is gone; the order is kept or let go all the same.
		}
	};

	/** When `ordered` stands until, held to the most one may. */
	const untilOf = (ordered: OrderedCarry) => {
		const named = ordered.standsUntil?.getTime();
		if (named === undefined) return undefined;
		// A name can date a steer ahead of now, which no node's is.
		const put = Math.min(ordered.put?.getTime() ?? now(), now());
		return Math.min(named, put + ORDER_STANDS_MOST_MS);
	};

	const take = async (
		ordered: OrderedCarry,
		back: ((ended: boolean) => void) | undefined,
		was: Pick<Kept, "until" | "told" | "retaken"> | undefined,
	) => {
		begun += 1;
		const mine = begun;
		const one: Take = { ordered, told: was?.told ?? {} };
		inHand.add(one);
		try {
			await inner.order(ordered, back);
		} finally {
			inHand.delete(one);
			if (judging === one) judging = undefined;
		}
		if (one.went) {
			if (kept?.ordered === ordered) kept = undefined;
			return;
		}
		// Left unanswered, as one turned down as it was taken is, or one
		// that came while a carry was under way: it replaces nothing.
		if (one.refused === undefined || mine < judged) return;
		judged = mine;
		const until = one.withdrawn ? undefined : (was?.until ?? untilOf(ordered));
		if (until === undefined || !(now() < until)) {
			kept = undefined;
			return;
		}
		const retaken = was === undefined ? 0 : was.retaken + 1;
		kept = {
			ordered,
			until,
			session: host.session(),
			back,
			told: one.told,
			retaken,
			rests: retaken === 0 ? 0 : Math.min(2 ** (retaken - 1), MOST_RESTS),
		};
		if (was === undefined) {
			say(
				ordered,
				"stands through this refusal: this session is looked at again and goes once nothing holds it, unless who ordered it withdraws it.",
			);
		}
	};

	/** Whether `one` stands no longer, letting it go where it doesn't. */
	const lapsed = (one: Kept) => {
		if (kept !== one) return true;
		// Another session begun in this pi is not carried on this one's.
		if (host.session() !== one.session) {
			kept = undefined;
			return true;
		}
		if (now() < one.until) return false;
		kept = undefined;
		say(
			one.ordered,
			"stands no longer, so this session stays here: it is looked at no more.",
		);
		return true;
	};

	const look = async () => {
		const one = kept;
		if (one === undefined || looking || lapsed(one)) return;
		if (one.rests > 0) {
			one.rests -= 1;
			return;
		}
		looking = true;
		try {
			const held = await host.holds(host.idle(), one.ordered);
			// Held still; or let go, replaced or out of time while that
			// was read.
			if (held !== undefined || lapsed(one)) return;
			await take(one.ordered, one.back, one);
		} catch {
			// A stale context throws on every read: looked at again at the
			// next tick, and let go at its time.
		} finally {
			looking = false;
		}
	};

	return {
		order: (ordered, back) => take(ordered, back, undefined),
		started: () => inner.started(),
		turnEnded: () => inner.turnEnded(),
		settled: () => inner.settled(),
		neverLeft: () => inner.neverLeft(),
		stands() {
			const one = kept;
			if (one === undefined || host.session() !== one.session) return undefined;
			if (!(now() < one.until)) return undefined;
			const { to, by, itself } = one.ordered;
			const whose = itself ? { by, itself } : { by };
			return { to, ...whose, until: new Date(one.until) };
		},
		look,
		withdrawn(off) {
			const its = ({ to, by, put }: OrderedCarry) =>
				to === off.to &&
				by === off.by &&
				!(put !== undefined && off.put !== undefined && off.put < put);
			const taken = [...inHand].filter((one) => its(one.ordered));
			for (const one of taken) one.withdrawn = true;
			const rested = kept !== undefined && its(kept.ordered) ? kept : undefined;
			if (rested) kept = undefined;
			const [hand] = taken;
			if (hand) {
				say(
					hand.ordered,
					"was withdrawn as this session took it up: a carry under way goes on, and one refused is looked at no more.",
				);
			} else if (rested) {
				say(
					rested.ordered,
					"was withdrawn, so this session stays here: it is looked at no more.",
				);
			}
		},
	};
}
