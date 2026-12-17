import { mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import type { TreeProvider } from "../../../../lib/core/tree/index.ts";
import {
	clearTreeProviders,
	registerTreeProvider,
} from "../../../../lib/core/tree/index.ts";
import { addTreeToQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { displayPath } from "../../../../lib/ui/path.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { createEnvGuard, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
let repo: string | undefined;

function fakeCtx(cwd: string) {
	return {
		cwd,
		sessionManager: { getSessionId: () => "sess-1" },
	} as unknown as Parameters<typeof handle>[2];
}

const envGuard = createEnvGuard();

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "tree-release-binding-"));
	clearTreeProviders();
});
afterEach(() => {
	disposeRepo(repo);
	repo = undefined;
	rmSync(tmpRoot, { recursive: true, force: true });
	clearTreeProviders();
	envGuard.leave();
});

describe("tree-release provider binding", () => {
	it("dispatches to the tree's stored providerId, not resolution order", async () => {
		const pruned: string[] = [];
		const bound: TreeProvider = {
			id: "bound",
			priority: 100,
			// Never wins resolution: only the stored providerId should
			// reach it.
			appliesTo: () => false,
			create: async () => ({ path: "", providerId: "bound" }),
			release: async ({ path }) => {
				pruned.push(path);
			},
		};
		const wrong: TreeProvider = {
			id: "wrong",
			priority: 1,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "wrong" }),
			release: async () => {
				throw new Error("resolution picked the wrong provider");
			},
		};
		registerTreeProvider(bound);
		registerTreeProvider(wrong);

		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const created = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "create",
			title: "Bound Tree",
		});
		if (!created.ok) throw new Error(created.guidance);
		const treePath = join(tmpRoot, "some-tree");
		addTreeToQuest(state.questDir ?? "", {
			path: treePath,
			providerId: "bound",
			repoRoot: treePath,
			origin: "scaffolded",
		});

		const result = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "tree-release",
			target: treePath,
		});
		expect(result).toMatchObject({ ok: true });
		expect(pruned).toEqual([treePath]);
	});
});

// Git keeps an entry for each worktree in its repository, and one whose
// folder has gone still holds its branch as checked out. Short of a
// cut at the same path, only a prune cleared it, which takes every
// gone tree's entry in the repository and is refused a session; a
// release of the gone tree clears that one entry, and its branch stays.
describe("tree-release of a tree whose folder is gone", () => {
	/** A hypha this session extends, loaded. */
	async function hypha() {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const created = await handle(state, fakePi(), fakeCtx(tmpRoot), {
			action: "create",
			title: "Gone Tree",
		});
		if (!created.ok) throw new Error(created.guidance);
		return state;
	}

	/** A repository with a worktree on `branch`, then the worktree's path. */
	async function worktreeOn(branch: string): Promise<string> {
		repo ??= await freshRepo("gone-tree");
		const path = join(realpathSync(tmpRoot), branch);
		await git(repo, "worktree", "add", "-q", "-b", branch, path);
		return path;
	}

	/** Remove a worktree's folder behind git's back. */
	function gone(path: string): string {
		rmSync(path, { recursive: true, force: true });
		return path;
	}

	/** The paths git lists as worktrees of the repository. */
	async function listed(): Promise<string> {
		return git(repo ?? "", "worktree", "list", "--porcelain");
	}

	const release = (
		state: Awaited<ReturnType<typeof hypha>>,
		path: string,
		cwd = repo ?? tmpRoot,
	) =>
		handle(state, fakePi(), fakeCtx(cwd), {
			action: "tree-release",
			cwd: path,
		});

	it("clears the entry of one the hypha records, keeping its branch", async () => {
		const path = gone(await worktreeOn("recorded"));
		const state = await hypha();
		addTreeToQuest(state.questDir ?? "", {
			path,
			providerId: "git-worktree",
			repoRoot: repo ?? "",
			origin: "scaffolded",
		});

		const result = succeeded(await release(state, path, tmpRoot));

		expect(result.message).toBe(
			`Tree at ${displayPath(path)} was already gone, so only its record was dropped. Git's entry for it in ${displayPath(join(repo ?? "", ".git"))} was cleared too, that one alone, as a prune would; its branch recorded stays.`,
		);
		expect(await listed()).not.toContain(path);
		expect(await git(repo ?? "", "branch", "--list", "recorded")).toContain(
			"recorded",
		);
	});

	it("clears it too where the tree's provider answers the release", async () => {
		registerTreeProvider({
			id: "answers",
			priority: 1,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "answers" }),
			release: async () => {},
		});
		const path = gone(await worktreeOn("answered"));
		const state = await hypha();
		addTreeToQuest(state.questDir ?? "", {
			path,
			providerId: "answers",
			repoRoot: repo ?? "",
			origin: "scaffolded",
		});

		const result = succeeded(await release(state, path, tmpRoot));

		expect(result.message).toContain("its branch answered stays.");
		expect(await listed()).not.toContain(path);
	});

	it("clears the entry of one the hypha has no record of, and no other", async () => {
		const path = gone(await worktreeOn("unrecorded"));
		const other = gone(await worktreeOn("other"));
		const state = await hypha();

		const result = succeeded(await release(state, path));

		expect(result.message).toBe(
			`No folder stands at ${displayPath(path)}, and this hypha has no record of a tree there. Git's entry for it in ${displayPath(join(repo ?? "", ".git"))} was cleared, that one alone, as a prune would; its branch unrecorded stays.`,
		);
		const now = await listed();
		expect(now).not.toContain(path);
		expect(now).toContain(other);
		expect(await git(repo ?? "", "branch", "--list", "unrecorded")).toContain(
			"unrecorded",
		);
	});

	it("says the commit of one that stood on no branch, whole", async () => {
		repo ??= await freshRepo("gone-tree");
		const path = join(realpathSync(tmpRoot), "detached");
		await git(repo, "worktree", "add", "-q", "--detach", path);
		const commit = await git(repo, "rev-parse", "HEAD");
		gone(path);
		const state = await hypha();

		const result = succeeded(await release(state, path));

		expect(result.message).toContain(
			`as a prune would. It stood at ${commit}, on no branch; a branch made there keeps it.`,
		);
		expect(commit).toMatch(/^[0-9a-f]{40}$/);
		expect(await listed()).not.toContain(path);
	});

	/** A hypha tracking one tree that stands, in the same repository. */
	async function hyphaWithATree() {
		const state = await hypha();
		addTreeToQuest(state.questDir ?? "", {
			path: await worktreeOn("tracked"),
			providerId: "git-worktree",
			repoRoot: repo ?? "",
			origin: "scaffolded",
		});
		return state;
	}

	it("clears an unrecorded one found by the repository of a tree it tracks", async () => {
		const path = gone(await worktreeOn("beside"));
		const state = await hyphaWithATree();

		const result = succeeded(await release(state, path, tmpRoot));

		expect(result.message).toContain("its branch beside stays.");
		expect(await listed()).not.toContain(path);
	});

	it("refuses as before an unrecorded one that stands, beside a tree it tracks", async () => {
		const path = await worktreeOn("upright");
		const state = await hyphaWithATree();

		const result = refused(await release(state, path));

		expect(result.guidance).toContain(
			`No tree on the hypha this session extends holds ${displayPath(path)}.`,
		);
		expect(await listed()).toContain(path);
	});

	it("refuses as before one whose folder still stands", async () => {
		const path = await worktreeOn("standing");
		const state = await hypha();

		const result = refused(await release(state, path));

		expect(result.guidance).toContain(
			"No trees on the hypha this session extends to release.",
		);
		expect(await listed()).toContain(path);
	});

	it("refuses as before one git holds locked by hand", async () => {
		const path = await worktreeOn("locked");
		await git(repo ?? "", "worktree", "lock", "--reason", "mine", path);
		gone(path);
		const state = await hypha();

		const result = refused(await release(state, path));

		expect(result.guidance).toContain(
			"No trees on the hypha this session extends to release.",
		);
		expect(await listed()).toContain(path);
	});

	it("refuses as before a gone path no repository in reach lists", async () => {
		await worktreeOn("elsewhere");
		const state = await hypha();

		const result = refused(await release(state, join(tmpRoot, "never-was")));

		expect(result.guidance).toContain(
			"No trees on the hypha this session extends to release.",
		);
	});
});
