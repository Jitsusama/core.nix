/**
 * A park on a room freezing in place of quitting: the order it goes
 * in, each way it falls to the quit with its log entry, and what a
 * thaw takes up. The ask itself is tests/lib/mesh/own-freeze.test.ts's.
 */

import {
	createEventBus,
	type EventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import {
	FREEZE_FELL,
	type Freezes,
	freezeOrQuit,
	THAW_FAILED,
} from "../../../extensions/park-workflow/freeze.ts";
import {
	acrossFreeze,
	isFreezing,
	isThawed,
	SESSION_FREEZING,
	SESSION_THAWED,
} from "../../../lib/internal/session/freeze.ts";
import type { Freeze } from "../../../lib/mesh/own-freeze.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
const ctx = { cwd: "/work" } as unknown as ExtensionContext;

let bus: EventBus;
/** Each thing that happened, in order. */
let order: string[];
/** Each entry written to the session's log. */
let logged: { kind: string; data: Record<string, unknown> }[];
/** What the node answers the ask. */
let answer: Freeze;
/** The harness laid, where it is another than the seat runs. */
let laid: string | undefined;
/** Each ask to start again on the harness laid, as it was worded. */
let again: unknown[][];

beforeEach(() => {
	bus = createEventBus();
	order = [];
	logged = [];
	answer = { kind: "thawed", frozenMs: 7_000 };
	laid = undefined;
	again = [];
});

const freezes = (over: Partial<Freezes> = {}): Freezes => ({
	env: {},
	session: SESSION,
	ctx,
	bus,
	quit: () => order.push("quit"),
	undo: () => order.push("undone"),
	begin: () => order.push("watch begun"),
	log: (kind, data) => logged.push({ kind, data }),
	ask: async () => {
		order.push("node asked");
		return answer;
	},
	laidElsewhere: () => laid,
	startAgain: () => ({
		now: async (...words) => {
			again.push(words);
			return { leaving: true };
		},
	}),
	redraw: () => order.push("drawn whole"),
	writesWithinMs: 60,
	...over,
});

const falls = () =>
	logged.filter((entry) => entry.kind === FREEZE_FELL).map(({ data }) => data);

/** The session's pi, as an extension joins a freeze through it. */
const pi = () => ({ events: bus, on: () => undefined });

describe("a park that freezes in place of quitting", () => {
	it("writes what a quit writes, then asks its node, then takes up at the thaw, and never quits", async () => {
		acrossFreeze(pi(), {
			end: async () => {
				await Promise.resolve();
				order.push("written");
			},
			start: async () => {
				await Promise.resolve();
				order.push("taken up");
			},
		});

		expect(await freezeOrQuit(freezes())).toBe("thawed");

		expect(order).toEqual([
			"written",
			"node asked",
			"taken up",
			"watch begun",
			"drawn whole",
		]);
		expect(logged).toEqual([]);
	});

	it("says the freeze and the thaw of this session on the bus, with how long it stood", async () => {
		const said: unknown[] = [];
		bus.on(SESSION_FREEZING, (data) => said.push(data));
		bus.on(SESSION_THAWED, (data) => said.push(data));

		await freezeOrQuit(freezes());

		expect(said).toHaveLength(2);
		expect(isFreezing(said[0]) && said[0].session).toBe(SESSION);
		expect(isThawed(said[1]) && said[1].frozenMs).toBe(7_000);
	});

	it.each([
		[
			"refused",
			{ kind: "refused", why: "kestrel is short of memory", older: false },
		],
		[
			"older-node",
			{ kind: "refused", why: "not an ask of the worker socket", older: true },
		],
		["unasked", { kind: "unasked", why: "no worker socket" }],
		["unanswered", { kind: "unanswered", why: "no answer in 5 s" }],
	] as const)(
		"quits as before where the ask ends %s, with one entry saying which",
		async (fall, ended) => {
			answer = ended;

			expect(await freezeOrQuit(freezes())).toBe(fall);

			expect(order).toEqual(["node asked", "quit"]);
			expect(falls()).toEqual([
				{ fall, why: ended.why, at: expect.any(String) },
			]);
		},
	);

	it("quits without asking its node where a write a quit makes fails", async () => {
		acrossFreeze(pi(), {
			end: () => {
				throw new Error("the carry couldn't be written");
			},
		});

		expect(await freezeOrQuit(freezes())).toBe("unwritten");

		expect(order).toEqual(["quit"]);
		expect(falls()).toEqual([
			{
				fall: "unwritten",
				why: "the carry couldn't be written",
				at: expect.any(String),
			},
		]);
	});

	it("quits without asking its node where a write outlasts its bound", async () => {
		acrossFreeze(pi(), { end: () => new Promise(() => {}) });

		expect(await freezeOrQuit(freezes())).toBe("unwritten");

		expect(order).toEqual(["quit"]);
		expect(falls()[0]?.why).toBe("what a quit writes wasn't written in 0 s");
	});

	it("quits, telling nobody it freezes, where it runs another harness than its node laid", async () => {
		laid = "/nix/store/newer-harness";
		let told = 0;
		acrossFreeze(pi(), { end: () => told++ });

		expect(await freezeOrQuit(freezes())).toBe("behind");

		expect(order).toEqual(["quit"]);
		expect(told).toBe(0);
		expect(falls()[0]).toMatchObject({
			fall: "behind",
			why: "its node laid another harness, /nix/store/newer-harness",
		});
	});

	it("starts again at once on a harness laid while it stood frozen, past the bar", async () => {
		bus.on(SESSION_THAWED, () => {
			laid = "/nix/store/newer-harness";
		});

		expect(await freezeOrQuit(freezes())).toBe("thawed");

		expect(again).toEqual([[undefined, undefined, true]]);
		expect(order).toEqual(["node asked", "watch begun", "drawn whole"]);
	});

	it("asks for no start where the harness laid is the one it runs", async () => {
		await freezeOrQuit(freezes());

		expect(again).toEqual([]);
	});

	it("says in its log what a thaw couldn't take up, and takes up the rest", async () => {
		acrossFreeze(pi(), {
			start: () => {
				throw new Error("its node wasn't reached");
			},
		});

		const ended = await freezeOrQuit(
			freezes({
				begin: () => {
					throw new Error("the marker couldn't be cleared");
				},
			}),
		);

		expect(ended).toBe("thawed");
		expect(order).toEqual(["node asked", "drawn whole"]);
		expect(
			logged
				.filter((entry) => entry.kind === THAW_FAILED)
				.map(({ data }) => [data.step, data.why]),
		).toEqual([
			["taken up", "its node wasn't reached"],
			["watch", "the marker couldn't be cleared"],
		]);
	});

	it("hands a quit that fails to the park's undo, and throws nothing", async () => {
		answer = { kind: "unasked", why: "no worker socket" };

		const ended = await freezeOrQuit(
			freezes({
				quit: () => {
					throw new Error("pi's context is stale");
				},
				undo: (error) => {
					order.push(`undone: ${String(error)}`);
					throw error;
				},
			}),
		);

		expect(ended).toBe("unasked");
		expect(order).toEqual([
			"node asked",
			"undone: Error: pi's context is stale",
		]);
	});
});
