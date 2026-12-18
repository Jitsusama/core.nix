/**
 * A commit bound for a remote its machine says is public is refused
 * before it is made for what the machine's list names, in words that
 * say which rule matched and on which line or path. A machine that
 * tells no list has nothing asked of git, and a commit bound for no
 * public remote is never read.
 */

import {
	existsSync,
	mkdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import {
	addedLines,
	entropyOf,
	publicCommitObjection,
	remoteName,
} from "../../../../lib/internal/guardian/public-commit.ts";
import { settledPublicCommits } from "../../../../lib/internal/workplace/public-commits.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import {
	MADE_UP_LIST,
	settledList,
	WEIGHED_LIST,
} from "../workplace/made-up-list.ts";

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

describe("the lines a diff adds, of a file whose lines end in a carriage return", () => {
	it("are each read without it", () => {
		const diff = [
			"diff --git a/notes.md b/notes.md",
			"--- a/notes.md",
			"+++ b/notes.md",
			"@@ -1,0 +2 @@",
			"+second\r",
		].join("\n");

		expect(addedLines(diff)).toEqual([
			{ path: "notes.md", line: 2, text: "second" },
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
			["-C", repo, "-c", "core.fsmonitor=false", "remote", "-v"],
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

	it.each([
		[
			"what is staged",
			(args: string[]) => args.includes("diff") && args.includes("--cached"),
			"`git diff --name-only -z --diff-filter=d --cached` ended 128",
		],
		[
			"what is changed and not staged",
			(args: string[]) => args.includes("diff") && !args.includes("--cached"),
			"`git diff --name-only -z --diff-filter=d` ended 128",
		],
		[
			"which files it doesn't track",
			(args: string[]) => args.includes("ls-files"),
			"`git ls-files --others --exclude-standard -z` ended 128",
		],
		[
			"where the tree's top is",
			(args: string[]) => args.includes("rev-parse"),
			"`git rev-parse --show-toplevel` ended 128",
		],
	])(
		"is refused, naming the read that failed, where git can't say %s",
		async (_what, fails, named) => {
			const real = exec;
			exec = (command, args) =>
				fails(args)
					? Promise.resolve({ code: 128, stdout: "", stderr: "fatal" })
					: real(command, args);

			const words = await refused(CLEAN, []);

			expect(words).toContain(
				`This machine refuses the commit in ${repo}: it is bound for a public remote, quay.example/tideline/skiff, and can't be read`,
			);
			expect(words).toContain(named);
			expect(words).toContain("commit again");
		},
	);

	it("is refused where git can't say which remotes its folder pushes to, and not where the folder is no repository", async () => {
		const real = exec;
		exec = (command, args) =>
			args.includes("remote")
				? Promise.resolve({ code: 1, stdout: "", stderr: "" })
				: real(command, args);
		expect(await refused(CLEAN)).toContain("`git remote -v` ended 1");

		exec = real;
		const bare = join(dirname(repo), `${basename(repo)}-no-repository`);
		mkdirSync(bare);
		try {
			expect(
				await publicCommitObjection(exec, { dir: bare, message: CLEAN }, TOLD),
			).toBeUndefined();
		} finally {
			rmSync(bare, { recursive: true, force: true });
		}
	});

	it("is refused where no folder stands at the one it is written to run in, as one written with a variable or a tilde", async () => {
		for (const written of ["~/skiff", "$SKIFF"]) {
			const dir = join(repo, written);
			const objection = await publicCommitObjection(
				exec,
				{ dir, message: CLEAN },
				TOLD,
			);

			expect(objection, written).toEqual({
				refusal: expect.stringContaining(`finds no folder at ${dir}`),
			});
			expect(objection, written).toEqual({
				refusal: expect.stringContaining("git -C /the/whole/folder commit"),
			});
		}
	});

	it("starts no file monitor its repository's settings name, and reads what it takes by the reader it is given", async () => {
		const marker = join(dirname(repo), `${basename(repo)}-monitor-ran`);
		const program = join(dirname(repo), `${basename(repo)}-monitor.sh`);
		writeFileSync(program, `#!/bin/sh\n: > '${marker}'\nexit 1\n`, {
			mode: 0o755,
		});
		await git(repo, "config", "core.fsmonitor", program);
		lay("notes.md", "plain\n");
		const read: string[][] = [];
		const reader: Exec = (command, args) => {
			read.push(args);
			return exec(command, args);
		};
		try {
			expect(
				await publicCommitObjection(
					exec,
					{ dir: repo, message: CLEAN, stages: [] },
					TOLD,
					reader,
				),
			).toBeUndefined();
			expect(existsSync(marker), "whether the monitor ran").toBe(false);
			// What the commit takes is asked of the reader: where a merge's
			// mark would lie, two diffs of the index, two of the tree, the
			// files left clashing and the files git doesn't track.
			const asks = read.map((args) =>
				args.includes("ls-files")
					? "ls-files"
					: args.includes("diff")
						? "diff"
						: "another",
			);
			expect(asks).toEqual([
				"another",
				"diff",
				"diff",
				"diff",
				"diff",
				"diff",
				"ls-files",
			]);
		} finally {
			rmSync(marker, { force: true });
			rmSync(program, { force: true });
		}
	});

	it("is read where the list writes its remote with .git", async () => {
		const told = settledList({
			...MADE_UP_LIST,
			remotes: ["quay.example/tideline/skiff.git"],
		});

		const objection = await publicCommitObjection(
			exec,
			{ dir: repo, message: "docs: see wiki.tideline.inner.example" },
			told,
		);

		expect(objection).toEqual({
			refusal: expect.stringContaining("line 1 of the message"),
		});
	});

	it("reads a line that ends in a carriage return without it, in its message, a staged file and an untracked one", async () => {
		const told = settledList({
			...MADE_UP_LIST,
			refuse: [{ rule: "ends-inner", text: "inner\\.example$" }],
		});
		lay("staged.md", "first\r\nsee tideline.inner.example\r\n");
		await git(repo, "add", "-A");
		lay("loose.md", "see tideline.inner.example\r\n");

		const objection = await publicCommitObjection(
			exec,
			{
				dir: repo,
				message: "docs: x\r\n\r\nsee tideline.inner.example\r\n",
				stages: [],
			},
			told,
		);
		const words = objection && "refusal" in objection ? objection.refusal : "";

		expect(words).toContain("- line 3 of the message, by the rule ends-inner");
		expect(words).toContain("- staged.md line 2, by the rule ends-inner");
		expect(words).toContain("- loose.md line 1, by the rule ends-inner");
	});

	it("reads an untracked file's lines only where it is a file of text within a mebibyte, and never through a link", async () => {
		const named = "see wiki.tideline.inner.example\n";
		const outside = join(dirname(repo), `${basename(repo)}-outside.md`);
		writeFileSync(outside, named);
		symlinkSync(outside, join(repo, "linked.md"));
		lay("large.md", `${"x".repeat(1024 * 1024)}\n${named}`);
		lay("packed.bin", `\0${named}`);
		try {
			expect(await refused(CLEAN, [])).toBeUndefined();

			lay("small.md", named);
			expect(await refused(CLEAN, [])).toContain("- small.md line 1,");
		} finally {
			rmSync(outside, { force: true });
		}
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
			refusal: expect.stringContaining("git -C /the/whole/folder commit"),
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

describe("how mixed a run of characters is", () => {
	it("is its Shannon entropy, in bits a character", () => {
		expect(entropyOf("aaaaaaaa")).toBe(0);
		expect(entropyOf("abababab")).toBe(1);
		expect(entropyOf("0000aaaa1111bbbb")).toBe(2);
		expect(entropyOf("0123456789abcdef")).toBe(4);
		expect(entropyOf("")).toBe(0);
	});
});

// A scan of a push takes a value beside a word naming a key for a key
// only where the value is as mixed as one, which no pattern says.
describe("a commit bound for a public remote, read against a weighed rule", () => {
	/** The refusal of a commit that adds `line` as the only line of notes.md. */
	async function refusedFor(line: string, message = CLEAN) {
		lay("notes.md", `${line}\n`);
		await git(repo, "add", "-A");
		const objection = await publicCommitObjection(
			exec,
			{ dir: repo, message },
			settledList(WEIGHED_LIST),
		);
		return objection && "refusal" in objection ? objection.refusal : undefined;
	}

	// Made whole only as the test runs, so no scanner reads one here.
	const mixed = ["0123", "4567", "89ab", "cdef"].join("");

	it("is refused for a line whose value is as mixed as the rule's floor, named by the rule", async () => {
		expect(await refusedFor(`token = "${mixed}"`)).toContain(
			"- notes.md line 1, by the rule keyed-value\n",
		);
	});

	it("is refused for such a line of its message", async () => {
		expect(
			await refusedFor("nothing", `docs: say the key\n\nkey: ${mixed}`),
		).toContain("- line 3 of the message, by the rule keyed-value\n");
	});

	it("is refused for a later match of a line whose first weighs too little", async () => {
		expect(
			await refusedFor(`key = "0000aaaa1111bbbb", token = "${mixed}"`),
		).toContain("by the rule keyed-value");
	});

	it.each([
		["weighs under the floor", 'token = "0000aaaa1111bbbb"'],
		["is what the rule lets pass", 'token = "Not-A-Real.Token_at-all"'],
		["stands by no word the pattern names", `digest = "${mixed}"`],
	])("is made where the value %s", async (_how, line) => {
		expect(await refusedFor(line)).toBeUndefined();
	});

	/** What is said of a commit adding `text` as notes.md, by `weighed` alone. */
	async function saidBy(weighed: unknown[], text: string) {
		lay("notes.md", text);
		await git(repo, "add", "-A");
		const told = settledList({ ...MADE_UP_LIST, weighed });
		const said = await publicCommitObjection(
			exec,
			{ dir: repo, message: CLEAN },
			told,
		);
		return said && "refusal" in said ? said.refusal : undefined;
	}

	it("is refused for a value that weighs the floor exactly", async () => {
		const weighed = [{ rule: "keyed", text: "key=(\\w+)", entropy: 1 }];

		expect(await saidBy(weighed, "key=abababab\n")).toContain(
			"- notes.md line 1, by the rule keyed\n",
		);
	});

	it("is refused for each of two lines in a row, the pattern begun anew at each", async () => {
		const refusal = await saidBy(
			WEIGHED_LIST.weighed,
			`token = "${mixed}"\ntoken = "${mixed}"\n`,
		);

		expect(refusal).toContain("- notes.md line 1, by the rule keyed-value\n");
		expect(refusal).toContain("- notes.md line 2, by the rule keyed-value\n");
	});

	it("is refused for a match past ones of no width, which end", async () => {
		const weighed = [{ rule: "digits", text: "(\\d*)", entropy: 3 }];

		expect(await saidBy(weighed, "ab 0123456789\n")).toContain(
			"- notes.md line 1, by the rule digits\n",
		);
	});

	it("is refused by the first group that took part, where the pattern holds several", async () => {
		const weighed = [
			{ rule: "either", text: "key=(\\w+)|token:(\\w+)", entropy: 3.5 },
		];

		expect(await saidBy(weighed, `token:${mixed}\n`)).toContain(
			"- notes.md line 1, by the rule either\n",
		);
	});

	it("is made where the value holds a word the rule lets pass, in any case, and refused where it holds none", async () => {
		const weighed = [
			{ ...WEIGHED_LIST.weighed[0], unlessHolds: ["sample", "made-up"] },
		];

		expect(
			await saidBy(weighed, `token = "SAMPLE-${mixed}"\n`),
		).toBeUndefined();
		expect(await saidBy(weighed, `token = "simple-${mixed}"\n`)).toContain(
			"- notes.md line 1, by the rule keyed-value\n",
		);
	});

	it("is made where the group took no part in the match", async () => {
		const told = settledList({
			...MADE_UP_LIST,
			weighed: [{ rule: "keyed", text: "token(?:=(\\w+))?", entropy: 0.5 }],
		});
		lay("notes.md", "a token of thanks\n");
		await git(repo, "add", "-A");

		expect(
			await publicCommitObjection(exec, { dir: repo, message: CLEAN }, told),
		).toBeUndefined();
	});

	it("is still refused for what the list's other rules name", async () => {
		expect(await refusedFor("see tideline.inner.example")).toContain(
			"- notes.md line 1, by the rule inner-host\n",
		);
	});
});
