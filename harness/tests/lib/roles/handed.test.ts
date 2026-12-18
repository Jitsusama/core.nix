/**
 * The kind of work a start's seed hands its session: read from a seed
 * a node makes, said on the session's bus, and waited out, so the
 * session is moved before its first words go.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	handKind,
	isKindHanded,
	KIND_HANDED,
	type KindHanded,
	seedKind,
	seedSayingNoKind,
} from "../../../lib/roles/index.ts";

/** A seed as a node lays it, saying `more` beside its words. */
const seed = (more: object, v: unknown = 1): string =>
	JSON.stringify({ v, words: "brew tea", ...more });

/** A bus that keeps what is said on it and lets `hears` hear each. */
function bus(hears: (said: unknown) => void = () => {}) {
	const said: [string, unknown][] = [];
	return {
		said,
		emit: (channel: string, data: unknown) => {
			said.push([channel, data]);
			hears(data);
		},
	};
}

const ctx = {} as ExtensionContext;

describe("the kind of work a seed hands its session", () => {
	it("is the word under kind, in a seed that makes a hypha or names the one it works", () => {
		expect(seedKind(seed({ kind: "find" })), "one that makes a hypha").toBe(
			"find",
		);
		expect(
			seedKind(seed({ kind: "chore", quest: "QEST-20261217-0SPREY" }, 2)),
			"one that names its hypha",
		).toBe("chore");
	});

	it.each([
		["a seed that says none", seed({})],
		["a word that is no kind here", seed({ kind: "ponder" })],
		["a role's own word", seed({ kind: "config" })],
		["a model", seed({ kind: "role/find" })],
		["a kind that is no word", seed({ kind: ["find"] })],
		["a seed of a shape no node makes", seed({ kind: "find" }, 3)],
		["a seed that is no object", '"find"'],
		["words that are no JSON", "kind=find"],
		["an empty seed", "  "],
		["no seed", undefined],
	])("is none for %s", (_which, raw) => {
		expect(seedKind(raw)).toBeUndefined();
	});
});

describe("the seed of a start that names its own model", () => {
	it("goes on saying no kind, and everything else it said", () => {
		const raw = seed({ kind: "find", quest: "QEST-20261217-0SPREY" }, 2);

		const plain = seedSayingNoKind(raw);

		expect(seedKind(plain), "its kind").toBeUndefined();
		expect(JSON.parse(plain)).toEqual({
			v: 2,
			words: "brew tea",
			quest: "QEST-20261217-0SPREY",
		});
	});

	// The host that reads the seed may know kinds and shapes this pi
	// doesn't, and would move the session off the model its start named.
	it.each([
		["a word that is no kind here", seed({ kind: "ponder" })],
		["a kind in a shape this pi doesn't know", seed({ kind: "find" }, 3)],
	])("goes on saying no kind where it says %s", (_which, raw) => {
		const { kind: _left, ...rest } = JSON.parse(raw);
		expect(JSON.parse(seedSayingNoKind(raw))).toEqual(rest);
	});

	it.each([
		["says no kind", seed({ told: "the pot is warm" })],
		["is no JSON", "kind=find"],
		["is no seed", '["kind"]'],
	])("goes on as it came where it %s", (_which, raw) => {
		expect(seedSayingNoKind(raw)).toBe(raw);
	});
});

describe("a start's kind of work, said on its session's bus", () => {
	it("is said once with the role it folds to and the session it is for", async () => {
		const events = bus();

		await handKind(events, ctx, seed({ kind: "study" }));

		expect(events.said).toHaveLength(1);
		const [channel, handed] = events.said[0] ?? [];
		expect(channel).toBe(KIND_HANDED);
		expect(handed).toMatchObject({ kind: "study", role: "build", ctx });
		expect(isKindHanded(handed), "read back as one").toBe(true);
	});

	it("says nothing of a seed that hands none", async () => {
		const events = bus();

		await handKind(events, ctx, seed({}));
		await handKind(events, ctx, undefined);

		expect(events.said).toEqual([]);
	});

	it("waits out what each listener does of it", async () => {
		const done: string[] = [];
		const slow = async (name: string, ms: number) => {
			await new Promise((resolve) => setTimeout(resolve, ms));
			done.push(name);
		};
		const events = bus((said) => {
			if (!isKindHanded(said)) return;
			said.moves.push(slow("first", 20), slow("second", 5));
		});

		await handKind(events, ctx, seed({ kind: "find" }));

		expect(done).toEqual(["second", "first"]);
	});

	it("goes on where a listener fails, leaving the session as it started", async () => {
		const events = bus((said) => {
			if (isKindHanded(said)) {
				said.moves.push(Promise.reject(new Error("no such model")));
			}
		});

		await expect(
			handKind(events, ctx, seed({ kind: "find" })),
		).resolves.toBeUndefined();
	});

	// A move that hangs, as on a login that can't be reached, must not
	// hold a session that would have started with no kind said.
	it("goes on once a listener has taken too long, and tells it so", async () => {
		const heard: KindHanded[] = [];
		const events = bus((said) => {
			if (!isKindHanded(said)) return;
			heard.push(said);
			said.moves.push(new Promise(() => {}));
		});
		const brief = 20;

		await handKind(events, ctx, seed({ kind: "find" }), brief);

		expect(heard[0]?.late(), "whether the start went on without it").toBe(true);
	});

	// What a listener says of a start it could not move in time must be
	// said ahead of the start's first words, however its move then ends.
	it("has each listener say so before it goes on, one that fails no bar to the next", async () => {
		const order: string[] = [];
		const events = bus((said) => {
			if (!isKindHanded(said)) return;
			said.moves.push(new Promise(() => {}));
			said.lapses.push(
				() => {
					throw new Error("no log to write");
				},
				() => order.push(`lapsed, late ${said.late()}`),
			);
		});
		const brief = 20;

		await handKind(events, ctx, seed({ kind: "find" }), brief);
		order.push("went on");

		expect(order).toEqual(["lapsed, late true", "went on"]);
	});

	it("has no listener say so where each was done in time", async () => {
		const lapsed: string[] = [];
		const events = bus((said) => {
			if (!isKindHanded(said)) return;
			said.moves.push(Promise.resolve());
			said.lapses.push(() => lapsed.push("lapsed"));
		});
		const brief = 20;

		await handKind(events, ctx, seed({ kind: "find" }), brief);
		// Past the wait, so a bound left standing would have run by now.
		await new Promise((resolve) => setTimeout(resolve, 2 * brief));

		expect(lapsed).toEqual([]);
	});

	it("tells a listener done in time that the start still waits", async () => {
		const heard: KindHanded[] = [];
		const events = bus((said) => {
			if (!isKindHanded(said)) return;
			heard.push(said);
			said.moves.push(Promise.resolve());
		});

		await handKind(events, ctx, seed({ kind: "find" }));

		expect(heard[0]?.late(), "whether the start went on without it").toBe(
			false,
		);
	});

	it("reads nothing else said on the channel as a kind", () => {
		const whole = { kind: "find", moves: [], lapses: [], late: () => false };
		expect(isKindHanded({ ...whole, kind: "ponder" }), "no kind").toBe(false);
		expect(isKindHanded({ kind: "find" }), "nowhere to add a move").toBe(false);
		expect(
			isKindHanded({ kind: "find", moves: [] }),
			"nowhere to hear the start went on",
		).toBe(false);
		expect(isKindHanded("find"), "a word").toBe(false);
	});
});
