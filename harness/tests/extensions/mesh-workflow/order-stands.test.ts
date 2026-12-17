/**
 * An order that says how long it stands is not spent by a refusal: the
 * session keeps it, looks again at each turn end and each tick of its
 * clock, and carries at the first look that finds nothing holding it.
 *
 * On 17 December 2026 a machine being emptied ordered its sessions
 * away; one refused for a job out, and its order was spent. It was
 * asked again each minute for as long as its machine's program ran,
 * and stayed once that gave up, on a machine that was leaving.
 */

import { describe, expect, it, vi } from "vitest";
import type { OrderedCarryHost } from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { createOrderStanding } from "../../../extensions/mesh-workflow/peer/order-stands.ts";
import type { RefusalKept } from "../../../extensions/mesh-workflow/peer/refusal-kept.ts";
import { ORDER } from "./support/ordering.ts";

const NOW = Date.parse("2026-12-17T07:12:00.000Z");
const UNTIL = new Date("2026-12-17T07:42:00.000Z");
const STANDS = { ...ORDER, by: "node@kestrel", standsUntil: UNTIL };
const LEASE = "it holds a lease on the build queue";

/** An idle session whose hold and clock a test moves. */
function session(over: Partial<OrderedCarryHost> = {}) {
	const did: string[] = [];
	const refused: string[] = [];
	const told: string[] = [];
	const logged: RefusalKept[] = [];
	const at = { now: NOW, holds: LEASE as string | undefined };
	const ordering = createOrderStanding({
		session: () => "s-ordered",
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

	it("is looked at again as a turn ends", async () => {
		const one = session();
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		one.ordering.turnEnded();

		await vi.waitFor(() => expect(one.did).toContain("carry to skiff"));
	});

	it("tells its node its refusal once, however many looks find it still held", async () => {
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

	it("is spent where its order says no time it stands until, as before", async () => {
		const one = session();
		await one.ordering.order({ ...ORDER, by: "node@kestrel" });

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

		one.ordering.withdrawn({ to: "skiff", by: "NODE@kestrel" });
		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did).toEqual([]);
		expect(one.told.at(-1)).toBe(
			"A carry to skiff that the mycelium node on kestrel chose was withdrawn, so this session stays here: it is looked at no more.",
		);
	});

	it("says nothing of a withdrawal where no order is kept", async () => {
		const one = session();

		one.ordering.withdrawn({ to: "skiff", by: "node@kestrel" });

		expect(one.told).toEqual([]);
	});

	it("tells its node a refusal that says another thing, and keeps standing", async () => {
		const failing = { fails: true };
		const one = session({
			carry: async ({ to }) => {
				if (failing.fails) throw new Error("the store is full.");
				one.did.push(`carry to ${to}`);
			},
		});
		await one.ordering.order(STANDS);

		one.at.holds = undefined;
		await one.ordering.look();
		await one.ordering.look();

		expect(one.refused).toEqual([
			LEASE,
			"its work couldn't be carried: the store is full",
		]);

		failing.fails = false;
		await one.ordering.look();
		expect(one.did).toContain("carry to skiff");
	});

	it("is replaced by a later order, which stands or is spent by its own word", async () => {
		const one = session();
		await one.ordering.order(STANDS);
		await one.ordering.order({ ...ORDER, by: "node@kestrel", to: "osprey" });

		one.at.holds = undefined;
		await one.ordering.look();

		expect(one.did, "the later one said no time, so neither goes").toEqual([]);
	});
});
