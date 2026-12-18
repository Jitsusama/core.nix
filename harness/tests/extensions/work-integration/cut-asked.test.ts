/**
 * The work tool cuts no tree its own commit would then be refused in:
 * it asks before anything is checked out, and says the way that works.
 *
 * A session named a large repository's bare store as the checkout, a
 * whole tree was checked out from it, `work record` was refused there,
 * and the release could only set the tree aside whole.
 */

import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { treeDir } from "../../../extensions/work-integration/broker.ts";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { FROM_HOME } from "../../../lib/core/work/snapshot-home.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { git } from "../../support/git-fixture.ts";
import { type OwnHome, ownHome } from "./own-home.ts";
import { checkout, scratchDir, work } from "./worked.ts";

/** A repository key the built-in git provider serves, spelling no remote. */
const TIDE = "ferry:quay/tide";

let own: OwnHome | undefined;

beforeEach(() => {
	// So no folder of the machine running the tests is one whose
	// repositories pi's git accepts.
	own = ownHome(scratchDir());
});
afterEach(() => own?.restore());

/** The worktrees git lists for the repository trees are cut from. */
const worktrees = async () =>
	(await git(checkout(), "worktree", "list")).split("\n");

describe("a tree asked from a checkout the sandbox doesn't keep read-only", () => {
	it("is refused before anything is checked out, with the verb that cuts there", async () => {
		const answer = await work({
			action: "tree",
			repo: TIDE,
			checkout: checkout(),
			branch: "fix-410",
			purpose: "fix-410",
		});

		expect(answer.details.ok).not.toBe(true);
		expect(answer.text).toBe(
			`${GLYPH.refused} On ${thisMachine()}, no tree is cut from ${checkout()}: the sandbox doesn't keep its settings and hooks read-only, and the work tool cuts its trees in ${treeDir()}, which any session's sandboxed commands write, so pi's git would not run in the tree, and \`work record\`, \`work status\` and \`work push\` would each be refused there. Nothing is checked out. Cut it with \`hypha tree-add\`, its cwd ${checkout()}: that verb cuts with the tree provider registered for that checkout, outside the work tool's folder, where pi's git holds this session to no such rule, and records the tree on the hypha, so \`work branch\`, \`work record\` and \`work push\` take it by its path.`,
		);
		expect(existsSync(treeDir()), "no folder among the tool's trees").toBe(
			false,
		);
		expect(await worktrees(), "no worktree but the checkout's own").toEqual([
			expect.stringContaining(checkout()),
		]);
		expect(
			await git(checkout(), "branch", "--list", "fix-410"),
			"no branch made for it",
		).toBe("");
	});

	it("is refused so for a snapshot too", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");

		const answer = await work({
			action: "snapshot",
			repo: TIDE,
			checkout: checkout(),
			commit,
			purpose: "read-it",
		});

		expect(answer.text).toMatch(
			new RegExp(
				`^${GLYPH.refused} On ${thisMachine()}, no tree is cut from .*Nothing is checked out\\. Cut a tree with \`hypha tree-add\``,
			),
		);
		expect(
			await worktrees(),
			"no worktree but the checkout's own",
		).toHaveLength(1);
	});

	// The store is the work tool's own, made for a commit this machine's
	// git could not fetch, and the snapshot is read as files.
	it("is still cut, a snapshot, from a store of commits another machine fetched", async () => {
		const commit = await git(checkout(), "rev-parse", "HEAD");
		const store = join(stateDir("work"), FROM_HOME, "tide.git");
		mkdirSync(dirname(store), { recursive: true });
		await git(checkout(), "clone", "-q", "--bare", checkout(), store);

		const answer = await work({
			action: "snapshot",
			repo: TIDE,
			checkout: store,
			commit,
			purpose: "read-it",
		});

		expect(answer.details.ok, answer.text).toBe(true);
		const { path } = answer.details;
		expect(
			existsSync(join(String(path), ".git")),
			`the snapshot stands at ${String(path)}`,
		).toBe(true);
	});
});
