/**
 * An order that says how long it stands is not spent by a refusal: the
 * session keeps it, looks again at each tick of its clock, and carries
 * at the first look that finds nothing holding it.
 *
 * On 17 December 2026 a machine being emptied ordered its sessions
 * away; one refused for a job out, and its order was spent. It was
 * asked again each minute for as long as its machine's program ran,
 * and stayed once that gave up, on a machine that was leaving.
 */

import { describe, expect, it } from "vitest";
import type { OrderedCarryHost } from "../../../extensions/mesh-workflow/ordered-carry.ts";
import {
	createOrderStanding,
	ORDER_STANDS_MOST_MS,
} from "../../../extensions/mesh-workflow/peer/order-stands.ts";
import type { RefusalKept } from "../../../extensions/mesh-workflow/peer/refusal-kept.ts";
import { GOING } from "./support/ordering.ts";

const NOW = Date.parse("2026-12-17T07:12:00.000Z");
const UNTIL = new Date("2026-12-17T07:42:00.000Z");
const STANDS = { ...GOING, by: "node@kestrel", standsUntil: UNTIL };
const LEASE = "it holds a lease on the build queue";
const FULL = "its work couldn't be carried: the store is full";
const OPENS = "A carry to skiff that the mycelium node on kestrel chose";

/** An idle session whose hold, clock and id a test moves. */
function session(over: Partial<OrderedCarryHost> = {}) {
	const did: string[] = [];
	const refused: string[] = [];
	const told: string[] = [];
	const logged: RefusalKept[] = [];
	const at = {
		now: NOW,
		holds: LEASE as string | undefined,
		session: "s-ordered",
	};
	const ordering = createOrderStanding({
		session: () => at.session,
		idle: () => true,
		abort: () => did.push("abort"),
		holds: async () => at.holds,
		hold: () => ({ release: () => undefined, carried: () => undefined }),
		carry: async ({ to }) => {
			did.push(`carry to ${to}`);
		},
		refuse: async (why) => {
			refused.push(why);
		},
		tell: (text) => told.push(text),
		close: (by) => did.push(`close: ${by}`),
		carryOn: () => undefined,
		stopping: () => [],
		note: () => undefined,
		kept: (refusal) => {
			logged.push(refusal);
		},
		now: () => at.now,
		...over,
	});
	return { ordering, did, refused, told, logged, at };
}

/** A promise a test settles when it says. */
function held<T>() {
	let settle: (value: T) => void = () => undefined;
	const promise = new Promise<T>((done) => {
		settle = done;
	});
	return { promise, settle };
}

/** A session whose carry fails with a full store until a test mends it. */
function failing() {
	const store = { full: true, tried: 0 };
	const one = session({
		carry: async ({ to }) => {
			store.tried += 1;
			if (store.full) throw new Error("the store is full.");
			one.did.push(`carry to ${to}`);
		},
	});
	return { ...one, store };
}

describe("an order that stands, once refused", () => {
	it("carries at the first look that finds nothing holding it", async () => {
		const one = session();
		await one.ordering.order(STANDS);
		expect(one.refused, "refused first").toEqual([LEASE]);
		expect(one.did).toEqual([]);

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([
			"carry to skiff",
			expect.stringContaining("close:"),
		]);
	});

	it("is said to stand as it is first kept", async () => {
		const one = session();
		expect(one.ordering.stands(), "none before it").toBeUndefined();
		await one.ordering.order(STANDS);

		expect(one.ordering.stands()).toEqual({
			to: "skiff",
			by: "node@kestrel",
			until: UNTIL,
		});
		expect(one.told.at(-1)).toBe(
			`${OPENS} stands through this refusal: this session is looked at again and goes once nothing holds it, unless who ordered it withdraws it.`,
		);
	});

	it("is taken up by no turn's end, only by a look", async () => {
		const one = session();
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		one.ordering.turnEnded();
		// Nothing a turn's end begins is left to settle after these.
		await Promise.resolve();
		await Promise.resolve();

		expect(one.did).toEqual([]);
	});

	it("writes and says nothing at a look that finds it still held", async () => {
		const one = session();
		await one.ordering.order(STANDS);
		const said = one.told.length;

		await one.ordering.look();
		await one.ordering.look();
		one.at.holds = "it has a background command out: a build";
		await one.ordering.look();

		expect(one.refused).toEqual([LEASE]);
		expect(one.logged, "kept in its log once").toHaveLength(1);
		expect(one.told, "and said on screen once").toHaveLength(said);
		expect(one.did).toEqual([]);
	});

	it("carries once where a second look comes while the first reads", async () => {
		const reading = held<string | undefined>();
		const one = session({
			holds: () =>
				one.at.holds === undefined
					? reading.promise
					: Promise.resolve(one.at.holds),
		});
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		const first = one.ordering.look();
		const second = one.ordering.look();
		reading.settle(undefined);
		await Promise.all([first, second]);

		expect(one.did.filter((did) => did === "carry to skiff")).toHaveLength(1);
		expect(one.told.join("\n")).not.toContain("under way");
	});

	it("is spent where its order says no time it stands until, as before", async () => {
		const one = session();
		await one.ordering.order({ ...GOING, by: "node@kestrel" });

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([]);
	});

	it("is let go once the time it stands until has come", async () => {
		const one = session();
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		one.at.now = UNTIL.getTime();
		await one.ordering.look();

		expect(one.did).toEqual([]);
		one.at.now = NOW;
		await one.ordering.look();
		expect(one.did, "and is not taken up again").toEqual([]);
		expect(one.told.at(-1)).toBe(
			`${OPENS} stands no longer, so this session stays here: it is looked at no more.`,
		);
	});

	it("is let go where its time comes while what holds it is read", async () => {
		const one = session({
			holds: async () => {
				if (one.at.holds === undefined) one.at.now = UNTIL.getTime();
				return one.at.holds;
			},
		});
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([]);
	});

	it("stands no longer than an hour past its steer, whatever time it names", async () => {
		const one = session();
		await one.ordering.order({
			...STANDS,
			put: new Date(NOW),
			standsUntil: new Date("2099-01-01T00:00:00.000Z"),
		});

		one.at.holds = undefined;
		one.at.now = NOW + ORDER_STANDS_MOST_MS;
		await one.ordering.look();

		expect(one.did).toEqual([]);
	});

	it("carries no other session begun in the same pi", async () => {
		const one = session();
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		one.at.session = "s-next";
		await one.ordering.look();
		one.at.session = "s-ordered";
		await one.ordering.look();

		expect(one.did).toEqual([]);
	});

	it("is never kept where it had passed that time as it was taken", async () => {
		const one = session();
		one.at.now = UNTIL.getTime() + 1;
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([]);
	});

	it("is withdrawn by who ordered it, for the machine it named, and by nobody else", async () => {
		const one = session();
		await one.ordering.order(STANDS);

		one.ordering.withdrawn({ to: "skiff", by: "node@osprey" });
		one.ordering.withdrawn({ to: "tern", by: "node@kestrel" });
		expect(one.told.join("\n")).not.toContain("withdrawn");

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });
		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([]);
		expect(one.told.at(-1)).toBe(
			`${OPENS} was withdrawn, so this session stays here: it is looked at no more.`,
		);
	});

	it("is withdrawn by no steer put before its own", async () => {
		const one = session();
		await one.ordering.order({ ...STANDS, put: new Date(NOW) });

		one.ordering.withdrawn({
			to: "skiff",
			by: "node@kestrel",
			put: new Date(NOW - 1),
		});
		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toContain("carry to skiff");
	});

	it("is not kept where it is withdrawn before its first refusal lands", async () => {
		const reading = held<string | undefined>();
		const one = session({ holds: () => reading.promise });
		const ordered = one.ordering.order(STANDS);

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });
		reading.settle(LEASE);
		await ordered;
		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.refused, "refused as any order").toEqual([LEASE]);
		expect(one.did).toEqual([]);
		expect(one.told.join("\n")).toContain(
			`${OPENS} was withdrawn as this session took it up: a carry under way goes on, and one refused is looked at no more.`,
		);
		expect(one.told.join("\n")).not.toContain("stands through");
	});

	it("is not kept again where it is withdrawn while a look has it in hand", async () => {
		const begun = held<void>();
		const going = held<void>();
		const store = { full: true };
		const one = session({
			carry: async ({ to }) => {
				begun.settle();
				await going.promise;
				if (store.full) throw new Error("the store is full.");
				one.did.push(`carry to ${to}`);
			},
		});
		await one.ordering.order(STANDS);
		one.at.holds = undefined;
		const looking = one.ordering.look();
		await begun.promise;

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });
		going.settle();
		await looking;
		store.full = false;
		for (let tick = 0; tick < 3; tick += 1) await one.ordering.look();

		expect(one.refused, "its carry failed").toEqual([LEASE, FULL]);
		expect(one.did, "and no later look takes it up").toEqual([]);
		expect(one.told.join("\n")).toContain("was withdrawn as this session");
	});

	it("is not taken up where it is withdrawn while a look reads what holds it", async () => {
		const reading = held<string | undefined>();
		const one = session({
			holds: () =>
				one.at.holds === undefined
					? reading.promise
					: Promise.resolve(one.at.holds),
		});
		await one.ordering.order(STANDS);
		one.at.holds = undefined;
		const looking = one.ordering.look();

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });
		reading.settle(undefined);
		await looking;

		expect(one.did).toEqual([]);
	});

	it("is not kept over a later order judged while its refusal was written", async () => {
		const written = held<void>();
		const writing = held<void>();
		const one = session({
			refuse: async (why) => {
				one.refused.push(why);
				if (one.refused.length > 1) return;
				writing.settle();
				await written.promise;
			},
		});
		// Put a second ago, so its refusal is stamped and a later order is
		// judged while it is written rather than left unanswered.
		const first = one.ordering.order({
			...STANDS,
			put: new Date(NOW - 1_000),
		});
		await writing.promise;

		await one.ordering.order({ ...GOING, by: "node@kestrel", to: "osprey" });
		written.settle();
		await first;
		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.refused, "each refused for the lease").toEqual([LEASE, LEASE]);
		expect(one.did, "the later one said no time, so neither goes").toEqual([]);
	});

	it("says nothing of a withdrawal where no order is kept", async () => {
		const one = session();

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });

		expect(one.told).toEqual([]);
	});

	it("tells its node a refusal that says another thing, and keeps standing", async () => {
		const one = failing();
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.refused).toEqual([LEASE, FULL]);
	});

	it("rests a tick, then two, between takings up that are refused", async () => {
		const one = failing();
		await one.ordering.order(STANDS);
		one.at.holds = undefined;
		const tries = () => one.store.tried;

		await one.ordering.look();
		expect(tries(), "taken up at the first clear look").toBe(1);
		await one.ordering.look();
		expect(tries(), "rests one tick").toBe(1);
		await one.ordering.look();
		expect(tries(), "taken up again").toBe(2);
		await one.ordering.look();
		await one.ordering.look();
		expect(tries(), "rests two").toBe(2);
		one.store.full = false;
		await one.ordering.look();

		expect(one.did).toContain("carry to skiff");
		expect(one.refused, "the same reason written once").toEqual([LEASE, FULL]);
	});

	it("writes a reason again where another came between", async () => {
		// A lease only a taking up meets: taken between each look and the
		// taking up it leads to, which is every odd ask from the first.
		const lease = { back: false };
		const store = { full: true };
		let asks = 0;
		const one = session({
			holds: async () => {
				asks += 1;
				return lease.back && asks % 2 === 1 ? LEASE : one.at.holds;
			},
			carry: async () => {
				if (store.full) throw new Error("the store is full.");
			},
		});
		await one.ordering.order(STANDS);
		one.at.holds = undefined;
		await one.ordering.look();

		lease.back = true;
		await one.ordering.look();
		await one.ordering.look();

		expect(one.refused).toEqual([LEASE, FULL, LEASE]);
	});

	it("writes again a refusal whose writing failed", async () => {
		const writes = { fail: true };
		let asks = 0;
		const one = session({
			// Met by a taking up alone, every odd ask from the first, so a
			// look takes the order up again.
			holds: async () => {
				asks += 1;
				return asks % 2 === 1 ? LEASE : undefined;
			},
			refuse: async (why) => {
				if (writes.fail) throw new Error("the handover can't be written.");
				one.refused.push(why);
			},
		});
		await one.ordering.order(STANDS);
		expect(one.refused).toEqual([]);

		writes.fail = false;
		await one.ordering.look();

		expect(one.refused).toEqual([LEASE]);
	});

	it("is replaced by a later order, which stands or is spent by its own word", async () => {
		const one = session();
		await one.ordering.order(STANDS);
		await one.ordering.order({ ...GOING, by: "node@kestrel", to: "osprey" });

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did, "the later one said no time, so neither goes").toEqual([]);
	});

	it("is kept through a later order turned down as it was taken", async () => {
		const one = session();
		await one.ordering.order(STANDS);
		await one.ordering.order({
			...GOING,
			by: "node@osprey",
			to: "osprey",
			refused: "no node on this machine ordered it",
		});

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toContain("carry to skiff");
	});
});
