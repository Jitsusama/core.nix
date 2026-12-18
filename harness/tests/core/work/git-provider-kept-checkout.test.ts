/**
 * The git tree provider asked for a tree by a repo key alone: cut from
 * the checkout the machine keeps of that repository, proven by its
 * origin, and refused with the call that works where none is kept.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { RepositoryHome } from "../../../lib/core/work/kept-checkout.ts";
import { createGitTreeProvider } from "../../../lib/core/work/providers/git.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";
import { fakeExec } from "../../support/fake-exec.ts";

const KEY = "github:Harbour/tide";
const TIDE = "https://github.com/Harbour/tide.git";

/** A repo where the branch asked for is on neither side yet. */
const fresh = [
	{ when: ["rev-parse", "HEAD"], code: 128, stderr: "not a git repository" },
	{ when: ["--verify"], code: 1 },
	{ when: ["symbolic-ref"], stdout: "refs/remotes/origin/main\n" },
	{ when: ["worktree"], stdout: "" },
];

let root = "";
let top = "";

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "kept-cut-")));
	top = join(root, "src");
	mkdirSync(top);
});
afterEach(() => rmSync(root, { recursive: true, force: true }));

/** A working checkout at `folder` below the home, its origin at `url`. */
function checkout(folder: string, url: string): string {
	const path = join(top, folder);
	mkdirSync(join(path, ".git"), { recursive: true });
	writeFileSync(
		join(path, ".git", "config"),
		`[remote "origin"]\n\turl = ${url}\n`,
	);
	return path;
}

/** A worktree asked for by `key` alone, as a session on a cloud machine asks. */
const byKey = (key = KEY): TreeRequest => ({
	intent: "worktree",
	repo: { key },
	purpose: "fix-the-thing",
	branch: "fix/thing",
	baseBranch: "origin/main",
});

/** The provider over a git that cuts, with the machine's one home. */
function provider(homes?: () => readonly RepositoryHome[]) {
	const { exec, calls } = fakeExec(fresh);
	const made = createGitTreeProvider({
		exec,
		stateDir: join(root, "state"),
		homes: homes ?? (() => [{ top, depth: 4 }]),
	});
	return { provider: made, calls };
}

describe("a tree asked for by a repo key alone", () => {
	it("is cut from the checkout the machine keeps of that repository", async () => {
		const kept = checkout("elsewhere", TIDE);
		const { provider: git, calls } = provider();

		const { path } = await git.ensure(byKey());

		const add = calls.find((call) => call.args.includes("add"));
		expect(add?.args.slice(0, 4)).toEqual(["-C", kept, "worktree", "add"]);
		expect(add?.args).toContain(path);
	});

	it("is refused with the clone and the call that works, where the machine keeps none", async () => {
		const { provider: git, calls } = provider();

		const cut = git.ensure(byKey());

		await expect(cut).rejects.toThrow(
			`Clone it once, with \`git clone ${TIDE} ${join(top, "tide")}\`, then ask \`work tree\` with repo \`${KEY}\`, branch \`fix/thing\`, from \`origin/main\`, purpose \`fix-the-thing\` and checkout \`${join(top, "tide")}\`.`,
		);
		await expect(cut).rejects.toThrow(/^This machine keeps no checkout of /);
		expect(calls, "nothing is cloned, or run at all").toHaveLength(0);
	});

	it("is refused with the call that works, where the key spells no remote", async () => {
		checkout("tide", TIDE);
		const { provider: git, calls } = provider();

		const cut = git.ensure(byKey("ferry:quay/tide"));

		await expect(cut).rejects.toThrow(
			`Ask \`work tree\` with repo \`ferry:quay/tide\`, branch \`fix/thing\`, from \`origin/main\`, purpose \`fix-the-thing\` and checkout \`FOLDER\`, FOLDER being a checkout of it under ${top}, which this machine's settings name as a home of repositories.`,
		);
		await expect(cut).rejects.toThrow(/^This machine can't tell where /);
		expect(calls).toHaveLength(0);
	});

	it("is never cut from a folder of its name whose origin is another repository", async () => {
		checkout("tide", "https://github.com/Quay/tide.git");
		const { provider: git, calls } = provider();

		await expect(git.ensure(byKey())).rejects.toThrow(
			/^This machine keeps no checkout of github:Harbour\/tide /,
		);
		expect(calls).toHaveLength(0);
	});

	it("is refused as a machine with no home is, where the provider is told of none", async () => {
		const { exec } = fakeExec(fresh);
		const git = createGitTreeProvider({ exec, stateDir: join(root, "state") });

		await expect(git.ensure(byKey())).rejects.toThrow(
			/^This machine keeps no checkout of github:Harbour\/tide /,
		);
	});
});

describe("a tree asked for with its checkout named", () => {
	it("is cut from that checkout, asking of no home", async () => {
		checkout("elsewhere", TIDE);
		const { provider: git, calls } = provider(() => {
			throw new Error("the homes were asked for");
		});

		await git.ensure({
			...byKey(),
			repo: { key: KEY, localPath: "/src/tide" },
		});

		const add = calls.find((call) => call.args.includes("add"));
		expect(add?.args.slice(0, 2)).toEqual(["-C", "/src/tide"]);
	});
});
