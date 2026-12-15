/**
 * How an ordered carry stands, as the session says it in its presence
 * while the order is in hand: waiting, carrying or refused with why,
 * so whoever ordered it reads the end from the session's own word.
 *
 * On 15 December 2026 a session refused a carry in writing within a
 * second, and its node held the turn of its two machines for the hour:
 * a session that never leaves is never seen gone.
 */

import { describe, expect, it } from "vitest";
import type { OrderedCarryHost } from "../../../extensions/mesh-workflow/ordered-carry.ts";
import type { CarrySaid } from "../../../lib/mesh/presence-carry.ts";
import { ORDER, session } from "./support/ordering.ts";

describe("how an ordered carry stands, said in the session's presence", () => {
	// The steer of 15 December 2026 whose refusal its node never heard.
	const PUT = new Date("2026-12-15T12:19:29.831Z");
	const AT = "2026-12-15T12:19:29.832Z";
	const SINCE = "2026-12-15T12:19:30.538Z";
	const PUT_ORDER = { ...ORDER, put: PUT };

	/** A session keeping what it says of its orders, its clock at SINCE. */
	function standing(over: Partial<OrderedCarryHost> = {}) {
		const said: (CarrySaid | undefined)[] = [];
		const one = session({
			stands: (carry) => said.push(carry),
			now: () => Date.parse(SINCE),
			...over,
		});
		return { ...one, said };
	}

	it("waits from its taking, then carries, under the time its steer was put", async () => {
		const one = standing();

		await one.ordering.order(PUT_ORDER);

		const waiting = { to: "skiff", at: AT, state: "waiting", since: SINCE };
		expect(one.said).toEqual([waiting, { ...waiting, state: "carrying" }]);
	});

	it("is refused with its why where a hold refuses it", async () => {
		const one = standing({
			holds: async () => "it holds a lease on the build queue",
		});

		await one.ordering.order(PUT_ORDER);

		expect(one.said.map((carry) => carry?.state)).toEqual([
			"waiting",
			"refused",
		]);
		expect(one.said.at(-1)).toEqual({
			to: "skiff",
			at: AT,
			state: "refused",
			since: SINCE,
			why: "it holds a lease on the build queue",
		});
	});

	it("is refused where its work couldn't be carried, having said it was carrying", async () => {
		const one = standing({
			carry: async () => {
				throw new Error("the store is full.");
			},
		});

		await one.ordering.order(PUT_ORDER);

		expect(one.said.map((carry) => carry?.state)).toEqual([
			"waiting",
			"carrying",
			"refused",
		]);
		expect(one.said.at(-1)?.why).toBe(
			"its work couldn't be carried: the store is full",
		);
	});

	it("says nothing of an order no node here began, or one left for the order in hand", async () => {
		let free = () => {};
		const held = new Promise<undefined>((done) => {
			free = () => done(undefined);
		});
		const one = standing({ holds: () => held });

		await one.ordering.order({ ...ORDER, refused: "no node here began it" });
		expect(one.said).toEqual([]);

		const first = one.ordering.order(PUT_ORDER);
		await one.ordering.order({ ...ORDER, to: "osprey" });
		expect(one.said.map((carry) => carry?.to)).toEqual(["skiff"]);
		free();
		await first;
	});

	it("is taken back where the carry is found never to have left", async () => {
		const one = standing();
		await one.ordering.order(PUT_ORDER);

		one.ordering.neverLeft();

		expect(one.said).toHaveLength(3);
		expect(one.said.at(-1)).toBeUndefined();
	});

	it("keeps a refusal, or an order in hand, where a carry that isn't this order's is found never to have left", async () => {
		const failed = standing({
			carry: async () => {
				throw new Error("the store is full.");
			},
		});
		await failed.ordering.order(PUT_ORDER);
		failed.ordering.neverLeft();
		expect(failed.said.at(-1)?.state).toBe("refused");

		let free = () => {};
		const held = new Promise<undefined>((done) => {
			free = () => done(undefined);
		});
		const inHand = standing({ holds: () => held });
		const order = inHand.ordering.order(PUT_ORDER);
		inHand.ordering.neverLeft();
		expect(inHand.said.map((carry) => carry?.state)).toEqual(["waiting"]);
		free();
		await order;
	});

	it("is refused before its refusal is written, and where that can't be written", async () => {
		const written: (string | undefined)[] = [];
		const one = standing({
			holds: async () => "it holds a lease on the build queue",
			refuse: async () => {
				written.push(one.said.at(-1)?.state);
				throw new Error("no quest is loaded");
			},
		});

		await one.ordering.order(PUT_ORDER);

		expect(written).toEqual(["refused"]);
		expect(one.said.at(-1)?.state).toBe("refused");
	});

	it("stops no carry where the presence can't be written", async () => {
		const one = standing({
			stands: () => {
				throw new Error("the presence folder is gone");
			},
		});

		await one.ordering.order(PUT_ORDER);

		expect(one.did).toContain("carry to skiff");
		expect(one.refused).toEqual([]);
	});
});
