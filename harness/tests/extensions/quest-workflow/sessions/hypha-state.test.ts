/**
 * The hypha tool saying into its machine's count of pains a hypha open
 * with nobody alive, an hour apart at the least and each once a day,
 * and a hypha with a second live session, once a day a hypha.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { countSecondLive } from "../../../../extensions/quest-workflow/peers.ts";
import {
	askedOfHome,
	type HyphaStateSight,
	hyphaStateLedger,
	LOOK_EVERY_MS,
	lookAtHyphaState,
	MOST_SAID_A_LOOK,
	NOBODY_ALIVE_SAID,
	SAID_AGAIN_MS,
	SECOND_LIVE_SAID,
	saySecondLive,
} from "../../../../extensions/quest-workflow/sessions/hypha-state.ts";
import { painsFolder } from "../../../../lib/internal/pain/kept.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { painsIn } from "../../../lib/internal/pain/support/seeded.ts";
import { until } from "../../../support/until.ts";

const NOW = Date.parse("2026-12-16T12:00:00.000Z");
const ME = "sess-me";

let root: string;

/** The pains said, each as the words it was said in. */
let said: string[];

beforeEach(() => {
	said = [];
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "hypha-state-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
	rmSync(hyphaStateLedger(), { force: true });
	rmSync(painsFolder(), { recursive: true, force: true });
});

/** The id of the `nth` hypha these tests write. */
const idOf = (nth: number) => `QEST-20261101-${String(nth).padStart(6, "A")}`;

/**
 * Write hypha `id`, begun 1 November, listing the tree at `tree`, under
 * the hypha `parent` where one is given.
 */
function hypha(
	id: string,
	tree: string,
	status = "active",
	parent?: string,
	priority = "active",
): void {
	mkdirSync(join(root, id), { recursive: true });
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: ${parent === undefined ? "quest" : "subquest"}\n` +
			(parent === undefined ? "" : `parent: ${parent}\n`) +
			`status: ${status}\npriority: ${priority}\n` +
			"rank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\nsessions: []\n" +
			`trees:\n  - path: ${tree}\n    providerId: git-worktree\n` +
			`    repoRoot: ${tree}\n    origin: adopted\n` +
			"---\n\n# A hypha\n\n## Summary\n\nA hypha with a tree.\n",
	);
}

/** What a hypha's home answers of it, its record reading `status`. */
const homeReads = (id: string, status: string) => ({
	record: { id, status, documents: [], more: 0 },
	from: "home",
});

/**
 * What the tool reads by: this session present, every `/held` tree
 * standing, and no node to ask what a hypha's home says of it.
 */
function sight(more: Partial<HyphaStateSight> = {}): HyphaStateSight {
	return {
		now: () => NOW,
		home: () => undefined,
		records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
		present: () => [{ session: ME }],
		stands: (path) => path.startsWith("/held"),
		say: async (pain) => {
			said.push(pain.said);
			return { kept: true };
		},
		...more,
	};
}

describe("a look for hyphae open with nobody alive", () => {
	it("says each one this machine holds a tree of, by the tool's own name", async () => {
		hypha(idOf(1), "/held/one");
		hypha(idOf(2), "/gone/two");
		hypha(idOf(3), "/held/three", "paused");

		expect(await lookAtHyphaState(root, ME, sight())).toEqual([idOf(1)]);
		expect(said).toEqual([NOBODY_ALIVE_SAID]);
	});

	it("keeps the line in the machine's own count as a program's", async () => {
		hypha(idOf(1), "/held/one");
		const { say: _say, ...counted } = sight();

		await lookAtHyphaState(root, ME, counted);

		expect(painsIn(painsFolder())).toMatchObject([
			{
				kind: "failed",
				tool: "program:hypha-state",
				words: NOBODY_ALIVE_SAID,
				session: "program",
			},
		]);
	});

	it("says none where a cell present on the mesh has the hypha loaded", async () => {
		hypha(idOf(1), "/held/one");
		const present = () => [{ session: ME }, { session: "far", quest: idOf(1) }];

		expect(await lookAtHyphaState(root, ME, sight({ present }))).toEqual([]);
	});

	it("says none where a cell is on a hypha under it past a sealed one between", async () => {
		hypha(idOf(1), "/held/one");
		hypha(idOf(2), "/gone/two", "concluded", idOf(1));
		hypha(idOf(3), "/gone/three", "active", idOf(2));
		const present = () => [{ session: ME }, { session: "far", quest: idOf(3) }];

		expect(await lookAtHyphaState(root, ME, sight({ present }))).toEqual([]);
	});

	it("says none rested at bench, with a tree and no session for a day", async () => {
		hypha(idOf(1), "/held/one", "active", undefined, "bench");

		expect(await lookAtHyphaState(root, ME, sight())).toEqual([]);
		expect(said).toEqual([]);
	});

	it("says one its home reads open too", async () => {
		hypha(idOf(1), "/held/one");
		const home = (id: string) => homeReads(id, "active");

		expect(await lookAtHyphaState(root, ME, sight({ home }))).toEqual([
			idOf(1),
		]);
	});

	it("says none its home reads paused, and asks no more of it inside the day", async () => {
		hypha(idOf(1), "/held/one");
		const asked: string[] = [];
		const home = (id: string) => {
			asked.push(id);
			return homeReads(id, "paused");
		};
		const at = (now: number) => sight({ home, now: () => now });

		expect(await lookAtHyphaState(root, ME, at(NOW))).toEqual([]);
		expect(await lookAtHyphaState(root, ME, at(NOW + LOOK_EVERY_MS))).toEqual(
			[],
		);
		expect(asked).toEqual([idOf(1)]);
		expect(await lookAtHyphaState(root, ME, at(NOW + SAID_AGAIN_MS))).toEqual(
			[],
		);
		expect(asked).toEqual([idOf(1), idOf(1)]);
		expect(said).toEqual([]);
	});

	it("seals here one its home reads sealed, says none and asks of it no more", async () => {
		hypha(idOf(1), "/held/one");
		const asked: string[] = [];
		const home = (id: string) => {
			asked.push(id);
			return homeReads(id, "concluded");
		};
		const at = (now: number) => sight({ home, now: () => now });

		expect(await lookAtHyphaState(root, ME, at(NOW))).toEqual([]);

		const readme = readFileSync(join(root, idOf(1), "README.md"), "utf8");
		expect(readme).toContain("status: concluded");
		clearDiscoveryCache();
		expect(await lookAtHyphaState(root, ME, at(NOW + SAID_AGAIN_MS))).toEqual(
			[],
		);
		expect(asked).toEqual([idOf(1)]);
		expect(said).toEqual([]);
	});

	it("leaves open here one its home reads paused", async () => {
		hypha(idOf(1), "/held/one");
		const home = (id: string) => homeReads(id, "paused");

		expect(await lookAtHyphaState(root, ME, sight({ home }))).toEqual([]);

		const readme = readFileSync(join(root, idOf(1), "README.md"), "utf8");
		expect(readme).toContain("status: active");
	});

	it("says none its node gave no answer of at this look, and asks at the next", async () => {
		hypha(idOf(1), "/held/one");
		hypha(idOf(2), "/held/two");
		const unheard = sight({
			home: (id) =>
				id === idOf(1) ? { unanswered: "no node" } : { refused: "not held" },
		});
		const heard = sight({
			home: (id) => homeReads(id, "active"),
			now: () => NOW + LOOK_EVERY_MS,
		});

		expect(await lookAtHyphaState(root, ME, unheard)).toEqual([]);
		expect(await lookAtHyphaState(root, ME, heard)).toEqual([idOf(1), idOf(2)]);
	});

	it("says one its node answers by its own copy, whatever the copy reads", async () => {
		hypha(idOf(1), "/held/one");
		const home = (id: string) => ({
			record: { id, status: "concluded", documents: [], more: 0 },
		});

		expect(await lookAtHyphaState(root, ME, sight({ home }))).toEqual([
			idOf(1),
		]);
	});

	it("says none a copy beside answers for where home said nothing, and asks at the next", async () => {
		hypha(idOf(1), "/held/one");
		const beside = sight({
			home: (id) => ({
				...homeReads(id, "concluded"),
				from: "beside",
				asked: "home",
			}),
		});
		const heard = sight({
			home: (id) => homeReads(id, "active"),
			now: () => NOW + LOOK_EVERY_MS,
		});

		expect(await lookAtHyphaState(root, ME, beside)).toEqual([]);
		expect(await lookAtHyphaState(root, ME, heard)).toEqual([idOf(1)]);
	});

	it("asks its node for the open view, which the machine it hangs from answers", async () => {
		const asked: unknown[][] = [];
		const ask = (...of: unknown[]) => {
			asked.push(of.slice(0, 3));
			return Promise.resolve(homeReads(idOf(1), "concluded"));
		};

		expect(await askedOfHome(idOf(1), "/run/node.sock", ask)).toEqual(
			homeReads(idOf(1), "concluded"),
		);
		expect(asked).toEqual([["/run/node.sock", idOf(1), "open"]]);
		expect(await askedOfHome(idOf(1), undefined, ask)).toBeUndefined();
	});

	it("says none where the mesh doesn't show this session itself", async () => {
		hypha(idOf(1), "/held/one");

		expect(
			await lookAtHyphaState(root, ME, sight({ present: () => [] })),
		).toEqual([]);
		expect(await lookAtHyphaState(root, undefined, sight())).toEqual([]);
	});

	it("says none where a record that wouldn't read was touched inside the day", async () => {
		hypha(idOf(1), "/held/one");
		const records = () => ({ seen: [], unreadAt: NOW - 60_000 });

		expect(await lookAtHyphaState(root, ME, sight({ records }))).toEqual([]);
	});

	it("looks once in the hour, whoever lists", async () => {
		hypha(idOf(1), "/held/one");
		await lookAtHyphaState(root, ME, sight({ present: () => [] }));
		const inside = sight({ now: () => NOW + LOOK_EVERY_MS - 1 });
		const after = sight({ now: () => NOW + LOOK_EVERY_MS });

		expect(await lookAtHyphaState(root, ME, inside)).toEqual([]);
		expect(await lookAtHyphaState(root, ME, after)).toEqual([idOf(1)]);
	});

	it("says a hypha once a day, and again the day after", async () => {
		hypha(idOf(1), "/held/one");
		await lookAtHyphaState(root, ME, sight());
		const hourOn = sight({ now: () => NOW + LOOK_EVERY_MS });
		const dayOn = sight({ now: () => NOW + SAID_AGAIN_MS });

		expect(await lookAtHyphaState(root, ME, hourOn)).toEqual([]);
		expect(await lookAtHyphaState(root, ME, dayOn)).toEqual([idOf(1)]);
	});

	it("says ten a look at most, and the rest at the next", async () => {
		for (let nth = 1; nth <= MOST_SAID_A_LOOK + 2; nth++) {
			hypha(idOf(nth), `/held/${nth}`);
		}
		const first = await lookAtHyphaState(root, ME, sight());
		const next = await lookAtHyphaState(
			root,
			ME,
			sight({ now: () => NOW + LOOK_EVERY_MS }),
		);

		expect(first).toHaveLength(MOST_SAID_A_LOOK);
		expect(next).toHaveLength(2);
		expect(new Set([...first, ...next]).size).toBe(MOST_SAID_A_LOOK + 2);
	});

	it("leaves for the next look what the count would not keep", async () => {
		hypha(idOf(1), "/held/one");
		const full = sight({ say: async () => ({ kept: false }) });

		expect(await lookAtHyphaState(root, ME, full)).toEqual([]);
		expect(
			await lookAtHyphaState(
				root,
				ME,
				sight({ now: () => NOW + LOOK_EVERY_MS }),
			),
		).toEqual([idOf(1)]);
	});

	it("throws nothing where its ledger can't be kept", async () => {
		hypha(idOf(1), "/held/one");
		const ledger = join(root, idOf(1), "README.md", "ledger.json");

		expect(await lookAtHyphaState(root, ME, sight({ ledger }))).toEqual([]);
	});
});

describe("a hypha with a second live session", () => {
	it("is said once a day a hypha", async () => {
		expect(
			await saySecondLive(idOf(1), sight()),
			"a hypha's first second session is said",
		).toBe(true);
		expect(
			await saySecondLive(idOf(1), sight()),
			"the same hypha is not said again within the day",
		).toBe(false);
		expect(
			await saySecondLive(idOf(2), sight()),
			"another hypha is said for itself",
		).toBe(true);
		expect(
			await saySecondLive(idOf(1), sight({ now: () => NOW + SAID_AGAIN_MS })),
			"a day on, the first hypha is said again",
		).toBe(true);
		expect(said).toEqual([
			SECOND_LIVE_SAID,
			SECOND_LIVE_SAID,
			SECOND_LIVE_SAID,
		]);
	});

	it("is kept beside what a look said, neither losing the other's", async () => {
		hypha(idOf(1), "/held/one");
		await saySecondLive(idOf(2), sight());
		await lookAtHyphaState(root, ME, sight());

		expect(
			await saySecondLive(idOf(2), sight()),
			"the look's write kept what was said of the second session",
		).toBe(false);
		expect(
			await lookAtHyphaState(
				root,
				ME,
				sight({ now: () => NOW + LOOK_EVERY_MS }),
			),
		).toEqual([]);
	});

	it("is counted of a load that finds a peer alive, not of one attached by hand", async () => {
		const sessions = [{ id: "by-hand", deliberate: true }, { id: "other" }];

		countSecondLive(idOf(1), sessions, [{ id: "by-hand", pid: 7 }]);
		countSecondLive(idOf(2), sessions, [{ id: "other", pid: 8 }]);

		await until(
			"the second session's line to be kept",
			() => painsIn(painsFolder()).length === 1,
		);
		expect(painsIn(painsFolder())).toMatchObject([
			{ tool: "program:hypha-state", words: SECOND_LIVE_SAID },
		]);
	});
});
