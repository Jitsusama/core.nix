/**
 * The git tree provider asks, before it fetches or checks anything
 * out, whether the tree it is about to cut is one that would be
 * refused, and cuts nothing where it would.
 *
 * A whole tree of a large repository was once checked out from a
 * checkout its commit was then refused in: nothing asked until the
 * tree stood.
 */

import { describe, expect, it } from "vitest";
import type { RepoLocator } from "../../../lib/core/review/index.ts";
import { createGitTreeProvider } from "../../../lib/core/work/providers/git.ts";
import { type TreeRequest, treeIdentity } from "../../../lib/core/work/tree.ts";
import { fakeExec } from "../../support/fake-exec.ts";

const checkedOut: RepoLocator = {
	key: "github:Harbour/wharf",
	localPath: "/reef/reef.git",
};

const worktree: TreeRequest = {
	intent: "worktree",
	repo: checkedOut,
	purpose: "fix-the-thing",
	branch: "fix/thing",
};

const snapshot: TreeRequest = {
	intent: "snapshot",
	repo: checkedOut,
	purpose: "read-it",
	commit: "abc123",
};

/** A repository where no tree stands yet and every cut would work. */
const uncut = [
	{ when: ["rev-parse", "HEAD"], code: 128, stderr: "not a git repository" },
	{ when: ["--verify", "refs/heads/"], stdout: "abc123\n" },
	{ when: ["cat-file"], stdout: "" },
	{ when: ["worktree"], stdout: "" },
];

/** A repository whose tree already stands where it is asked for, on its branch. */
const standing = [
	{ when: ["rev-parse", "HEAD"], stdout: "abc123\n" },
	{ when: ["symbolic-ref"], stdout: "fix/thing\n" },
];

const REFUSED = "On kestrel, no tree is cut from /reef/reef.git: said why.";

describe("a cut the provider is told would be refused", () => {
	it.each([
		{ kind: "worktree", request: worktree },
		{ kind: "snapshot", request: snapshot },
	])(
		"is refused in those words, a $kind, before git fetches or cuts",
		async ({ request }) => {
			const { exec, calls } = fakeExec(uncut);
			const askedOf: unknown[] = [];
			const provider = createGitTreeProvider({
				exec,
				stateDir: "/state",
				cutRefused: (asked) => {
					askedOf.push(asked);
					return REFUSED;
				},
			});

			await expect(provider.ensure(request)).rejects.toThrow(REFUSED);

			expect(askedOf, "asked of the checkout, the place and the kind").toEqual([
				{
					checkout: "/reef/reef.git",
					path: `/state/${treeIdentity(request).key}`,
					intent: request.intent,
				},
			]);
			expect(
				calls.map((call) => call.args.slice(2).join(" ")),
				"git only read whether a tree stood there already",
			).toEqual(["rev-parse HEAD"]);
		},
	);

	it("is cut where the answer is that it would not be", async () => {
		const { exec, calls } = fakeExec(uncut);
		const provider = createGitTreeProvider({
			exec,
			stateDir: "/state",
			cutRefused: () => undefined,
		});

		const { path } = await provider.ensure(worktree);

		expect(path).toBe(`/state/${treeIdentity(worktree).key}`);
		expect(calls.flatMap((call) => call.args)).toContain("add");
	});

	it("is not asked of a tree that already stands and reads, which is handed over", async () => {
		const { exec } = fakeExec(standing);
		let asked = 0;
		const provider = createGitTreeProvider({
			exec,
			stateDir: "/state",
			cutRefused: () => {
				asked++;
				return REFUSED;
			},
		});

		const { path } = await provider.ensure(worktree);

		expect(path).toBe(`/state/${treeIdentity(worktree).key}`);
		expect(asked, "nothing is cut, so nothing is asked").toBe(0);
	});
});
