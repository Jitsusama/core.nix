import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { answered } from "../../../../extensions/quest-workflow/wiring/tool.ts";
import type {
	ReleaseTreeInput,
	TreeProvider,
} from "../../../../lib/core/tree/index.ts";
import {
	clearTreeProviders,
	registerTreeProvider,
} from "../../../../lib/core/tree/index.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { harnessLogPath } from "../../../../lib/internal/quest/documents/harness-log.ts";
import { addTreeToQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { displayPath } from "../../../../lib/ui/path.ts";
import { markingNode } from "../../../lib/mesh/support/marking-node.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { until } from "../../../support/until.ts";
import { createEnvGuard } from "../_helpers.ts";

// Which tree a verb acts on. A prune deletes a working tree, so a verb
// that lands on a tree nobody named is a destructive bug, not an
// inconvenience: a mistyped path, or a path passed the way every other
// verb takes one, used to fall through to the quest's first tree.

// This machine is osprey, the one the cases call here, whatever the
// machine running them is named: a record naming kestrel is another's.
vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	hostname: () => "osprey",
}));

/** The way on a refused release of kestrel's tree at `path` ends with. */
const carriedAsks = (path: string) =>
	`, which a session carried from kestrel asks of it by tree-release with machine: "kestrel" and cwd: "${path}", its path there; machine alone asks it of every tree the carry left`;

let tmpRoot: string;

function fakeCtx(cwd: string) {
	return {
		cwd,
		sessionManager: { getSessionId: () => "sess-1" },
	} as unknown as Parameters<typeof handle>[2];
}

const envGuard = createEnvGuard();

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "tree-target-"));
	clearTreeProviders();
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	clearTreeProviders();
	envGuard.leave();
});

interface Recorder {
	pruned: string[];
	expanded: Array<{ path: string; zone: string }>;
}

/** A provider that records what it was asked, and takes a tree's folder. */
function recordingProvider(): Recorder {
	const seen: Recorder = { pruned: [], expanded: [] };
	const provider: TreeProvider & {
		expand: (input: { path: string; zone: string }) => Promise<void>;
	} = {
		id: "recording",
		priority: 100,
		appliesTo: () => true,
		create: async () => ({ path: "", providerId: "recording" }),
		release: async ({ path }) => {
			seen.pruned.push(path);
			rmSync(path, { recursive: true, force: true });
		},
		expand: async (input) => {
			seen.expanded.push(input);
		},
	};
	registerTreeProvider(provider);
	return seen;
}

/** A loaded quest holding a tree at each of these paths. */
async function questWithTrees(paths: string[]) {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const created = await handle(state, fakePi(), fakeCtx(tmpRoot), {
		action: "create",
		title: "Several Trees",
	});
	if (!created.ok) throw new Error(created.guidance);
	for (const path of paths) {
		addTreeToQuest(state.questDir ?? "", {
			path,
			providerId: "recording",
			repoRoot: path,
			origin: "scaffolded",
		});
	}
	return state;
}

function treesOn(state: { questDir: string | null }): string[] {
	const readme = readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
	return (parseQuestFrontMatter(readme)?.frontMatter.trees ?? []).map(
		(t) => t.path,
	);
}

describe("the tree a prune acts on", () => {
	it("is the one its cwd names, as tree-adopt takes a path", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: second,
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.pruned).toEqual([second]);
		expect(treesOn(state)).toEqual([first]);
	});

	it("is the one holding a path inside it", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: join(second, "src", "lib"),
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.pruned).toEqual([second]);
	});

	it("is found from the tilde form a listing prints", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const home = join(homedir(), ".tree-target-never-created", "second");
		const state = await questWithTrees([first, home]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: "~/.tree-target-never-created/second",
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.pruned).toEqual([home]);
	});

	it("is refused, not guessed, when the path names no tree", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: join(tmpRoot, "third"),
		});

		expect(result).toMatchObject({ ok: false });
		expect(seen.pruned).toEqual([]);
		expect(treesOn(state)).toEqual([first, second]);
		if (!result.ok) {
			// As the tool writes a path, which a temporary folder under the
			// home folder, a session's on a hypha, shortens.
			expect(result.guidance).toContain(displayPath(first));
			expect(result.guidance).toContain(displayPath(second));
		}
	});

	it("is refused, not guessed, when none is named and there are several", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
		});

		expect(result).toMatchObject({ ok: false });
		expect(seen.pruned).toEqual([]);
		if (!result.ok) expect(result.guidance).toMatch(/cwd/);
	});

	it("is the only one, when none is named and there is one", async () => {
		const seen = recordingProvider();
		const only = join(tmpRoot, "only");
		const state = await questWithTrees([only]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.pruned).toEqual([only]);
	});

	it("is the deepest, when one tree sits inside another", async () => {
		const seen = recordingProvider();
		const outer = join(tmpRoot, "repo");
		const inner = join(outer, ".worktrees", "feature");
		const state = await questWithTrees([outer, inner]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: join(inner, "src"),
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.pruned).toEqual([inner]);
	});
});

/** The quest's tree records, each as its path and the machine it names. */
function recordsOn(state: { questDir: string | null }): string[] {
	const readme = readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
	return (parseQuestFrontMatter(readme)?.frontMatter.trees ?? []).map(
		(t) => `${t.path} on ${t.host}`,
	);
}

/** The paths of the trees the quest notes a release was blocked on. */
function blockedOn(state: { questDir: string | null }): string[] {
	const readme = readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
	return (parseQuestFrontMatter(readme)?.frontMatter.pendingPrune ?? []).map(
		(one) => one.path,
	);
}

/**
 * A loaded quest whose record of the tree at `path` names each of
 * `hosts`, as a quest moved between machines reads where its tree's
 * path is the same on each.
 */
async function questRecordedOn(
	path: string,
	hosts: string[],
	origin?: "scaffolded" | "adopted",
) {
	const state = await questWithTrees([]);
	for (const host of hosts) {
		addTreeToQuest(state.questDir ?? "", {
			path,
			providerId: "recording",
			repoRoot: path,
			host,
			...(origin ? { origin } : {}),
		});
	}
	return state;
}

/** A provider that does `releasing` with each release, then takes the folder. */
function releasingProvider(
	releasing: (input: ReleaseTreeInput) => void,
): ReleaseTreeInput[] {
	const asked: ReleaseTreeInput[] = [];
	registerTreeProvider({
		id: "recording",
		priority: 100,
		appliesTo: () => true,
		create: async () => ({ path: "", providerId: "recording" }),
		release: async (input) => {
			asked.push(input);
			releasing(input);
			rmSync(input.path, { recursive: true, force: true });
		},
	});
	return asked;
}

/** What a moved tree is told in place of an offer of force. */
const NO_FORCE =
	"Force isn't taken for it: the hypha's record of it names another machine, kestrel, so only its path says the folder here is the tree it cut.";

describe("a tree the quest cut whose record names other machines only", () => {
	it("is released where its folder stands here, and the other machines' records stay", async () => {
		const seen = recordingProvider();
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(
			moved,
			["kestrel", "skiff", "tern"],
			"scaffolded",
		);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
		});

		expect(result).toMatchObject({
			ok: true,
			message: `Tree at ${displayPath(moved)} released from this machine, where its folder stood with no record of this machine's. The hypha's records of it on kestrel, skiff and tern stay, each for its own machine alone to drop, though the folder each names may no longer stand there.`,
			details: { path: moved, recordedOn: ["kestrel", "skiff", "tern"] },
		});
		expect(seen.pruned).toEqual([moved]);
		expect(recordsOn(state)).toEqual([
			`${moved} on kestrel`,
			`${moved} on skiff`,
			`${moved} on tern`,
		]);
		expect(
			readFileSync(harnessLogPath(state.questDir ?? ""), "utf8"),
			"the harness log says what went and what stays",
		).toContain(
			`Released tree at ${moved} from this machine; the hypha's records of it on kestrel, skiff and tern stay, each for its own machine alone to drop, though the folder each names may no longer stand there.`,
		);
	});

	it("is the only tree, when none is named", async () => {
		const seen = recordingProvider();
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
		});

		expect(result).toMatchObject({
			ok: true,
			message: `Tree at ${displayPath(moved)} released from this machine, where its folder stood with no record of this machine's. The hypha's record of it on kestrel stays, for kestrel alone to drop, though the folder it names may no longer stand there.`,
		});
		expect(seen.pruned).toEqual([moved]);
		expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
	});

	it("has what its provider said of it in the answer", async () => {
		releasingProvider((input) => input.say?.("kept its commits in /kept"));
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
		});

		expect(result).toMatchObject({
			ok: true,
			message: expect.stringMatching(
				/may no longer stand there\. Pruning the tree at .*moved: kept its commits in \/kept\.$/,
			),
		});
	});

	it("is not released by force, which its provider is never asked for", async () => {
		const seen = recordingProvider();
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
			force: true,
		});

		expect(result).toMatchObject({
			ok: false,
			guidance: `⊘ Tree at ${displayPath(moved)} isn't released by force: the hypha's record of it names another machine, kestrel, so only its path says the folder here is the tree it cut. Release it without force, which takes a tree with nothing in it to lose. Record and push the work it holds and release it again, or leave it standing for the machine's sweep of trees to take by its own rules.`,
		});
		expect(seen.pruned).toEqual([]);
		expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
	});

	it("stays where its provider refuses it, as over a change, with no force offered, and goes once that is mended", async () => {
		let changed = true;
		const asked = releasingProvider(() => {
			if (changed) throw new Error("The tree holds uncommitted changes.");
		});
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
		});

		expect(result).toMatchObject({
			ok: false,
			guidance: `⊘ Tree release blocked: The tree holds uncommitted changes. Record and push the work it holds and release it again, or leave it standing for the machine's sweep of trees to take by its own rules. ${NO_FORCE}`,
		});
		expect(asked.map((input) => [input.force, input.ended])).toEqual([
			[false, undefined],
		]);
		expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
		expect(blockedOn(state)).toEqual([moved]);

		changed = false;
		const again = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
		});

		expect(again).toMatchObject({ ok: true });
		expect(blockedOn(state)).toEqual([]);
		expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
	});

	it("is released, and no longer blocked, where its provider fails once its folder has gone", async () => {
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");
		let held = true;
		releasingProvider(({ path }) => {
			if (held) throw new Error("The tree holds uncommitted changes.");
			rmSync(path, { recursive: true });
			throw new Error("Its branch couldn't be deleted.");
		});
		const release = () =>
			handle(state, fakePi(), fakeCtx(tmpRoot), {
				action: "tree-release",
				cwd: moved,
			});
		await release();
		expect(blockedOn(state)).toEqual([moved]);
		held = false;

		const result = await release();

		expect(result).toMatchObject({
			ok: true,
			message: `Tree at ${displayPath(moved)} released from this machine, where its folder stood with no record of this machine's. The hypha's record of it on kestrel stays, for kestrel alone to drop, though the folder it names may no longer stand there. Its provider failed once the folder had gone: Its branch couldn't be deleted.`,
		});
		expect(blockedOn(state)).toEqual([]);
		expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
	});

	it("stays while a session of the quest stands within it", async () => {
		const seen = recordingProvider();
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");
		const within = {
			cwd: moved,
			sessionManager: { getSessionId: () => "sess-within" },
		} as unknown as Parameters<typeof handle>[2];
		const attached = await handle(state, fakePi(), within, {
			action: "session-attach",
			cwd: moved,
		});
		expect(attached).toMatchObject({ ok: true });

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: moved,
		});

		expect(result).toMatchObject({
			ok: false,
			guidance: `⊘ Tree at ${displayPath(moved)} is kept by the session attached within it: sess-within. Once it has ended, run \`tree-release\` on the tree from a session outside it; \`session-detach\` with its id takes off the record of an attached one that is already gone. ${NO_FORCE}`,
		});
		expect(seen.pruned).toEqual([]);
	});

	it("is refused where no folder stands here, as another machine's", async () => {
		const seen = recordingProvider();
		const away = join(tmpRoot, "away");
		const state = await questRecordedOn(away, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: away,
			force: true,
		});

		expect(result).toMatchObject({
			ok: false,
			guidance: `⊘ Tree at ${displayPath(away)} is on kestrel, not this machine; only kestrel can release it${carriedAsks(away)}.`,
		});
		expect(seen.pruned).toEqual([]);
		expect(recordsOn(state)).toEqual([`${away} on kestrel`]);
	});

	it("is asked of that machine through this one's node where the release names it, and nothing here changes", async () => {
		const seen = recordingProvider();
		const away = join(tmpRoot, "away");
		const state = await questRecordedOn(away, ["kestrel"], "scaffolded");
		const socket = join(tmpRoot, "node.sock");
		const node = await markingNode(socket, () =>
			JSON.stringify({
				Ok: { Settled: { trees: [{ path: away, did: "let go" }], let: 1 } },
			}),
		);
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", socket);

		const result = await answered(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			machine: "kestrel",
			cwd: away,
		}).finally(() => {
			vi.unstubAllEnvs();
			return node.close();
		});

		expect(result).toMatchObject({
			ok: true,
			message: `kestrel judged 1 tree this session's carry left there: 1 let go.\n  ${away}: let go`,
		});
		expect(node.heard).toEqual([
			[{ Settle: { machine: "kestrel", tree: away } }],
		]);
		expect(seen.pruned).toEqual([]);
		expect(recordsOn(state)).toEqual([`${away} on kestrel`]);
	});

	it("holds no other call of the tool while that machine's node is yet to answer", async () => {
		const state = await questRecordedOn(
			join(tmpRoot, "away"),
			["kestrel"],
			"scaffolded",
		);
		const socket = join(tmpRoot, "node.sock");
		const node = await markingNode(socket, () => undefined);
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", socket);
		const stopping = new AbortController();

		const asking = answered(
			state,
			fakePi(),
			fakeCtx(tmpRoot),
			{ action: "tree-release", machine: "kestrel" },
			stopping.signal,
		);
		await until("the node to take the ask", () => node.heard[0]?.length === 1);
		const listed = await answered(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-list",
		});
		stopping.abort();
		const asked = await asking.finally(() => {
			vi.unstubAllEnvs();
			return node.close();
		});

		expect(listed.ok, "a listing made while the ask waited").toBe(true);
		expect(asked).toMatchObject({
			ok: false,
			guidance:
				"⊘ This ask was stopped after this machine's node took it, so kestrel may be settling yet; ask again, which says what became of each tree.",
		});
	});

	it.each([
		["adopted", "adopted" as const],
		["unmarked", undefined],
	])(
		"is refused where the quest's record of it is %s, though its folder stands here",
		async (_kind, origin) => {
			const seen = recordingProvider();
			const moved = join(tmpRoot, "moved");
			mkdirSync(moved);
			const state = await questRecordedOn(moved, ["kestrel"], origin);

			const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
				action: "tree-release",
				cwd: moved,
				force: true,
			});

			expect(result).toMatchObject({
				ok: false,
				guidance: `⊘ Tree at ${displayPath(moved)} is on kestrel, not this machine; only kestrel can release it${carriedAsks(moved)}.`,
			});
			expect(seen.pruned).toEqual([]);
			expect(recordsOn(state)).toEqual([`${moved} on kestrel`]);
		},
	);

	it("is released as this machine's own where a record of this machine's names its path too, the only one dropped", async () => {
		const seen = recordingProvider();
		const both = join(tmpRoot, "both");
		mkdirSync(both);
		const state = await questRecordedOn(
			both,
			["kestrel", "osprey"],
			"scaffolded",
		);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: both,
		});

		expect(result).toMatchObject({
			ok: true,
			message: `Tree at ${displayPath(both)} released.`,
		});
		expect(seen.pruned).toEqual([both]);
		expect(recordsOn(state)).toEqual([`${both} on kestrel`]);
	});

	it("is not expanded from here", async () => {
		const seen = recordingProvider();
		const moved = join(tmpRoot, "moved");
		mkdirSync(moved);
		const state = await questRecordedOn(moved, ["kestrel"], "scaffolded");

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-expand",
			cwd: moved,
			ref: "system/longshore",
		});

		expect(result).toMatchObject({
			ok: false,
			guidance: `⊘ Tree at ${displayPath(moved)} is on kestrel, not this machine; only kestrel can expand it.`,
		});
		expect(seen.expanded).toEqual([]);
	});
});

describe("the tree an expand acts on", () => {
	it("is the one its cwd names", async () => {
		const seen = recordingProvider();
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-expand",
			cwd: second,
			ref: "system/longshore",
		});

		expect(result).toMatchObject({ ok: true });
		expect(seen.expanded).toEqual([{ path: second, zone: "system/longshore" }]);
	});

	it("reaches the provider that made the tree, not whichever wins today", async () => {
		const expanded: string[] = [];
		registerTreeProvider({
			id: "recording",
			priority: 100,
			appliesTo: () => false,
			create: async () => ({ path: "", providerId: "recording" }),
			release: async () => {},
			expand: async ({ path }: { path: string }) => {
				expanded.push(path);
			},
		} as TreeProvider);
		registerTreeProvider({
			id: "wrong",
			priority: 1,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "wrong" }),
			release: async () => {},
		});
		const only = join(tmpRoot, "only");
		const state = await questWithTrees([only]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-expand",
			ref: "system/longshore",
		});

		expect(result).toMatchObject({ ok: true });
		expect(expanded).toEqual([only]);
	});

	it("is refused, not guessed, when none is named and there are several", async () => {
		const seen = recordingProvider();
		const state = await questWithTrees([
			join(tmpRoot, "first"),
			join(tmpRoot, "second"),
		]);

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-expand",
			ref: "system/longshore",
		});

		expect(result).toMatchObject({ ok: false });
		expect(seen.expanded).toEqual([]);
	});
});

describe("quest calls in one parallel batch", () => {
	it("run one at a time, so two prunes of one tree prune it once", async () => {
		// Pi runs the calls of one assistant message concurrently. Two
		// prunes that each read the quest, then awaited the provider,
		// both found the tree still listed and both removed it; the
		// loser's failure was then recorded as a blocked prune against a
		// tree that was already gone.
		let release: () => void = () => {};
		const gate = new Promise<void>((resolve) => {
			release = resolve;
		});
		const pruned: string[] = [];
		registerTreeProvider({
			id: "recording",
			priority: 100,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "recording" }),
			release: async ({ path }) => {
				pruned.push(path);
				await gate;
			},
		});
		const only = join(tmpRoot, "only");
		const state = await questWithTrees([only, join(tmpRoot, "other")]);

		const a = handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: only,
		});
		const b = handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: only,
		});
		await until("the first prune is in the provider", () => pruned.length > 0);
		// Proving the second waits its turn: a prune let past the lock would
		// reach the provider within these few ticks.
		await new Promise((resolve) => setTimeout(resolve, 20));
		release();
		const [first, second] = await Promise.all([a, b]);

		expect(pruned).toEqual([only]);
		expect(first).toMatchObject({ ok: true });
		expect(second).toMatchObject({ ok: false });
	});

	it("lets a call stopped while it waits leave without running", async () => {
		let release: () => void = () => {};
		const gate = new Promise<void>((resolve) => {
			release = resolve;
		});
		const pruned: string[] = [];
		registerTreeProvider({
			id: "recording",
			priority: 100,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "recording" }),
			release: async ({ path }) => {
				pruned.push(path);
				await gate;
			},
		});
		const first = join(tmpRoot, "first");
		const second = join(tmpRoot, "second");
		const state = await questWithTrees([first, second]);

		const holding = handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			cwd: first,
		});
		const controller = new AbortController();
		const waiting = handle(
			state,
			fakePi(),
			fakeCtx(tmpRoot),
			{ action: "tree-release", cwd: second },
			controller.signal,
		);
		controller.abort();
		await expect(waiting).rejects.toMatchObject({ name: "AbortError" });
		release();
		expect(await holding).toMatchObject({ ok: true });
		expect(pruned).toEqual([first]);
		expect(treesOn(state)).toEqual([second]);
	});
});
