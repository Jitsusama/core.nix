/**
 * A tree-add that names no tree, on a hypha whose tree under its own
 * name already stands: another session's ask is cut a tree beside it,
 * and an ask that can't be says how a tree is named.
 */

import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	clearTreeProviders,
	registerBuiltinTreeProviders,
} from "../../../../lib/core/tree/index.ts";
import { listTreesOnQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { disposeRepo, freshRepo } from "../../../support/git-fixture.ts";
import { createEnvGuard, fakeCtx } from "../_helpers.ts";

/** The hypha's first session, and the address a tree beside is named by. */
const FIRST = "01a2858f-51eb-77cb-8845-fd7400000a11";
const SECOND = "01a2858f-51eb-77cb-8845-fd7400000b22";
const SECOND_ADDRESS = "00000b22";

const envGuard = createEnvGuard();
let tmpRoot: string;
let repoRoot: string;
let state: ReturnType<typeof createQuestState>;
/** The hypha's id as a tree is named for it, and its record's folder. */
let own: string;
let questDir: string;

beforeEach(async () => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "tree-add-beside-"));
	repoRoot = await freshRepo("tree-add-beside-repo");
	clearTreeProviders();
	registerBuiltinTreeProviders();
	state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const created = await handle(state, fakePi(), fakeCtx(tmpRoot, FIRST), {
		action: "create",
		title: "Several Lanes",
	});
	if (!created.ok) throw new Error(created.guidance);
	const details = created.details as { id: string; path: string };
	own = details.id.toLowerCase();
	questDir = join(details.path, "..");
});

afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	disposeRepo(repoRoot);
	clearTreeProviders();
	envGuard.leave();
});

/** A tree-add by `session`, naming a tree only where `name` is given. */
function treeAdd(session: string | undefined, name?: string) {
	const ctx =
		session === undefined
			? ({
					cwd: repoRoot,
					sessionManager: { getSessionId: () => undefined },
				} as unknown as Parameters<typeof handle>[2])
			: fakeCtx(repoRoot, session);
	return handle(state, fakePi(), ctx, {
		action: "tree-add",
		cwd: repoRoot,
		...(name === undefined ? {} : { name }),
	});
}

/** Where the built-in provider cuts a tree of `name`. */
function at(name: string): string {
	return join(repoRoot, ".worktrees", name);
}

/** The paths of the trees the hypha lists. */
function listed(): string[] {
	const trees = listTreesOnQuest(questDir);
	if (!trees.ok) throw new Error(trees.reason);
	return trees.trees.map((tree) => tree.path);
}

/** What the provider says of a tree that stands at `name`. */
function taken(name: string): string {
	return `⊘ Tree create failed: A tree already exists at ${at(name)}. Pick a different name or release the existing one first.`;
}

/** How a refused ask that named no tree is told to name one. */
function nameOne(name: string): string {
	return `${taken(name)} This hypha lists ${at(own)} under its own name here: work in a tree it lists, or pass \`name\` to cut another under a name of your own.`;
}

// The lanes of one hypha each asked for a tree of their own beside the
// lead's, naming none, and each was refused in the provider's words
// «pick a different name», which nothing said the call takes: 5 times
// in 5 sessions on one machine on 17 December 2026.
describe("a tree-add naming no tree, where the hypha's own-named tree stands", () => {
	it("cuts another session a tree beside it, named for the hypha and that session, and says so", async () => {
		expect(await treeAdd(FIRST)).toMatchObject({ ok: true });
		const beside = `${own}-${SECOND_ADDRESS}`;

		const added = await treeAdd(SECOND);

		expect(added).toMatchObject({
			ok: true,
			message: `Tree ready at ${at(beside)}. This hypha's tree under its own name, ${at(own)}, isn't one this session added, so this one is cut beside it as ${beside}; pass \`name\` to name a tree yourself.`,
			details: { tree: { path: at(beside), branch: beside } },
		});
		expect(existsSync(at(beside)), "the tree beside stands").toBe(true);
		expect(listed()).toEqual([at(own), at(beside)]);
	});

	it("refuses the session that added it, saying how another is named, and cuts nothing", async () => {
		expect(await treeAdd(FIRST)).toMatchObject({ ok: true });

		const again = await treeAdd(FIRST);

		expect(again).toEqual({ ok: false, guidance: nameOne(own) });
		expect(listed()).toEqual([at(own)]);
	});

	it("refuses a session whose tree beside it stands too, saying how another is named", async () => {
		expect(await treeAdd(FIRST)).toMatchObject({ ok: true });
		expect(await treeAdd(SECOND)).toMatchObject({ ok: true });
		const beside = `${own}-${SECOND_ADDRESS}`;

		const again = await treeAdd(SECOND);

		expect(again).toEqual({ ok: false, guidance: nameOne(beside) });
		expect(listed()).toEqual([at(own), at(beside)]);
	});

	it("refuses a session with no id, which no tree is named for", async () => {
		expect(await treeAdd(FIRST)).toMatchObject({ ok: true });

		expect(await treeAdd(undefined)).toEqual({
			ok: false,
			guidance: nameOne(own),
		});
		expect(listed()).toEqual([at(own)]);
	});
});

describe("a tree-add the provider refuses is answered in its words alone", () => {
	it("where the ask named its tree", async () => {
		expect(await treeAdd(FIRST)).toMatchObject({ ok: true });
		expect(await treeAdd(FIRST, "a-lane")).toMatchObject({ ok: true });

		expect(await treeAdd(SECOND, "a-lane")).toEqual({
			ok: false,
			guidance: taken("a-lane"),
		});
		expect(listed()).toEqual([at(own), at("a-lane")]);
	});

	it("where what stands under the hypha's own name is no tree it lists", async () => {
		mkdirSync(at(own), { recursive: true });

		expect(await treeAdd(SECOND)).toEqual({
			ok: false,
			guidance: taken(own),
		});
		expect(listed()).toEqual([]);
	});
});
