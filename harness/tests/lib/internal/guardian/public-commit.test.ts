/**
 * A commit bound for a remote its machine says is public is refused
 * before it is made for what the machine's list names, in words that
 * say which rule matched and on which line or path. A machine that
 * tells no list has nothing asked of git, and a commit bound for no
 * public remote is never read.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import {
	addedLines,
	publicCommitObjection,
	remoteName,
} from "../../../../lib/internal/guardian/public-commit.ts";
import { settledPublicCommits } from "../../../../lib/internal/workplace/public-commits.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { MADE_UP_LIST, settledList } from "../workplace/made-up-list.ts";

const TOLD = settledList(MADE_UP_LIST);
const CLEAN = "docs: say how the quay is laid\n\nIt reads from the top.";

let repo: string;
let exec: Exec;
let asked: string[][];

beforeEach(async () => {
	repo = await freshRepo("public-commit");
	await git(repo, "remote", "add", "origin", "git@quay.example:tideline/skiff");
	asked = [];
	const real = spawnExec({ timeoutMs: 20_000 });
	exec = (command, args) => {
		asked.push(args);
		return real(command, args);
	};
});

afterEach(() => disposeRepo(repo));

/** Write `text` as the file at `path` in the repo, its folders made. */
function lay(path: string, text: string): void {
	mkdirSync(dirname(join(repo, path)), { recursive: true });
	writeFileSync(join(repo, path), text);
}

/** What is said of a commit of `message` in the repo. */
const said = (message: string, stages?: readonly string[]) =>
	publicCommitObjection(
		exec,
		{ dir: repo, message, ...(stages ? { stages } : {}) },
		TOLD,
	);

/** The refusal's words, or nothing where the commit isn't refused. */
async function refused(message: string, stages?: readonly string[]) {
	const objection = await said(message, stages);
	return objection && "refusal" in objection ? objection.refusal : undefined;
}

describe("a remote as a machine's list names one", () => {
	it("is its host and path, however its URL is spelt", () => {
		for (const url of [
			"https://quay.example/tideline/skiff.git",
			"https://someone@Quay.Example/tideline/skiff",
			"git@quay.example:tideline/skiff.git",
			"ssh://git@quay.example/tideline/skiff/",
			"ssh://git@quay.example:2222/tideline/skiff.git",
		]) {
			expect(remoteName(url), url).toBe("quay.example/tideline/skiff");
		}
	});

	it("is none for a local path", () => {
		expect(remoteName("/srv/git/skiff.git")).toBeUndefined();
		expect(remoteName("file:///srv/git/skiff.git")).toBeUndefined();
	});
});

describe("the lines a diff adds", () => {
	it("are each named by file and line, a line that opens like a header among them", () => {
		const diff = [
			"diff --git a/notes/a b.md b/notes/a b.md",
			"--- a/notes/a b.md",
			"+++ b/notes/a b.md\t",
			"@@ -1,0 +2,2 @@ first",
			"+second",
			"+++ third",
			"@@ -9 +11 @@",
			"-gone",
			"+eleventh",
			"\\ No newline at end of file",
			"diff --git a/gone.md b/gone.md",
			"--- a/gone.md",
			"+++ /dev/null",
			"@@ -1 +0,0 @@",
			"-was",
		].join("\n");

		expect(addedLines(diff)).toEqual([
			{ path: "notes/a b.md", line: 2, text: "second" },
			{ path: "notes/a b.md", line: 3, text: "++ third" },
			{ path: "notes/a b.md", line: 11, text: "eleventh" },
		]);
	});
});

describe("a commit read against the machine's list", () => {
	it("asks git nothing on a machine that tells no list", async () => {
		lay("deploy/wharf.yml", "host: wiki.tideline.inner.example\n");
		await git(repo, "add", "-A");

		const objection = await publicCommitObjection(
			exec,
			{ dir: repo, message: CLEAN },
			{},
		);

		expect(objection).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("is not read where no remote it pushes to is public", async () => {
		await git(repo, "remote", "set-url", "origin", "git@quay.example:shoal/x");
		lay("deploy/wharf.yml", "host: wiki.tideline.inner.example\n");
		await git(repo, "add", "-A");

		expect(await said("docs: see wiki.tideline.inner.example")).toBeUndefined();
		expect(asked, "git is asked its remotes and nothing else").toEqual([
			["-C", repo, "remote", "-v"],
		]);
	});

	it("is read where a second remote is public, or one repository is named whole", async () => {
		await git(repo, "remote", "set-url", "origin", "/srv/git/skiff.git");
		await git(repo, "remote", "add", "out", "https://quay.example/reef/Tern");

		expect(await refused("docs: see wiki.tideline.inner.example")).toContain(
			"a public remote, quay.example/reef/Tern,",
		);
	});

	it("is read where git fetches only part of its public remote", async () => {
		await git(repo, "config", "remote.origin.promisor", "true");
		await git(repo, "config", "remote.origin.partialclonefilter", "blob:none");

		expect(await refused("docs: see wiki.tideline.inner.example")).toContain(
			"line 1 of the message",
		);
	});

	it("reads the whole tree of a commit made in a folder of it, each path named from the top", async () => {
		lay("src/quay.ts", "export const quay = 1;\n");
		lay("notes/new.md", "see tideline.inner.example\n");
		lay("src/deploy/wharf.yml", "steps: []\n");

		const objection = await publicCommitObjection(
			exec,
			{ dir: join(repo, "src"), message: CLEAN, stages: [] },
			TOLD,
		);

		expect(objection).toEqual({
			refusal: expect.stringMatching(
				/- notes\/new\.md line 1, by the rule inner-host\n- the path src\/deploy\/wharf\.yml, by/u,
			),
		});
	});

	it("goes unread, and says so, where git can't say what it takes", async () => {
		const real = exec;
		exec = (command, args) =>
			args.includes("diff")
				? Promise.resolve({ code: 128, stdout: "", stderr: "fatal" })
				: real(command, args);

		expect(await said("docs: see wiki.tideline.inner.example")).toEqual({
			unread: expect.stringMatching(
				/^Git didn't say what the commit in .* takes, so it was not read .* as quay\.example\/tideline\/skiff is\./u,
			),
		});
	});

	it("goes through where it holds nothing the list names", async () => {
		lay("notes/quay.md", "The quay is laid from the top.\n");
		await git(repo, "add", "-A");

		expect(await said(CLEAN)).toBeUndefined();
	});

	it("is refused for a line of its message, naming the rule and the line", async () => {
		const words = await refused(
			`${CLEAN}\n\nSee https://Wiki.Tideline.Inner.Example/quay for more.`,
		);

		expect(words).toContain(`This machine refuses the commit in ${repo}:`);
		expect(words).toContain("- line 5 of the message, by the rule inner-host");
		expect(words).toContain("Reword each line named");
		expect(words).not.toContain("line 3 of the message");
		// A refusal says the rule by its name, never by its pattern.
		expect(words).not.toContain("tideline\\.");
	});

	it("is refused for a line it adds, in a changed file and a new one, and not for one already there", async () => {
		lay("notes/old.md", "kept: wiki.tideline.inner.example\nsecond\n");
		await git(repo, "add", "-A");
		await git(repo, "commit", "-qm", "docs: before");
		lay(
			"notes/old.md",
			"kept: wiki.tideline.inner.example\nsecond\nthird at build.tideline.inner.example\n",
		);
		lay("notes/new.md", "first\nsee tideline.inner.example\n");
		await git(repo, "add", "-A");

		const words = await refused(CLEAN);

		expect(words).toContain("- notes/old.md line 3, by the rule inner-host");
		expect(words).toContain("- notes/new.md line 2, by the rule inner-host");
		expect(words).not.toContain("notes/old.md line 1");
	});

	it("is refused for a path it adds, by name or by ending, and says how one is unstaged", async () => {
		lay("deploy/wharf.yml", "steps: []\n");
		lay("cargo/hold.ZIP", "PK\u0003\u0004\u0000\u0000");
		await git(repo, "add", "-A");

		const words = await refused(CLEAN);

		expect(words).toContain(
			"- the path deploy/wharf.yml, by the rule build-file",
		);
		expect(words).toContain("- the path cargo/hold.ZIP, by the rule archive");
		expect(words).toContain(`git -C ${repo} restore --staged -- PATH`);
	});

	it("is not refused for a path it takes away", async () => {
		lay("deploy/wharf.yml", "steps: []\n");
		await git(repo, "add", "-A");
		await git(repo, "commit", "-qm", "chore: before");
		rmSync(join(repo, "deploy/wharf.yml"));
		await git(repo, "add", "-A");

		expect(await said(CLEAN)).toBeUndefined();
	});

	it("reads only what is staged of a commit that takes what is staged", async () => {
		lay("README.md", "see wiki.tideline.inner.example\n");
		lay("deploy/wharf.yml", "steps: []\n");

		expect(await said(CLEAN)).toBeUndefined();
	});

	it("reads every change of a commit that stages as it is made, untracked files too, and says so", async () => {
		lay("README.md", "see wiki.tideline.inner.example\n");
		lay("deploy/wharf.yml", "steps: []\n");

		const words = await refused(CLEAN, []);

		expect(words).toContain("- README.md line 1, by the rule inner-host");
		expect(words).toContain(
			"- the path deploy/wharf.yml, by the rule build-file",
		);
		expect(words).toContain(
			"The commit stages as it is made, so every change in the tree was read beside what is staged.",
		);
	});

	it("reads the paths such a commit names and what is staged, and nothing else", async () => {
		lay("README.md", "see wiki.tideline.inner.example\n");
		lay("src/quay.ts", "export const quay = 1;\n");
		lay("deploy/wharf.yml", "steps: []\n");

		expect(await said(CLEAN, ["src"])).toBeUndefined();

		await git(repo, "add", "deploy/wharf.yml");
		const words = await refused(CLEAN, ["src"]);
		expect(words).toContain(
			"- the path deploy/wharf.yml, by the rule build-file",
		);
		expect(words).not.toContain("README.md");
		expect(words).toContain("every change in the paths it names was read");
	});

	it("counts the matches past ten", async () => {
		lay(
			"notes/many.md",
			Array.from({ length: 13 }, () => "tideline.inner.example").join("\n"),
		);
		await git(repo, "add", "-A");

		const words = await refused(CLEAN);

		expect(words).toContain("- notes/many.md line 10, by the rule inner-host");
		expect(words).not.toContain("notes/many.md line 11,");
		expect(words).toContain("- and 3 more");
	});

	it("is refused where its folder can't be told, naming the form that tells it", async () => {
		const objection = await publicCommitObjection(
			exec,
			{ dir: undefined, message: CLEAN },
			TOLD,
		);

		expect(objection).toEqual({
			refusal: expect.stringContaining("git -C FOLDER commit"),
		});
		expect(asked).toEqual([]);
	});

	it("goes unread, and says so, where the machine's config tried to tell a list and couldn't be read", async () => {
		const unread = settledPublicCommits({
			ok: true,
			path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
			config: {
				version: 1,
				sections: { workplace: { publicCommits: { remotes: "all" } } },
			},
		});

		const objection = await publicCommitObjection(
			exec,
			{ dir: repo, message: "docs: see wiki.tideline.inner.example" },
			unread,
		);

		expect(objection).toEqual({
			unread: expect.stringMatching(
				/^This machine's list for commits bound for a public remote couldn't be read, so this commit was not read against it: .*publicCommits, spelt so, is .*tell them/su,
			),
		});
		expect(asked).toEqual([]);
	});
});
