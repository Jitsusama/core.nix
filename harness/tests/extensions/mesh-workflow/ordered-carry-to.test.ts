/**
 * What an ordered carry does with the machine it would go to: it asks
 * what holds the session of that machine, before its run is touched and
 * again once it has ended, so a machine that wouldn't take what it
 * holds refuses the carry while the session still runs here, and once
 * alone of a session at rest, which has no run to end; and once
 * carried, it hands its window to the session there before it closes.
 */

import { describe, expect, it } from "vitest";
import {
	createOrderedCarrying,
	type OrderedCarryHost,
} from "../../../extensions/mesh-workflow/ordered-carry.ts";

const ROOM = "skiff-cloud-room-lane-1";

const ORDER = {
	to: ROOM,
	why: "its machine is short of memory",
	by: "WCJQSG",
	itself: true as const,
};

const UNTAKEN = `it holds ~/src/app, which ${ROOM} doesn't take`;

/** A session on a clock its looks move, recording what the carry did to it. */
function session(over: Partial<OrderedCarryHost> & { busy?: boolean } = {}) {
	const did: string[] = [];
	const refused: string[] = [];
	let now = 0;
	const at = { idle: !(over.busy ?? false) };
	const { busy: _busy, ...host } = over;
	const ordering = createOrderedCarrying({
		session: () => "s-ordered",
		idle: () => at.idle,
		abort: () => {
			did.push("abort");
			at.idle = true;
		},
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
		now: () => now,
		sleep: async (ms) => {
			now += ms;
			await new Promise((done) => setImmediate(done));
		},
		...host,
	});
	return { ordering, did, refused, at };
}

describe("an ordered carry, of the machine it would go to", () => {
	it("asks what holds a running session of that machine, before its run is waited on and once it has ended", async () => {
		const asked: [boolean, string][] = [];
		const one = session({
			busy: true,
			holds: async (runEnded, going) => {
				asked.push([runEnded, going.to]);
				return undefined;
			},
		});

		const ordering = one.ordering.order(ORDER);
		one.ordering.turnEnded();
		await ordering;

		expect(asked).toEqual([
			[false, ROOM],
			[true, ROOM],
		]);
		expect(one.did, "and then it carries").toEqual([
			"abort",
			`carry to ${ROOM}`,
			"close",
		]);
	});

	// Each look reads every tree the session holds, a git or two apiece,
	// which a resting session with twenty trees paid twice before it
	// packed: 0.35 s of a move that is asked to begin within one.
	it("asks a session at rest once, as one whose run has ended, and then carries", async () => {
		const asked: [boolean, string][] = [];
		const one = session({
			holds: async (runEnded, going) => {
				asked.push([runEnded, going.to]);
				return undefined;
			},
		});

		await one.ordering.order(ORDER);

		expect(asked).toEqual([[true, ROOM]]);
		expect(one.did).toEqual([`carry to ${ROOM}`, "close"]);
	});

	it("asks a session at rest again where a run started while it was asked", async () => {
		const asked: boolean[] = [];
		const one = session({
			holds: async (runEnded) => {
				asked.push(runEnded);
				// A run starts as the first look reads, and is ended.
				if (asked.length === 1) one.ordering.started();
				return undefined;
			},
		});

		await one.ordering.order(ORDER);

		expect(asked, "what that run took up is looked at").toEqual([true, true]);
		expect(one.did).toEqual(["abort", `carry to ${ROOM}`, "close"]);
	});

	it("asks a session at rest again where it is found running once asked", async () => {
		const asked: boolean[] = [];
		const one = session({
			holds: async (runEnded) => {
				asked.push(runEnded);
				// Running as the first look ends, by a start nothing told of.
				if (asked.length === 1) one.at.idle = false;
				return undefined;
			},
		});

		const ordering = one.ordering.order(ORDER);
		await new Promise((done) => setImmediate(done));
		one.ordering.turnEnded();
		await ordering;

		expect(asked).toEqual([true, true]);
		expect(one.did).toEqual(["abort", `carry to ${ROOM}`, "close"]);
	});

	// The room's own word on what its pi-carry takes, which its node
	// copied into the order (lib/internal/carry/arrival-takes.ts).
	it("asks it with that machine's word on what its arrival takes, where its order holds one", async () => {
		const asked: [boolean, string, string | undefined][] = [];
		const holds: OrderedCarryHost["holds"] = async (runEnded, going) => {
			asked.push([runEnded, going.to, going.takes]);
			return undefined;
		};

		await session({ holds }).ordering.order({ ...ORDER, takes: "unsaid" });
		await session({ holds }).ordering.order(ORDER);

		expect(asked).toEqual([
			[true, ROOM, "unsaid"],
			[true, ROOM, undefined],
		]);
	});

	// The carry looks at its trees again itself, once its run has wound
	// down, so it is handed the word its order held (carrying.ts).
	it("hands its carry that word too, and none where its order holds none", async () => {
		const handed: [string, string | undefined][] = [];
		const carry: OrderedCarryHost["carry"] = async ({ to, takes }) => {
			handed.push([to, takes]);
		};

		await session({ carry }).ordering.order({ ...ORDER, takes: "unsaid" });
		await session({ carry }).ordering.order(ORDER);

		expect(handed).toEqual([
			[ROOM, "unsaid"],
			[ROOM, undefined],
		]);
	});

	it("refuses where that machine wouldn't take a tree it holds, its run left running and nothing carried", async () => {
		const one = session({
			busy: true,
			holds: async (_runEnded, going) =>
				going.to === ROOM ? UNTAKEN : undefined,
		});

		await one.ordering.order(ORDER);

		expect(one.refused).toEqual([UNTAKEN]);
		expect(one.did, "neither its run nor its work is touched").toEqual([]);
		expect(one.at.idle, "its run goes on").toBe(false);
	});

	it("refuses where a tree that machine wouldn't take came to be held while its run ended, carrying nothing", async () => {
		const one = session({
			holds: async (runEnded) => (runEnded ? UNTAKEN : undefined),
		});

		await one.ordering.order(ORDER);

		expect(one.refused).toEqual([UNTAKEN]);
		expect(one.did).toEqual([]);
	});
});

describe("an ordered carry that carried", () => {
	it("hands its window to the session on the machine it went to, before it closes", async () => {
		const handed: string[] = [];
		const one = session({
			carriedHandOver: (to) => ({
				tell: () => {
					handed.push(`tell ${to}`);
					return undefined;
				},
				untell: () => handed.push("untell"),
				quiet: () => handed.push("quiet"),
			}),
			close: (_by, _failed, closed) => {
				handed.push("close");
				closed();
			},
		});

		await one.ordering.order(ORDER);

		expect(handed).toEqual([`tell ${ROOM}`, "quiet", "close"]);
	});

	it("hands nothing over where it refused, since it stays here", async () => {
		const handed: string[] = [];
		const one = session({
			holds: async () => UNTAKEN,
			carriedHandOver: (to) => {
				handed.push(`asked for ${to}`);
				return undefined;
			},
		});

		await one.ordering.order(ORDER);

		expect(handed).toEqual([]);
		expect(one.refused).toEqual([UNTAKEN]);
	});

	it("takes its hand-over back where its close fails, so its window stays on the session here", async () => {
		const handed: string[] = [];
		const one = session({
			carriedHandOver: () => ({
				tell: () => {
					handed.push("tell");
					return undefined;
				},
				untell: () => handed.push("untell"),
				quiet: () => handed.push("quiet"),
			}),
			close: (_by, failed) => failed(new Error("the engine is gone")),
		});

		await one.ordering.order(ORDER);

		expect(handed).toEqual(["tell", "quiet", "untell"]);
	});
});
