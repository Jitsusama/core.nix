/**
 * A tree asked at a branch another checkout holds is cut on a new
 * branch of its own from it, and the answer says so.
 *
 * git keeps one checkout per branch, and a machine's main checkout
 * stands on main. On 16 December seven sessions on one cloud machine
 * each asked for a tree at main, or at a branch another tree stood on,
 * and each was handed git's refusal with a remedy the tool had no
 * parameter for; each then asked again at a new branch.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import {
	registerTreeProvider,
	type TreeProvider,
	unregisterTreeProvider,
} from "../../../lib/core/work/index.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

/** A repository key only the provider below serves. */
const HELD = "test:held/repo";

/** Every request the provider below was handed, in order. */
let asked: TreeRequest[] = [];

/**
 * Cuts each tree as git does, on a new branch beside the checkout, and
 * hands one already cut over as it stands, keeping what it was asked.
 */
const KEEPING: TreeProvider = {
	id: "keeping",
	specificity: 2_000,
	appliesTo: (repo) => repo.key === HELD,
	ensure: async (request) => {
		asked.push(request);
		const named = request.purpose.replaceAll(/\W+/g, "-");
		const path = join(scratchDir(), "kept", named);
		if (request.intent === "worktree" && !existsSync(path)) {
			const at = ["-q", "-b", request.branch, path];
			await git(checkout(), "worktree", "add", ...at);
		}
		return { path };
	},
	release: async () => {},
};

beforeEach(() => {
	asked = [];
	registerTreeProvider(KEEPING);
});
afterEach(() => unregisterTreeProvider(KEEPING.id));

/** Ask for a tree of the checkout at `branch`, for `purpose`. */
function treeAt(branch: string, purpose: string, more = {}) {
	return work({
		action: "tree",
		repo: HELD,
		checkout: checkout(),
		purpose,
		branch,
		...more,
	});
}

/** The sentence a tree cut beside a held branch opens its answer with. */
function beside(branch: string, made: string, from: string): string {
	return `${branch} is checked out at ${displayPath(checkout())}, and git keeps one checkout per branch, so this tree is on a new branch of its own, ${made}, made from ${from}.`;
}

/** What every refusal of a tree beside the checkout's main opens with. */
function besideIt(): string {
	return `main is checked out at ${displayPath(checkout())}, and git keeps one checkout per branch, so a tree beside it goes on a new branch made from it`;
}

describe("a tree asked at a branch another checkout holds", () => {
	it("is cut on a new branch named for its purpose, and says so first", async () => {
		const answer = await treeAt("main", "fix-410");

		expect(answer.details.ok, answer.text).toBe(true);
		const { path } = answer.details;
		if (typeof path !== "string") throw new Error("no path");
		expect(await git(path, "branch", "--show-current")).toBe("fix-410");
		expect(answer.text.split("\n")[0]).toBe(beside("main", "fix-410", "main"));
		expect(answer.text.split("\n")[1]).toMatch(new RegExp(`^${GLYPH.tree} `));
		expect(answer.details).toMatchObject({ branch: "fix-410", from: "main" });
	});

	it("names the branch in small letters and hyphens, whatever the purpose's", async () => {
		const answer = await treeAt("main", "Fix 410: the Panel");

		expect(asked.at(-1)).toMatchObject({ branch: "fix-410-the-panel" });
		expect(answer.details).toMatchObject({ branch: "fix-410-the-panel" });
	});

	it("starts it where origin has the branch, when the checkout's is behind", async () => {
		// A machine's main checkout is rarely pulled: one stood 31,912
		// commits behind origin's main on the day this was written.
		await git(checkout(), "commit", "-q", "--allow-empty", "-m", "next");
		await git(checkout(), "update-ref", "refs/remotes/origin/main", "HEAD");
		await git(checkout(), "reset", "-q", "--hard", "HEAD~1");

		const answer = await treeAt("main", "fix-410");

		expect(asked.at(-1)).toMatchObject({
			branch: "fix-410",
			baseBranch: "origin/main",
		});
		expect(answer.text.split("\n")[0]).toBe(
			beside("main", "fix-410", "origin/main"),
		);
	});

	it("starts it where the checkout has the branch, when that holds commits origin lacks", async () => {
		await git(checkout(), "update-ref", "refs/remotes/origin/main", "HEAD");
		await git(checkout(), "commit", "-q", "--allow-empty", "-m", "unpushed");

		await treeAt("main", "fix-410");

		expect(asked.at(-1)).toMatchObject({
			branch: "fix-410",
			baseBranch: "main",
		});
	});

	it("is handed the same tree when asked the same way again", async () => {
		const first = await treeAt("main", "fix-410");
		const second = await treeAt("main", "fix-410");

		expect(second.details.ok, second.text).toBe(true);
		expect(second.details.path).toBe(first.details.path);
		expect(
			asked.at(-1),
			"asked at its own branch, to start nowhere new",
		).toEqual({
			intent: "worktree",
			repo: { key: HELD, localPath: checkout() },
			purpose: "fix-410",
			branch: "fix-410",
		});
		expect(second.text.split("\n")[0]).toBe(
			`main is checked out at ${displayPath(checkout())}, and git keeps one checkout per branch, so this tree is on the branch of its own it was cut on before, fix-410.`,
		);
	});

	it("is refused before anything is cut where a branch of the purpose's name is already there, with the way to ask", async () => {
		await git(checkout(), "branch", "fix-410");

		const answer = await treeAt("main", "fix-410");

		expect(asked, "nothing was cut").toEqual([]);
		expect(answer.details.ok).not.toBe(true);
		expect(answer.text).toBe(
			`${GLYPH.refused} ${besideIt()}; fix-410, as this purpose would name one, is a branch here already. Ask again with \`branch\` a new name of your own and \`from\` main.`,
		);
	});

	it("is refused where another checkout stands on the purpose's branch, which is not this ask's tree", async () => {
		const other = join(scratchDir(), "somebody-elses");
		await git(checkout(), "worktree", "add", "-q", "-b", "fix-410", other);

		const answer = await treeAt("main", "fix-410");

		expect(asked, "nothing was cut or handed over").toEqual([]);
		expect(answer.text).toContain("is a branch here already");
	});

	it("is refused where origin alone has a branch of the purpose's name, which a tree would stand on instead", async () => {
		await git(checkout(), "update-ref", "refs/remotes/origin/fix-410", "HEAD");

		const answer = await treeAt("main", "fix-410");

		expect(asked, "nothing was cut").toEqual([]);
		expect(answer.text).toBe(
			`${GLYPH.refused} ${besideIt()}; fix-410, as this purpose would name one, is a branch origin has already. Ask again with \`branch\` a new name of your own and \`from\` main.`,
		);
	});

	it("is refused where the purpose makes no name but the held branch's own", async () => {
		const answer = await treeAt("main", "Main!");

		expect(asked, "nothing was cut").toEqual([]);
		expect(answer.text).toBe(
			`${GLYPH.refused} ${besideIt()}, and this purpose makes no name for one. Ask again with \`branch\` a new name of your own and \`from\` main.`,
		);
	});

	it("is refused where the purpose would make a name longer than a branch's keeps to", async () => {
		const answer = await treeAt(
			"main",
			"Investigate why the merge gate is skipped on cloud machines",
		);

		expect(asked, "nothing was cut").toEqual([]);
		expect(answer.text).toBe(
			`${GLYPH.refused} ${besideIt()}, and this purpose would make one's name 59 characters, where a branch's keeps under 40. Ask again with \`branch\` a new name of your own and \`from\` main.`,
		);
	});

	it("names origin's branch as where to start, in a refusal, when the checkout's is behind", async () => {
		await git(checkout(), "commit", "-q", "--allow-empty", "-m", "next");
		await git(checkout(), "update-ref", "refs/remotes/origin/main", "HEAD");
		await git(checkout(), "reset", "-q", "--hard", "HEAD~1");
		await git(checkout(), "branch", "fix-410");

		const answer = await treeAt("main", "fix-410");

		expect(answer.text).toMatch(/and `from` origin\/main\.$/u);
	});
});

describe("a tree asked again at the branch it stands on", () => {
	it("is handed over as it stands, and not cut again on a branch beside itself", async () => {
		const first = await treeAt("topic", "fix-410");
		const second = await treeAt("topic", "fix-410");

		expect(second.details.ok, second.text).toBe(true);
		expect(second.details.path).toBe(first.details.path);
		expect(asked.at(-1)).toMatchObject({ branch: "topic" });
		expect(second.text).toMatch(new RegExp(`^${GLYPH.tree} `));
	});
});

describe("a tree asked at a branch nothing holds", () => {
	it("is cut at that branch, with nothing said of another", async () => {
		const answer = await treeAt("topic", "fix-410");

		expect(asked.at(-1)).toEqual({
			intent: "worktree",
			repo: { key: HELD, localPath: checkout() },
			purpose: "fix-410",
			branch: "topic",
		});
		expect(answer.text).toMatch(new RegExp(`^${GLYPH.tree} `));
	});

	it("starts a new branch from the base `from` names", async () => {
		await treeAt("topic", "fix-410", { from: "origin/main" });

		expect(asked.at(-1)).toMatchObject({
			branch: "topic",
			baseBranch: "origin/main",
		});
	});

	it("refuses a `from` git would read as an option", async () => {
		const answer = await treeAt("topic", "fix-410", { from: "--detach" });

		expect(asked, "nothing was cut").toEqual([]);
		expect(answer.text).toBe(
			`${GLYPH.refused} "--detach" is no branch a new one can start from: name a branch, or a remote's, such as origin/main.`,
		);
	});
});
