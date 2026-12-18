/**
 * The machine's sweep of the trees of hyphae nobody will come back to:
 * a tree a hypha cut here is released, by that hypha's own release,
 * once the hypha is sealed or has had no live cell for seven days, and
 * only by a pass after the one that first listed it.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	type EndedTreesAsking,
	endedTreesPass,
} from "../../../../extensions/quest-workflow/sessions/ended-trees-swept.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { unregisterTreeProvider } from "../../../../lib/core/tree/index.ts";
import { LISTED_FIRST_MS } from "../../../../lib/core/work/listed-first.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../../lib/core/work/sweep-numbers.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { listTreesOnQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { succeeded } from "../_helpers.ts";
import {
	fixture,
	KEPT,
	machine,
	questWithTrees,
	type Releasing,
	times,
} from "../support/sealed-trees.ts";

const MIB = 1024 * 1024;

/** The moment the hyphae of these cases are made at. */
const MADE = Date.now();

/**
 * A moment past which a hypha made now has had no live cell for the
 * bound: a hypha counts from the end of the day it began.
 */
const A_WEEK_ON = MADE + SESSIONLESS_HYPHA_MS + 2 * LISTED_FIRST_MS;

/** What a pass said, and what it wrote to the sweep's log. */
interface Heard {
	told: string[];
	logged: Record<string, unknown>[];
}

/** One pass at `now`, this machine's node answering and no cell present unless `over` says. */
async function pass(
	now: number,
	over: Partial<EndedTreesAsking> & {
		sight?: Partial<EndedTreesAsking["sight"]>;
	} = {},
): Promise<Heard> {
	const heard: Heard = { told: [], logged: [] };
	clearDiscoveryCache();
	await endedTreesPass({
		questsRoot: join(fixture.root, "quests"),
		listOnly: false,
		tell: (line) => heard.told.push(line),
		log: (line) => heard.logged.push(line),
		listedAt: join(fixture.root, "hypha-trees-listed.json"),
		...over,
		sight: {
			now: () => now,
			node: async () => new Map(),
			presences: () => [],
			records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
			state: (questsRoot) =>
				createQuestState({
					questsRoot,
					standsWithin: async (path, own) => {
						const said = await machine.stands(path, own);
						return typeof said === "string" ? { why: said, live: false } : said;
					},
					sessionRuns: () => undefined,
				}),
			measured: async () => ({ files: 3, bytes: 5 * MIB, more: false }),
			...over.sight,
		},
	});
	return heard;
}

/** A sealed hypha whose one tree its sealing left standing, nobody within it now. */
async function sealedWithATreeLeft(releasing?: Releasing) {
	const made = await questWithTrees(releasing);
	await made.attach("sess-inside");
	succeeded(await made.seal("conclude"));
	succeeded(
		await made.act({ action: "session-detach", sessionId: "sess-inside" }),
	);
	return made;
}

/** A live hypha with its tree, the session that made it gone from it. */
async function liveWithATree(releasing?: Releasing) {
	const made = await questWithTrees(releasing);
	const id = made.state.questId ?? "";
	succeeded(await made.act({ action: "session-detach", sessionId: "sess-1" }));
	return { ...made, id };
}

/** Whether the folder at `path` stands or is gone. */
const standing = (path: string): string =>
	existsSync(path) ? "stands" : "gone";

/** The paths the hypha at `questDir` still lists. */
function listedBy(questDir: string | null): string[] {
	const listing = listTreesOnQuest(questDir ?? "");
	return listing.ok ? listing.trees.map((tree) => tree.path) : [];
}

describe("the sweep's pass over the trees of hyphae nobody will come back to", () => {
	it("lists a sealed hypha's tree with its hypha, its state, its size and what it would do, and takes nothing, where it is asked only to list", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();

		const { told } = await pass(MADE, { listOnly: true });

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: would be released, its provider told that its work has ended.`,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
		expect(listedBy(state.questDir)).toEqual([path]);
		expect(standing(join(fixture.root, "hypha-trees-listed.json"))).toBe(
			"gone",
		);
	});

	it("takes nothing at the pass that first lists a tree, and says which pass takes it", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();

		const { told } = await pass(MADE);

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: listed now and left standing; a pass a day after its first listing releases it, its provider told that its work has ended, where it reads the same then.`,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("releases a sealed hypha's tree a day after it first listed it, by the hypha's own release, and logs the take", async () => {
		const { state, asked, path, journey } = await sealedWithATreeLeft((input) =>
			input.say?.(KEPT),
		);
		await pass(MADE);

		const { told, logged } = await pass(MADE + LISTED_FIRST_MS);

		expect(
			asked.map((input) => [input.path, input.ended, input.force]),
		).toEqual([[path, true, undefined]]);
		expect(standing(path)).toBe("gone");
		expect(listedBy(state.questDir)).toEqual([]);
		expect(logged).toEqual([
			{ hyphaTreeAsked: path, hypha: state.questId, why: "sealed", mb: 5 },
			{ hyphaTreeReleased: path, hypha: state.questId },
		]);
		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: released.`,
		);
		expect(
			times(journey(), `Pruning the tree at ${path}: ${KEPT}.`),
			"times the Journey keeps what its provider said",
		).toBe(1);
		expect(journey()).toContain(
			`The machine's sweep released the tree at ${path}, since the hypha is sealed.`,
		);
	});

	it("leaves a tree its provider refuses, says why, and asks again at a later pass", async () => {
		const { state, asked, path } = await sealedWithATreeLeft(() => {
			throw new Error(
				"It holds 3 commits no remote has. Push them, then release it again.",
			);
		});
		await pass(MADE);

		const { told, logged } = await pass(MADE + LISTED_FIRST_MS);
		await pass(MADE + 2 * LISTED_FIRST_MS);

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: stays, since its provider refused it: It holds 3 commits no remote has. Push them, then release it again.`,
		);
		expect(logged.at(-1)).toEqual({
			hyphaTreeKept: path,
			hypha: state.questId,
			why: "It holds 3 commits no remote has. Push them, then release it again.",
		});
		expect(standing(path)).toBe("stands");
		expect(listedBy(state.questDir)).toEqual([path]);
		expect(asked).toHaveLength(2);
	});

	it("releases a live hypha's tree once the hypha has had no live cell for seven days", async () => {
		const { id, asked, path } = await liveWithATree();
		await pass(A_WEEK_ON);

		const { told } = await pass(A_WEEK_ON + LISTED_FIRST_MS);

		expect(asked.map((input) => [input.path, input.ended])).toEqual([
			[path, true],
		]);
		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${id}, which has had no live cell for seven days: released.`,
		);
	});

	it("neither lists nor takes a live hypha's tree inside the seven days", async () => {
		const { asked, path } = await liveWithATree();

		const { told } = await pass(MADE + SESSIONLESS_HYPHA_MS - 60_000);

		expect(told.filter((line) => line.includes(path))).toEqual([]);
		expect(asked).toEqual([]);
	});

	it("keeps a live hypha's tree while a cell on any machine says it extends the hypha", async () => {
		const { id, asked, path } = await liveWithATree();
		const present = { presences: () => [{ quest: id }] };
		await pass(A_WEEK_ON, { sight: present });

		const { told } = await pass(A_WEEK_ON + LISTED_FIRST_MS, {
			sight: present,
		});

		expect(told.filter((line) => line.includes(path))).toEqual([]);
		expect(asked).toEqual([]);
	});

	it("keeps a live hypha's tree while a cell relayed past another link stands at the hypha's address", async () => {
		const { id, asked, path } = await liveWithATree();
		const relayed = {
			presences: () => [{ addresses: [id.slice(id.lastIndexOf("-") + 1)] }],
		};
		await pass(A_WEEK_ON, { sight: relayed });

		const { told } = await pass(A_WEEK_ON + LISTED_FIRST_MS, {
			sight: relayed,
		});

		expect(told.filter((line) => line.includes(path))).toEqual([]);
		expect(asked).toEqual([]);
	});

	it("keeps a sealed hypha's tree while a cell says it extends the hypha, its sealing perhaps undone elsewhere", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		const present = { presences: () => [{ quest: state.questId ?? "" }] };
		await pass(MADE, { sight: present });

		const { told } = await pass(MADE + LISTED_FIRST_MS, { sight: present });

		expect(told.filter((line) => line.includes(path))).toEqual([]);
		expect(asked).toEqual([]);
	});

	it("takes nothing, and says why, where the cells present can't be read", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			sight: {
				presences: () => {
					throw new Error("EACCES: permission denied, scandir");
				},
			},
		});

		expect(told).toEqual([
			"hypha trees: this machine took none, since the cells present on its mesh couldn't be read: EACCES: permission denied, scandir; a pass once that is mended judges them.",
		]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("leaves a tree whose provider couldn't be told its work has ended, where a sealing would ask a plain release", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		machine.stands = () => "the machine's processes couldn't be read";

		const { told } = await pass(MADE + LISTED_FIRST_MS);

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: stays, since its provider couldn't be told that its work has ended: the machine's processes couldn't be read.`,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing, and says why, where this machine's node can't be asked", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			sight: { node: async () => undefined },
		});

		expect(told).toEqual([
			"hypha trees: this machine took none, since its node didn't answer, and it alone says which cells live on other machines; a pass once the node answers judges them.",
		]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing, and says why, where a hypha's record can't be read", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		const broken = join(fixture.root, "quests", "QEST-20261101-BROKEN");
		mkdirSync(broken);
		writeFileSync(join(broken, "README.md"), "no front matter\n");

		const { told } = await pass(MADE + LISTED_FIRST_MS);

		expect(told).toHaveLength(1);
		expect(told[0]).toMatch(
			/^hypha trees: this machine took none, since .+; a pass once that is mended judges them\.$/,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("leaves a tree whose record names a provider this sweep doesn't load", async () => {
		const { state, path, provider } = await sealedWithATreeLeft();
		unregisterTreeProvider(provider.id);

		const { told } = await pass(MADE, { listOnly: true });

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: stays, since the provider its record names, recording, isn't among those this sweep loads; \`hypha tree-release\` with its path, from a session on this machine, releases it.`,
		);
	});

	it("leaves a tree a session of another hypha stands in", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		machine.stands = () => ({
			why: "a live session of another hypha stands within it",
			live: true,
		});

		const { told } = await pass(MADE + LISTED_FIRST_MS);

		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: stays, since a live session of another hypha stands within it.`,
		);
		expect(asked).toEqual([]);
	});

	it("stands down between takes, leaving the trees it hasn't reached", async () => {
		const { asked } = await questWithTreesSealed(["one", "two"]);
		await pass(MADE);
		let looks = 0;

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			standsDownFor: async () => {
				looks += 1;
				return looks > 1 ? "a call the person is on" : undefined;
			},
		});

		expect(asked).toHaveLength(1);
		expect(told.at(-1)).toBe(
			"hypha trees: this machine stood down for a call the person is on with 1 tree still to release; a pass after it releases the rest.",
		);
	});

	it("waits between two takes as the sweep's takes are paced", async () => {
		const { asked } = await questWithTreesSealed(["one", "two"]);
		await pass(MADE);
		const waits: number[] = [];

		await pass(MADE + LISTED_FIRST_MS, {
			between: async () => {
				waits.push(asked.length);
			},
		});

		expect(asked).toHaveLength(2);
		expect(waits).toEqual([1]);
	});

	it("lists a tree anew, and waits its day again, where the list it kept can't be read", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const kept = join(fixture.root, "hypha-trees-listed.json");
		await pass(MADE);
		writeFileSync(kept, "{ not json");

		await pass(MADE + LISTED_FIRST_MS);

		expect(asked).toEqual([]);
		expect(JSON.parse(readFileSync(kept, "utf8"))).toEqual({
			[path]: MADE + LISTED_FIRST_MS,
		});
	});

	it("takes nothing where it can't write down what it would release", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const flat = join(fixture.root, "no-folder");
		writeFileSync(flat, "");
		const listedAt = join(flat, "hypha-trees-listed.json");
		await pass(MADE, { listedAt });

		const { told } = await pass(MADE + LISTED_FIRST_MS, { listedAt });

		expect(told).toHaveLength(1);
		expect(told[0]).toMatch(
			/^hypha trees: this machine took none, since the list of what it would release couldn't be written at .+; a pass once that is mended judges them\.$/,
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("releases nothing where the clock reads earlier than a tree's first listing", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE + 3 * LISTED_FIRST_MS);

		await pass(MADE);

		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});
});

/** A sealed hypha with a tree for each of `names` left standing, nobody within them now. */
async function questWithTreesSealed(names: readonly string[]) {
	const made = await questWithTrees(undefined, names);
	for (const name of names) {
		await made.attach(`sess-${name}`, join(fixture.root, name));
	}
	succeeded(await made.seal("conclude"));
	for (const name of names) {
		succeeded(
			await made.act({ action: "session-detach", sessionId: `sess-${name}` }),
		);
	}
	return made;
}
