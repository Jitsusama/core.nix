/**
 * The git the sweep's pass over carried trees runs in one tree
 * (`lib/core/work/carried-own-git.ts`), through real git: each git
 * that names a repository is told to take no hook of it, one whose
 * repository names a program that can't be put aside isn't run, said,
 * and the reading of one settings file goes as it was asked.
 */

import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { noneOfTheirs } from "../../../lib/core/work/carried-own-git.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

let repo = "";
/** Each git the guard let through, as its words. */
let ran: string[][] = [];

beforeEach(async () => {
	repo = await freshRepo("checkout");
	ran = [];
});

afterEach(() => {
	disposeRepo(repo);
});

/** The guard over a real git that notes what reaches it. */
function guarded() {
	const exec = spawnExec({ timeoutMs: 60_000 });
	return noneOfTheirs({
		exec: (command, args) => {
			ran.push(args);
			return exec(command, args);
		},
		fenced: false,
	});
}

describe("a git of the sweep's pass over carried trees", () => {
	it("is told to take no hook and no helper of the repository it names", async () => {
		const own = guarded();

		const said = await own.ran.exec("git", ["-C", repo, "rev-parse", "HEAD"]);

		expect(said.code).toBe(0);
		const [words = []] = ran;
		expect(words.join(" ")).toMatch(/-c core\.hookspath=\S/);
		expect(words).toContain("credential.helper=");
		expect(words.slice(-4)).toEqual(["-C", repo, "rev-parse", "HEAD"]);
		expect(own.said("it holds work")).toBe("it holds work");
	});

	it("isn't run where its repository's own settings name a program that can't be put aside, which a tree's reason then says", async () => {
		await git(repo, "config", "core.gitproxy", join(repo, "a-proxy"));
		const own = guarded();

		const said = await own.ran.exec("git", ["-C", repo, "rev-parse", "HEAD"]);

		expect(said.code).toBe(1);
		expect(ran, "the gits that ran").toEqual([]);
		expect(own.said("git couldn't say what it holds")).toMatch(
			/^git couldn't say what it holds; a git of it wasn't run: .*core\.gitproxy/,
		);
	});

	it("isn't run where it names no repository first", async () => {
		const own = guarded();

		const said = await own.ran.exec("git", ["rev-parse", "HEAD"]);

		expect(said.code).toBe(1);
		expect(ran, "the gits that ran").toEqual([]);
	});

	it("reads one settings file by its path as it was asked, which names no repository", async () => {
		const own = guarded();
		const asked = [
			"config",
			"--file",
			join(repo, ".git", "config"),
			"--no-includes",
			"--null",
			"--list",
		];

		const said = await own.ran.exec("git", asked);

		expect(said.code).toBe(0);
		expect(ran).toEqual([asked]);
	});
});
