/**
 * An ordered carry waiting on a run goes on as that run settles, never
 * at its next look: a session that asked its own carry as the last act
 * of a turn began packing 613 ms after it asked on 18 December, 500 of
 * them a look not yet due. The look stays, for a settle nothing said.
 */

import { describe, expect, it } from "vitest";
import {
	createOrderedCarrying,
	type OrderedCarryHost,
} from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { createOrderStanding } from "../../../extensions/mesh-workflow/peer/order-stands.ts";

const ORDER = {
	to: "tern",
	why: "its camera work needs the Mac",
	by: "WCJQSG",
	itself: true as const,
};

/**
 * A running session whose looks come only when `look` is called, its
 * orders taken by `made`: the carrying itself, or the one a session
 * holds, which keeps an order that stands (peer/order-stands.ts).
 */
function running(
	made: typeof createOrderedCarrying = createOrderedCarrying,
	over: Partial<OrderedCarryHost> = {},
) {
	const did: string[] = [];
	const refused: string[] = [];
	const looks: (() => void)[] = [];
	const at = { idle: false };
	const ordering = made({
		session: () => "s-ordered",
		idle: () => at.idle,
		abort: () => did.push("abort"),
		holds: async () => undefined,
		hold: () => ({ release: () => undefined, carried: () => undefined }),
		carry: async ({ to }) => {
			did.push(`carry to ${to}`);
		},
		refuse: async (why) => {
			refused.push(why);
		},
		tell: () => undefined,
		close: (_by, _failed, closed) => {
			did.push("close");
			closed();
		},
		carryOn: () => undefined,
		stopping: () => [],
		note: () => undefined,
		waitMs: 10_000,
		lookMs: 1_000,
		now: () => 0,
		sleep: () => new Promise<void>((done) => looks.push(done)),
		...over,
	});
	return {
		ordering,
		did,
		refused,
		at,
		/** How many looks wait their time. */
		waiting: () => looks.length,
		/** The time of the look that waits comes. */
		look: () => looks.shift()?.(),
	};
}

/** Lets what is already due run, a look's time aside. */
const settle = () => new Promise<void>((done) => setImmediate(done));

describe("an ordered carry waiting on a run", () => {
	it("carries as the run settles, before its next look is due", async () => {
		const one = running();
		const ordering = one.ordering.order(ORDER);
		await settle();
		expect(one.waiting(), "it waits on a look").toBe(1);

		one.ordering.turnEnded();
		one.at.idle = true;
		one.ordering.settled();
		await ordering;

		expect(one.did).toEqual(["abort", "carry to tern", "close"]);
		expect(one.refused).toEqual([]);
	});

	it("waits on where a settle is said and the session still runs", async () => {
		const one = running();
		const ordering = one.ordering.order(ORDER);
		await settle();

		one.ordering.settled();
		await settle();
		expect(one.did, "nothing is carried from under a run").toEqual([]);
		// A second look begun here would come later than the first was due.
		expect(one.waiting(), "it waits on the look it had").toBe(1);

		one.at.idle = true;
		one.ordering.settled();
		await ordering;
		expect(one.did).toEqual(["carry to tern", "close"]);
	});

	it("carries at its look where no settle is said", async () => {
		const one = running();
		const ordering = one.ordering.order(ORDER);
		await settle();

		one.at.idle = true;
		one.look();
		await ordering;

		expect(one.did).toEqual(["carry to tern", "close"]);
	});

	it("takes a settle said with no order waiting as nothing", async () => {
		const one = running();

		one.ordering.settled();
		const ordering = one.ordering.order(ORDER);
		await settle();

		expect(one.waiting(), "an earlier settle passes no later look").toBe(1);
		one.at.idle = true;
		one.look();
		await ordering;
		expect(one.did).toEqual(["carry to tern", "close"]);
	});

	// A session holds the carrying that keeps an order which stands,
	// and its settle is said to that one.
	it("is woken through the carrying a session holds", async () => {
		const one = running((host) =>
			createOrderStanding({ ...host, kept: () => undefined }),
		);
		const ordering = one.ordering.order(ORDER);
		await settle();
		expect(one.waiting(), "it waits on a look").toBe(1);

		one.at.idle = true;
		one.ordering.settled();
		await ordering;

		expect(one.did).toEqual(["carry to tern", "close"]);
	});
});
