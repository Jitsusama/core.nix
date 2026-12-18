/**
 * The machine's sweep of the trees of hyphae nobody will come back to:
 * a tree a hypha cut here is released, by that hypha's own release,
 * once the hypha is sealed or has had no live cell for seven days, and
 * only by a pass after the one that first listed it, its node asked as
 * a sweep outside every hold is answered.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import {
	type EndedTreesAsking,
	endedTreesPass,
	LISTED_FIRST_MS,
} from "../../../../extensions/quest-workflow/sessions/ended-trees-swept.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { unregisterTreeProvider } from "../../../../lib/core/tree/index.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../../lib/core/work/sweep-numbers.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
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

/** The reader the system's own profile holds, as these cases name it. */
const READER = "/run/current-system/sw/bin/mycelium";

/** A session whose presence file a case leaves torn. */
const TORN = "01a24551-25de-7528-af05-ab00eba482f1";

/** An end as a node that watched a session leave notes it. */
const WATCHED_END = { is: "ended", by: ["seat", "spoke"] };

/** What a pass said, what it wrote to the sweep's log, and each run of the node's reader. */
interface Heard {
	told: string[];
	logged: Record<string, unknown>[];
	asked: string[][];
}

/** What a case says of one pass beside what the pass itself is asked with. */
interface Over extends Partial<EndedTreesAsking> {
	sight?: Partial<EndedTreesAsking["sight"]>;
	/** How the node says a session stands, by its id; `unknown` of any other. */
	stands?: Record<string, unknown>;
	/** What the node's reader ends as, where it fails. */
	fails?: { code: number; stderr: string };
}

/** The worker socket the cases' machine lays, in the folder it lays them in. */
const workerSocket = () => join(fixture.root, "workers", "work-worker.sock");

/** Where the cases keep the file that holds a machine's passes to listing. */
const holdFile = () => join(fixture.root, "hypha-trees-list-only");

/**
 * One pass at `now`, as a sweep's unit runs it: its environment names
 * no realm, the machine lays one worker socket, the node's reader
 * answers `unknown` of every session, and no cell is present, unless
 * `over` says.
 */
async function pass(
	now: number,
	{ stands = {}, fails, ...over }: Over = {},
): Promise<Heard> {
	const heard: Heard = { told: [], logged: [], asked: [] };
	clearDiscoveryCache();
	mkdirSync(join(fixture.root, "workers"), { recursive: true });
	writeFileSync(workerSocket(), "");
	const exec: Exec = async (command, args) => {
		heard.asked.push([command, ...args]);
		if (fails) return { code: fails.code, stdout: "", stderr: fails.stderr };
		const ids = args.slice(args.indexOf("--") + 1);
		const said = ids.map((id) => [id, stands[id] ?? { is: "unknown" }]);
		return {
			code: 0,
			stdout: JSON.stringify(Object.fromEntries(said)),
			stderr: "",
		};
	};
	await endedTreesPass({
		questsRoot: join(fixture.root, "quests"),
		listOnly: false,
		tell: (line) => heard.told.push(line),
		log: (line) => heard.logged.push(line),
		listedAt: join(fixture.root, "hypha-trees-listed.json"),
		heldAt: holdFile(),
		env: {
			XDG_RUNTIME_DIR: fixture.root,
			XDG_STATE_HOME: join(fixture.root, "names-no-realm"),
		},
		frees: () => undefined,
		...over,
		sight: {
			now: () => now,
			node: {
				reader: () => READER,
				workers: join(fixture.root, "workers"),
				exec,
			},
			presences: () => [],
			unread: () => [],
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
			{ hyphaTreeReleased: path, hypha: state.questId, said: [KEPT] },
		]);
		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: released; its provider said: ${KEPT}.`,
		);
		expect(
			times(journey(), `Pruning the tree at ${path}: ${KEPT}.`),
			"times the Journey keeps what its provider said",
		).toBe(1);
		expect(journey()).toContain(
			`The machine's sweep released the tree at ${path}, since the hypha is sealed. Its provider said: ${KEPT}.`,
		);
	});

	it("says in the hypha's Journey, in the one line of the take, each thing its provider said it kept and where", async () => {
		const stash = "kept 2 changed files as refs/kept/its-tree";
		const { path, journey } = await sealedWithATreeLeft((input) => {
			input.say?.(KEPT);
			input.say?.(stash);
		});
		await pass(MADE);

		const { logged } = await pass(MADE + LISTED_FIRST_MS);

		expect(journey()).toContain(
			`The machine's sweep released the tree at ${path}, since the hypha is sealed. Its provider said: ${KEPT}; ${stash}.`,
		);
		expect(logged.at(-1)).toMatchObject({ said: [KEPT, stash] });
	});

	it("says in the hypha's Journey that its provider said nothing, where it kept nothing aside", async () => {
		const { state, path, journey } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told, logged } = await pass(MADE + LISTED_FIRST_MS);

		expect(journey()).toContain(
			`The machine's sweep released the tree at ${path}, since the hypha is sealed. Its provider said nothing of keeping any of it aside.`,
		);
		expect(told).toContain(
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: released.`,
		);
		expect(logged.at(-1)).toEqual({
			hyphaTreeReleased: path,
			hypha: state.questId,
			said: [],
		});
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

	it("asks its node how sessions stand, by the system's reader at the worker socket, telling it the socket's realm, as a sweep outside every hold is answered", async () => {
		const { asked: released, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { asked } = await pass(MADE + LISTED_FIRST_MS);

		expect(asked.map((ran) => ran.slice(0, 8))).toEqual([
			[
				READER,
				"stands",
				"--socket",
				workerSocket(),
				"--realm=work",
				"-o",
				"json",
				"--",
			],
		]);
		expect(
			asked[0]?.slice(8),
			"the ids asked of, so the ask is never of none",
		).toHaveLength(1);
		expect(released.map((input) => input.path)).toEqual([path]);
	});

	it("takes nothing, and says why in the reader's words, where its node doesn't say how sessions stand", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			fails: { code: 1, stderr: "this process runs in no hold here\n" },
		});

		expect(told).toEqual([
			`hypha trees: this machine took none, since its node gave no word of how sessions stand, and it alone says which cells live on other machines: the node at ${workerSocket()} didn't say how sessions stand (exit 1): this process runs in no hold here; a pass once the node answers judges them.`,
		]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing, and asks no node, where the sweep's check says its word lets nothing go as it would be asked", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);

		const heard = await pass(MADE + LISTED_FIRST_MS, {
			frees: () => "/run/other-worker.sock isn't a socket",
		});

		expect(heard.told).toEqual([
			"hypha trees: this machine took none, since its node gave no word of how sessions stand, and it alone says which cells live on other machines: the node's word lets nothing go here: /run/other-worker.sock isn't a socket; a pass once the node answers judges them.",
		]);
		expect(heard.asked).toEqual([]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes nothing where its runner hands it no check of how the node is asked", async () => {
		const { asked } = await sealedWithATreeLeft();
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, { frees: undefined });

		expect(told).toHaveLength(1);
		expect(told[0]).toContain(
			"its runner handed in no check of how the node is asked",
		);
		expect(asked).toEqual([]);
	});

	it("keeps every tree, naming the file, where a presence file won't parse and its node doesn't say its session ended", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const torn = join(fixture.root, "presence", `${TORN}.json`);
		await pass(MADE, { sight: { unread: () => [torn] } });

		const heard = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [torn] },
			stands: { [TORN]: { is: "runs" } },
		});

		expect(heard.told).toEqual([
			`hypha trees: this machine took none, since the presence file ${torn} holds no presence a reader here reads and its node doesn't say its session ended, so a cell that extends a hypha may stand unseen; a pass once that file reads, or its session is known ended, judges them.`,
		]);
		expect(heard.asked[0]?.slice(8)).toContain(TORN);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("keeps every tree where a presence file won't parse and its node knows nothing of its session", async () => {
		const { asked } = await sealedWithATreeLeft();
		const torn = join(fixture.root, "presence", `${TORN}.json`);
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [torn] },
		});

		expect(told).toHaveLength(1);
		expect(told[0]).toContain(`the presence file ${torn} holds no presence`);
		expect(asked).toEqual([]);
	});

	it("keeps every tree where an end of that session is noted by fewer rules than a node that watched it leave notes", async () => {
		const { asked } = await sealedWithATreeLeft();
		const torn = join(fixture.root, "presence", `${TORN}.json`);
		await pass(MADE);

		const { told } = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [torn] },
			stands: { [TORN]: { is: "ended", by: ["seat"] } },
		});

		expect(told).toHaveLength(1);
		expect(asked).toEqual([]);
	});

	it("keeps every tree where a presence file that won't parse is named for no session's id, and asks no node of it", async () => {
		const { asked } = await sealedWithATreeLeft();
		const odd = join(fixture.root, "presence", "--socket=mine.json");
		await pass(MADE);

		const heard = await pass(MADE + LISTED_FIRST_MS, {
			sight: { unread: () => [odd] },
		});

		expect(heard.told).toHaveLength(1);
		expect(heard.told[0]).toContain(`the presence file ${odd} holds no presence`);
		expect(heard.asked[0]?.slice(8)).toHaveLength(1);
		expect(asked).toEqual([]);
	});

	it("counts the presence files that won't parse beside the first, where there are more", async () => {
		await sealedWithATreeLeft();
		const torn = join(fixture.root, "presence", `${TORN}.json`);
		const other = join(fixture.root, "presence", "other.json");

		const { told } = await pass(MADE, {
			sight: { unread: () => [torn, other] },
		});

		expect(told).toEqual([
			`hypha trees: this machine took none, since the presence file ${torn} holds no presence a reader here reads and its node doesn't say its session ended, and 1 more reads so, so a cell that extends a hypha may stand unseen; a pass once those files read, or their sessions are known ended, judges them.`,
		]);
	});

	it("releases past a presence file that won't parse once its node says it watched that session leave", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		const torn = join(fixture.root, "presence", `${TORN}.json`);
		const ended = {
			sight: { unread: () => [torn] },
			stands: { [TORN]: WATCHED_END },
		};
		await pass(MADE, ended);

		await pass(MADE + LISTED_FIRST_MS, ended);

		expect(asked.map((input) => input.path)).toEqual([path]);
		expect(standing(path)).toBe("gone");
	});

	it("reads which presence files won't parse from the folders of the cells present, a file that reads not among them", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		const folder = join(stateDir("mesh-workflow"), "presence");
		mkdirSync(folder, { recursive: true });
		const whole = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
		writeFileSync(
			join(folder, `${whole}.json`),
			JSON.stringify({ session: whole, addresses: [], groups: [] }),
		);
		const mesh = { sight: { presences: undefined, unread: undefined } };
		await pass(MADE, mesh);
		writeFileSync(join(folder, `${TORN}.json`), '{ "session": ');

		const torn = await pass(MADE + LISTED_FIRST_MS, mesh);
		rmSync(join(folder, `${TORN}.json`));
		await pass(MADE + LISTED_FIRST_MS, mesh);

		expect(torn.told).toHaveLength(1);
		expect(torn.told[0]).toContain(
			`the presence file ${join(folder, `${TORN}.json`)} holds no presence`,
		);
		expect(torn.asked[0]?.slice(8)).toEqual(expect.arrayContaining([TORN]));
		expect(torn.asked[0]?.slice(8)).not.toContain(whole);
		expect(asked.map((input) => input.path)).toEqual([path]);
	});

	it("only lists, writing no list and taking nothing, while the file that holds the machine to listing stands, and says what lifts it", async () => {
		const { state, asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		const kept = join(fixture.root, "hypha-trees-listed.json");
		const before = readFileSync(kept, "utf8");
		writeFileSync(holdFile(), "the disk's owner reads the first list\n");

		const { told, logged } = await pass(MADE + LISTED_FIRST_MS);

		expect(told).toEqual([
			`hypha trees: this machine's pass only lists, writing no list and releasing nothing, while ${holdFile()} stands, which says: the disk's owner reads the first list; a pass once that file is removed lists for a day and then releases.`,
			`hypha tree ${path} (5 MB), of ${state.questId}, which is sealed: would be released, its provider told that its work has ended.`,
			"hypha trees: this machine holds 1 tree of hyphae that are sealed or have had no live cell for seven days, 5 MB counted: this pass released 0, and 0 stay, said above with why.",
		]);
		expect(logged).toEqual([]);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
		expect(readFileSync(kept, "utf8")).toBe(before);
	});

	it("writes no list at a first pass while the machine is held to listing", async () => {
		await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");

		const { told } = await pass(MADE);

		expect(told[0]).toBe(
			`hypha trees: this machine's pass only lists, writing no list and releasing nothing, while ${holdFile()} stands; a pass once that file is removed lists for a day and then releases.`,
		);
		expect(standing(join(fixture.root, "hypha-trees-listed.json"))).toBe(
			"gone",
		);
	});

	it("releases again once that file is removed, a day after the pass that then lists the tree", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");
		await pass(MADE);
		await pass(MADE + LISTED_FIRST_MS);
		rmSync(holdFile());

		await pass(MADE + 2 * LISTED_FIRST_MS);
		const listed = [...asked];
		await pass(MADE + 3 * LISTED_FIRST_MS);

		expect(listed).toEqual([]);
		expect(asked.map((input) => input.path)).toEqual([path]);
	});

	it("only lists where it can't tell whether that file stands", async () => {
		const { asked, path } = await sealedWithATreeLeft();
		await pass(MADE);
		const flat = join(fixture.root, "no-folder");
		writeFileSync(flat, "");
		const heldAt = join(flat, "hypha-trees-list-only");

		const { told } = await pass(MADE + LISTED_FIRST_MS, { heldAt });

		expect(told[0]).toMatch(
			new RegExp(
				`^hypha trees: this machine's pass only lists, writing no list and releasing nothing, since whether ${heldAt} stands couldn't be read \\(.+\\); a pass once it can be read, and no such file stands, lists for a day and then releases\\.$`,
			),
		);
		expect(asked).toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("says a held machine's list as an hourly pass counts it, not walked whole", async () => {
		await sealedWithATreeLeft();
		writeFileSync(holdFile(), "");
		const most: number[] = [];

		await pass(MADE, {
			sight: {
				measured: async (_path, walked) => {
					most.push(walked);
					return { files: 3, bytes: 5 * MIB, more: false };
				},
			},
		});

		expect(most.every((one) => Number.isFinite(one))).toBe(true);
		expect(most).toHaveLength(1);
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
