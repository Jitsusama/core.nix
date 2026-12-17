/**
 * Adopting and expanding a tree the session asked the work tool for.
 *
 * Where the work tool's tree is a clone of its own, as on a cloud
 * machine, git reads it as a repository's main working tree, which
 * `tree-adopt` and `tree-expand` refuse without force as a checkout
 * that may be shared. The session's own is shared with nobody, so it
 * is adopted as any tree is; every other main checkout is still
 * refused, and so is one another hypha tracks.
 *
 * The work tool here cuts each tree as a copy of one repository, so
 * every tree it cuts is a main working tree.
 */

import { cpSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	clearTreeProviders,
	registerBuiltinTreeProviders,
	registerTreeProvider,
	type TreeProvider,
} from "../../../../lib/core/tree/index.ts";
import type { HeldTree } from "../../../../lib/core/work/broker.ts";
import { WORK_READY, WORK_REQUEST } from "../../../../lib/core/work/events.ts";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { addTreeToQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { treeRecordDir } from "../../../../lib/internal/work-records.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { git } from "../../../support/git-fixture.ts";
import { HEADLESS } from "../../support/review-extension.ts";
import {
	checkout,
	cut,
	REPO,
	scratchDir,
	work,
	workedPi,
} from "../../work-integration/worked.ts";
import { fakeCtx, refused, succeeded } from "../_helpers.ts";

/** What the guard says of a main checkout it will not adopt unforced. */
const MAIN_CHECKOUT = "is a repository's main working tree";

/** The session both tools are called in. */
const session = (): string => HEADLESS.sessionManager.getSessionId();

/** A hypha this session extends, beside every other of the test's. */
async function hypha(title: string) {
	const state = createQuestState({ questsRoot: join(scratchDir(), "quests") });
	succeeded(await ask(state, { action: "create", title }));
	return state;
}

/** Ask the hypha tool, on the pi the work tool is registered on. */
function ask(
	state: ReturnType<typeof createQuestState>,
	params: Parameters<typeof handle>[3],
) {
	return handle(state, workedPi(), fakeCtx(scratchDir(), session()), params);
}

/** The paths of the trees a hypha tracks. */
function treesOf(state: ReturnType<typeof createQuestState>): string[] {
	const readme = readFileSync(join(state.questDir ?? "", "README.md"), "utf8");
	return (parseQuestFrontMatter(readme)?.frontMatter.trees ?? []).map(
		(tree) => tree.path,
	);
}

/**
 * A copy of the repository the work tool's records say another session
 * asked for: a process that is not this one, started at another time.
 */
function anothersTree(): string {
	const path = join(scratchDir(), "others", "theirs");
	mkdirSync(join(scratchDir(), "others"), { recursive: true });
	cpSync(checkout(), path, { recursive: true });
	const record: HeldTree = {
		identity: { key: "worktree-others-theirs", shareable: false },
		path,
		providerId: "copying",
		owners: [{ pid: process.pid, startedAt: 1 }],
	};
	createTreeMemory(treeRecordDir()).remember(record);
	return path;
}

/** Have the hypha tool's provider expand by recording what it was asked. */
function recordingExpands(): Array<{ path: string; zone: string }> {
	const seen: Array<{ path: string; zone: string }> = [];
	registerTreeProvider({
		id: "recording",
		// Ahead of the built-in git-worktree's 100: the lowest wins.
		priority: 1,
		appliesTo: () => true,
		create: async () => ({ path: "", providerId: "recording" }),
		release: async () => {},
		expand: async (input: { path: string; zone: string }) => {
			seen.push(input);
		},
	} as TreeProvider);
	return seen;
}

beforeEach(() => {
	clearTreeProviders();
	registerBuiltinTreeProviders();
});

afterEach(() => {
	clearTreeProviders();
});

describe("tree-adopt of a main working tree the work tool cut", () => {
	it("adopts the one this session asked for, without force", async () => {
		const { path } = await cut();
		const state = await hypha("Adopt Its Own");

		const result = succeeded(
			await ask(state, { action: "tree-adopt", cwd: path }),
		);

		expect(result.message).toContain("Adopted tree at");
		expect(treesOf(state)).toEqual([path]);
	});

	it("adopts it from a folder inside it", async () => {
		const { path } = await cut();
		mkdirSync(join(path, "deep", "inside"), { recursive: true });
		const state = await hypha("Adopt From Inside");

		succeeded(
			await ask(state, {
				action: "tree-adopt",
				cwd: join(path, "deep", "inside"),
			}),
		);

		expect(treesOf(state)).toEqual([path]);
	});

	it("still refuses one another session asked for", async () => {
		await cut();
		const theirs = anothersTree();
		const state = await hypha("Refuse Another's");

		const result = refused(
			await ask(state, { action: "tree-adopt", cwd: theirs }),
		);

		expect(result.guidance).toContain(MAIN_CHECKOUT);
		expect(treesOf(state)).toEqual([]);
	});

	it("still refuses a checkout the work tool never cut", async () => {
		await cut();
		const state = await hypha("Refuse a Checkout");

		const result = refused(
			await ask(state, { action: "tree-adopt", cwd: checkout() }),
		);

		expect(result.guidance).toContain(MAIN_CHECKOUT);
	});

	it("still refuses a snapshot, though this session pinned it", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");
		const { details } = await work({
			action: "snapshot",
			repo: REPO,
			purpose: "read",
			commit,
		});
		const state = await hypha("Refuse a Snapshot");

		const result = refused(
			await ask(state, { action: "tree-adopt", cwd: String(details.path) }),
		);

		expect(result.guidance).toContain(MAIN_CHECKOUT);
	});

	it("still refuses this session's own that another hypha tracks", async () => {
		const { path } = await cut();
		const other = await hypha("Tracks It Already");
		addTreeToQuest(other.questDir ?? "", {
			path,
			repoRoot: path,
			providerId: "git-worktree",
			origin: "adopted",
		});
		const state = await hypha("Refuse the Tracked");

		const result = refused(
			await ask(state, { action: "tree-adopt", cwd: path }),
		);

		expect(result.guidance).toContain("is already tracked by");
		expect(treesOf(state)).toEqual([]);
	});
});

describe("tree-adopt where the working layer can't be believed", () => {
	/** A pi whose working layer answers `own` when asked whose trees. */
	function layerSaying(own: () => Promise<{ path: string }[]>) {
		const heard: Array<(data: unknown) => void> = [];
		return fakePi({
			events: {
				on(event: string, handler: (data: unknown) => void) {
					if (event === WORK_READY) heard.push(handler);
					return () => heard.splice(0);
				},
				emit(event: string) {
					if (event !== WORK_REQUEST) return;
					for (const one of [...heard]) one({ ownWorktrees: own });
				},
			} as never,
		});
	}

	it("refuses a session it can't name, though the layer calls the tree its own", async () => {
		const pi = layerSaying(async () => [{ path: checkout() }]);
		const state = await hypha("Refuse the Unnamed");
		const unnamed = { cwd: scratchDir() } as Parameters<typeof handle>[2];
		const adopt = { action: "tree-adopt", cwd: checkout() } as const;

		const result = refused(await handle(state, pi, unnamed, adopt));

		expect(result.guidance).toContain(MAIN_CHECKOUT);
		// Named, the same layer's word is taken, so the refusal was the name's.
		succeeded(await handle(state, pi, fakeCtx(scratchDir(), "named"), adopt));
	});

	it("refuses, and does not throw, where the layer fails to answer", async () => {
		const pi = layerSaying(async () => {
			throw new Error("the records can't be read");
		});
		const state = await hypha("Refuse the Unread");

		const result = refused(
			await handle(state, pi, fakeCtx(scratchDir(), "named"), {
				action: "tree-adopt",
				cwd: checkout(),
			}),
		);

		expect(result.guidance).toContain(MAIN_CHECKOUT);
	});
});

describe("tree-expand of a main working tree the work tool cut", () => {
	it("adopts the one this session asked for, then expands it", async () => {
		const seen = recordingExpands();
		const { path } = await cut();
		const state = await hypha("Expand Its Own");

		const result = succeeded(
			await ask(state, {
				action: "tree-expand",
				cwd: path,
				ref: "system/longshore",
			}),
		);

		expect(result.message).toContain("Adopted tree at");
		expect(seen).toEqual([{ path, zone: "system/longshore" }]);
		expect(treesOf(state)).toEqual([path]);
	});

	it("still refuses one another session asked for", async () => {
		const seen = recordingExpands();
		await cut();
		const theirs = anothersTree();
		const state = await hypha("Expand Refuses Another's");

		const result = refused(
			await ask(state, {
				action: "tree-expand",
				cwd: theirs,
				ref: "system/longshore",
			}),
		);

		expect(result.guidance).toContain(MAIN_CHECKOUT);
		expect(seen).toEqual([]);
		expect(treesOf(state)).toEqual([]);
	});
});
