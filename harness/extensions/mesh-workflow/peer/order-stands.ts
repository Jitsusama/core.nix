/**
 * An ordered carry that stands through its refusal.
 *
 * A refused order is spent (../ordered-carry.ts): the session looks at
 * it no more, and whoever ordered it must ask again. A machine being
 * emptied asks each minute for as long as its program runs, and a
 * session that refused for a job out stayed behind once that gave up.
 *
 * An order that says how long it stands (`standsUntil`, which its node
 * writes and waits out) is kept where it is refused. It is looked at
 * again as each turn ends and at each tick of the looks' clock, by
 * asking only what holds the session, which writes and says nothing;
 * the first look that finds nothing takes the order up again, the
 * same order, so its done file is that carry's. Its node is told each
 * reason once: a refusal that says what one before it said is not
 * written again. It is let go at its time, by a later order, by a
 * carry that goes, and where who ordered it withdraws it for the
 * machine it named (`ordered-carry-withdrawn`), as its node does once
 * the machine it was emptying stays after all.
 *
 * Known wrongs: a withdrawal that comes while a look has taken the
 * order up again doesn't stop that carry; a carry that fails is tried
 * again at each look until its time; and what it says in its presence
 * stays as its last refusal left it.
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

/** An order taken back: the machine it named, and who ordered it. */
export interface OrderWithdrawn {
	readonly to: string;
	readonly by: string;
}

/** Ordered carries, one of which may stand through its refusal. */
export interface OrderStanding extends OrderedCarrying {
	/** Look again at an order kept, taking it up where nothing holds it. */
	look(): Promise<void>;
	/** Who ordered it took it back: one kept for that machine is let go. */
	withdrawn(off: OrderWithdrawn): void;
}

/** An order kept through its refusal. */
interface Kept {
	readonly ordered: OrderedCarry;
	/** When it stands until, in milliseconds. */
	readonly until: number;
	/** What puts it back for a seat that starts again first. */
	readonly back: ((ended: boolean) => void) | undefined;
	/** Each reason its node was told. */
	readonly told: Set<string>;
}

/** Ordered carries over `host`, none kept. */
export function createOrderStanding(host: OrderedCarryHost): OrderStanding {
	const now = host.now ?? Date.now;
	let kept: Kept | undefined;
	// The reasons the order in hand has told its node, and why it was
	// refused, if it was: a refusal is how its end is read, since an
	// order settles the same way carried, refused or left.
	let inHand: Set<string> | undefined;
	let refused: string | undefined;
	let looking = false;
	const inner = createOrderedCarrying({
		...host,
		refuse: async (why, at) => {
			refused = why;
			if (inHand?.has(why)) return;
			await host.refuse(why, at);
		},
	});

	const take = async (
		ordered: OrderedCarry,
		back: ((ended: boolean) => void) | undefined,
		told: Set<string>,
	) => {
		inHand = told;
		refused = undefined;
		try {
			await inner.order(ordered, back);
		} finally {
			inHand = undefined;
		}
		const why = refused;
		const until = ordered.standsUntil?.getTime();
		// Carried, leaving to start again, or left for a carry in hand:
		// nothing stands. Refused, it stands only by its own word.
		if (why === undefined || until === undefined || !(now() < until)) {
			kept = undefined;
			return;
		}
		told.add(why);
		kept = { ordered, until, back, told };
	};

	const look = async () => {
		const one = kept;
		if (one === undefined || looking) return;
		if (now() >= one.until) {
			kept = undefined;
			return;
		}
		looking = true;
		try {
			const held = await host.holds(host.idle(), one.ordered);
			// Let go, or replaced, while what holds it was read.
			if (held !== undefined || kept !== one) return;
			await take(one.ordered, one.back, one.told);
		} catch {
			// A stale context throws on every read: looked at again at the
			// next turn end or tick, and let go at its time.
		} finally {
			looking = false;
		}
	};

	return {
		async order(ordered, back) {
			// A later order replaces one kept, and stands by its own word.
			kept = undefined;
			await take(ordered, back, new Set());
		},
		started: () => inner.started(),
		turnEnded() {
			inner.turnEnded();
			void look();
		},
		neverLeft: () => inner.neverLeft(),
		look,
		withdrawn({ to, by }) {
			const one = kept;
			if (
				one === undefined ||
				one.ordered.to !== to ||
				one.ordered.by.toLowerCase() !== by.toLowerCase()
			) {
				return;
			}
			kept = undefined;
			const session = host.session();
			const { a } = wordsOf(one.ordered, session && sessionAddress(session));
			try {
				host.tell(
					`${opening(a)} was withdrawn, so this session stays here: it is looked at no more.`,
				);
			} catch {
				// The screen is gone; the order is let go all the same.
			}
		},
	};
}
