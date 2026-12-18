/**
 * An ordered carry gives its session's carry a way to ask whether the
 * order sees the session at rest still: its node chose the carry, the
 * machine it goes to says it lands a session parked, it was idle from
 * the order's taking until the asking, and nothing of its own is out.
 * Only then may its done file say it lands parked
 * (lib/internal/carry/rest-said.ts).
 */

import { describe, expect, it } from "vitest";
import type {
	OrderedCarry,
	OrderedCarryHost,
} from "../../../extensions/mesh-workflow/ordered-carry.ts";
import { until } from "../../support/until.ts";
import { GOING, ORDER, session } from "./support/ordering.ts";

/** Long enough that no slow machine decides a test. */
const PATIENT_MS = 30_000;

/** What a room that lands a session parked says its arrival takes. */
const LANDS_PARKED = JSON.stringify({
	takes: 1,
	sharedTrees: false,
	landsParked: true,
});

/** A carry this machine's node chose, for a machine that lands one parked. */
const NODE_ORDER: OrderedCarry = {
	...GOING,
	by: "node@kestrel",
	takes: LANDS_PARKED,
};

/** A session that keeps what each carry heard of its rest as it began. */
function watched(over: Partial<OrderedCarryHost> = {}) {
	const told: (boolean | undefined)[] = [];
	const one = session({
		carry: async (_ordered, _notBefore, atRest) => {
			told.push(atRest?.());
		},
		// No look waits on a real clock.
		sleep: async () => undefined,
		...over,
	});
	return { ...one, told };
}

describe("what an ordered carry tells its carry of the session's rest", () => {
	it("is that it rests, where its node chose the carry of an idle session with nothing out", async () => {
		const one = watched();

		await one.ordering.order(NODE_ORDER);

		expect(one.told, "what the one carry was told").toEqual([true]);
	});

	it("is that it doesn't, for a session mid-turn when the order was taken", async () => {
		let looks = 0;
		// Busy at the order's first looks, idle once its turn has ended.
		const one = watched({ idle: () => looks++ >= 3 });

		await one.ordering.order(NODE_ORDER);

		expect(
			one.told,
			"a run waited out for the carry may have a turn to go on with",
		).toEqual([false]);
	});

	it("is that it doesn't, where a run started while the order looked at its holds", async () => {
		const one = watched({
			holds: async () => {
				one.ordering.started();
				return undefined;
			},
		});

		await one.ordering.order(NODE_ORDER);

		expect(one.did, "the run that started was ended").toContain("abort");
		expect(one.told, "a run ended for the carry is no rest").toEqual([false]);
	});

	it("is that it rests no longer, once a run started while the carry packed", async () => {
		const looks: (boolean | undefined)[] = [];
		const one = watched({
			carry: async (_ordered, _notBefore, atRest) => {
				looks.push(atRest?.());
				// As a word handed over mid-pack starts a run, which is ended.
				one.ordering.started();
				looks.push(atRest?.());
			},
		});

		await one.ordering.order(NODE_ORDER);

		expect(one.did, "the run that started was ended").toContain("abort");
		expect(looks, "before the run started, and after it was ended").toEqual([
			true,
			false,
		]);
	});

	it("is that it doesn't, taken while a run an earlier order ended is still owed its turn", async () => {
		let written: () => void = () => undefined;
		let writes = 0;
		const one = watched({
			holds: async () => (writes === 0 ? "it holds work" : undefined),
			refuse: () => {
				writes += 1;
				return new Promise<void>((done) => {
					written = done;
				});
			},
		});
		// Put back by a seat that ended a run to go, and refused: the run
		// is taken up by a turn once its refusal is written.
		const first = one.ordering.order({
			...NODE_ORDER,
			endedRun: true,
			put: new Date(0),
		});
		await until("its refusal is being written", () => writes === 1, PATIENT_MS);

		await one.ordering.order(NODE_ORDER);
		written();
		await first;

		expect(
			one.told,
			"the run it owes is gone on with where it lands, by a turn",
		).toEqual([false]);
	});

	it("is that it doesn't, for an order a seat put back having ended a run to start again", async () => {
		const one = watched();

		await one.ordering.order({ ...NODE_ORDER, endedRun: true });

		expect(one.told, "the run it ended is taken up where it lands").toEqual([
			false,
		]);
	});

	it("is that it doesn't, with a command that only waits out", async () => {
		const one = watched({ stopping: () => [{ label: "sleep 600" }] });

		await one.ordering.order(NODE_ORDER);

		expect(
			one.told,
			"a wait its close stops is started again where it lands, by a turn",
		).toEqual([false]);
	});

	it("is that it doesn't, with a fleet or a round out", async () => {
		const one = watched({
			stopping: () => [{ label: "council round 2", waits: false }],
		});

		await one.ordering.order(NODE_ORDER);

		expect(one.told, "a round's answer wakes it by no word").toEqual([false]);
	});

	it("is that it doesn't, where the carry left an end for the landing to say", async () => {
		const one = watched({ leave: () => () => undefined });

		await one.ordering.order(NODE_ORDER);

		expect(one.told, "what was left is said in a turn where it lands").toEqual([
			false,
		]);
	});

	it("is that it doesn't, for a carry the session asked of itself", async () => {
		const one = watched();

		await one.ordering.order({ ...ORDER, takes: LANDS_PARKED });

		expect(
			one.told,
			"a session that asked to move goes on where it lands",
		).toEqual([false]);
	});

	it("is that it doesn't, where the landing's takes line lacks the word", async () => {
		const one = watched();

		await one.ordering.order({
			...NODE_ORDER,
			takes: JSON.stringify({ takes: 1, sharedTrees: false }),
		});

		expect(one.told, "an older landing starts whatever it is given").toEqual([
			false,
		]);
	});

	it("is that it doesn't, where the order holds no takes line at all", async () => {
		const one = watched();

		await one.ordering.order({ ...GOING, by: "node@kestrel" });

		expect(one.told, "a node that wrote no word vouches for nothing").toEqual([
			false,
		]);
	});

	it("is that it doesn't, where the takes line says the word as anything but true", async () => {
		const one = watched();

		await one.ordering.order({
			...NODE_ORDER,
			takes: JSON.stringify({ takes: 1, landsParked: "true" }),
		});

		expect(one.told, "only a plain true is the word").toEqual([false]);
	});
});
