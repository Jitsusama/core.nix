/**
 * How a carry ordered of a session stands, as its presence says it and
 * as a reader takes it.
 *
 * On 15 December 2026 a session refused a carry in writing within a
 * second, and thirty-one minutes on its node still held the turn of
 * its two machines: a session that never leaves is never seen gone.
 */

import { describe, expect, it } from "vitest";
import {
	type CarrySaid,
	carrySaid,
	carrySaying,
	carryToSay,
} from "../../../lib/mesh/presence-carry.ts";

const AT = "2026-12-15T12:19:29.832Z";
const SINCE = "2026-12-15T12:19:30.538Z";
const WAITING: CarrySaid = {
	to: "skiff",
	at: AT,
	state: "waiting",
	since: SINCE,
};

describe("a carry as a session's presence says it", () => {
	it("says a refusal's why on one line, its credentials out of sight, 400 characters at most", () => {
		const token = `ghp_${"a1B2".repeat(9)}`;
		const said = carryToSay({
			...WAITING,
			state: "refused",
			why: `it holds a lease\n(curl -H "token ${token}") ${"x".repeat(500)}`,
		});
		expect(said.why).not.toContain(token);
		expect(said.why).not.toContain("\n");
		expect([...(said.why ?? "")]).toHaveLength(403);
		expect(said.why).toMatch(/^it holds a lease \(curl -H "token .*x\.\.\.$/);
		expect(said).toMatchObject({ to: "skiff", at: AT, state: "refused" });
	});

	it("says no why of a carry that isn't refused", () => {
		expect(carryToSay({ ...WAITING, why: "a run is under way" })).toEqual(
			WAITING,
		);
		expect(
			carryToSay({ ...WAITING, state: "carrying", why: "x" }),
		).not.toHaveProperty("why");
	});
});

describe("a carry as a reader takes it from a presence", () => {
	it("is each state said whole, a why with a refusal alone", () => {
		const refused = { ...WAITING, state: "refused", why: "it holds a lease" };
		expect(carrySaid(WAITING)).toEqual({ carry: WAITING });
		expect(carrySaid({ ...WAITING, state: "carrying" })).toEqual({
			carry: { ...WAITING, state: "carrying" },
		});
		expect(carrySaid(refused)).toEqual({ carry: refused });
		expect(carrySaid({ ...WAITING, why: "x", more: 1 })).toEqual({
			carry: WAITING,
		});
	});

	it("cuts a machine's name and a why past 400 characters, as its writer does", () => {
		const long = "x".repeat(900);
		const { carry } = carrySaid({
			...WAITING,
			to: long,
			state: "refused",
			why: `it holds\na lease ${long}`,
		});
		expect([...(carry?.to ?? "")].length).toBeLessThanOrEqual(403);
		expect([...(carry?.why ?? "")].length).toBeLessThanOrEqual(403);
		expect(carry?.why).toMatch(/^it holds a lease x+\.\.\.$/);
	});

	it("is nothing where a field is out of shape, a state unknown or a time unplaced", () => {
		for (const said of [
			undefined,
			"waiting",
			[WAITING],
			{ ...WAITING, to: "" },
			{ ...WAITING, to: "\n \n" },
			{ ...WAITING, to: 7 },
			{ ...WAITING, state: "gone" },
			{ ...WAITING, at: "noon" },
			{ ...WAITING, at: "any words at all 1" },
			{ ...WAITING, since: "15 Dec 2026 12:19:30 GMT" },
			{ ...WAITING, since: 1 },
		])
			expect(carrySaid(said), JSON.stringify(said)).toEqual({});
	});
});

describe("how an order stands, said as it changes", () => {
	const PUT = new Date(AT);

	/** A saying whose clock reads `at.now`, keeping what it said. */
	function saying(at = { now: Date.parse(SINCE) }) {
		const said: (CarrySaid | undefined)[] = [];
		const carry = carrySaying(
			(one) => said.push(one),
			() => at.now,
		);
		return { carry, said, at };
	}

	it("keeps an order's own time through each state, and says since when each stands", () => {
		const { carry, said, at } = saying();
		const order = { to: "skiff" };
		carry.stands(order, PUT, "waiting");
		at.now += 5000;
		carry.stands(order, PUT, "carrying");
		at.now += 5000;
		carry.stands(order, PUT, "refused", "its work couldn't be carried");

		expect(said).toEqual([
			WAITING,
			{ ...WAITING, state: "carrying", since: "2026-12-15T12:19:35.538Z" },
			{
				...WAITING,
				state: "refused",
				since: "2026-12-15T12:19:40.538Z",
				why: "its work couldn't be carried",
			},
		]);
	});

	it("dates an order whose steer gave no time, or one ahead of the clock, as it was first said", () => {
		const { carry, said, at } = saying();
		const unnamed = { to: "skiff" };
		carry.stands(unnamed, undefined, "waiting");
		at.now += 5000;
		carry.stands(unnamed, undefined, "refused", "x");
		carry.stands({ to: "osprey" }, new Date(at.now + 60_000), "waiting");

		expect(said.map((one) => one?.at)).toEqual([
			SINCE,
			SINCE,
			"2026-12-15T12:19:35.538Z",
		]);
	});

	it("takes back what it said, and stops nothing where saying throws", () => {
		const { carry, said } = saying();
		carry.none();
		expect(said).toEqual([undefined]);

		const thrown = carrySaying(() => {
			throw new Error("the presence can't be written");
		}, Date.now);
		expect(() => thrown.stands({ to: "skiff" }, PUT, "waiting")).not.toThrow();
		expect(() => thrown.none()).not.toThrow();
		expect(() =>
			carrySaying(undefined, Date.now).stands({ to: "skiff" }, PUT, "waiting"),
		).not.toThrow();
	});
});
