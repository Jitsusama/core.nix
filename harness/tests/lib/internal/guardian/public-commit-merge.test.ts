/**
 * A commit that concludes a merge of what a public remote already
 * holds is read for what the join itself writes: a line or a path
 * that stands unchanged in the tree taken in is that tree's own, and
 * the machine's list may have gained a rule since it was written. A
 * merge the reading can't judge is read against HEAD alone, as any
 * commit is, and a file left clashing is read as the tree holds it.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import {
	addedLines,
	publicCommitObjection,
} from "../../../../lib/internal/guardian/public-commit.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { MADE_UP_LIST, settledList } from "../workplace/made-up-list.ts";

const TOLD = settledList(MADE_UP_LIST);
const CLEAN = "chore: take main in\n\nIt reads from the top.";
const REFUSED = "see wiki.tideline.inner.example";

let repo: string;
let exec: Exec;

beforeEach(async () => {
	repo = await freshRepo("public-commit-merge");
	await git(repo, "remote", "add", "origin", "git@quay.example:tideline/skiff");
	exec = spawnExec({ timeoutMs: 20_000 });
});

afterEach(() => disposeRepo(repo));

/** Write `text` as the file at `path` in the repo, its folders made. */
function lay(path: string, text: string): void {
	mkdirSync(dirname(join(repo, path)), { recursive: true });
	writeFileSync(join(repo, path), text);
}

/** Commit `files` on the branch checked out. */
async function commit(files: Record<string, string>): Promise<void> {
	for (const [path, text] of Object.entries(files)) lay(path, text);
	await git(repo, "add", "-A");
	await git(repo, "commit", "-qm", "chore: a commit before the join");
}

/**
 * A branch that left main holding `base` and wrote `branch`, with
 * main gone on to `main` since: the branch is checked out, and the
 * remote `holder`, where a case names one, holds main as a fetch from
 * it leaves it.
 */
async function parted(
	base: Record<string, string>,
	branch: Record<string, string>,
	main: Record<string, string>,
	holder?: string,
): Promise<void> {
	await commit(base);
	await git(repo, "checkout", "-qb", "quay-work");
	await commit(branch);
	await git(repo, "checkout", "-q", "main");
	await commit(main);
	if (holder !== undefined) {
		await git(repo, "update-ref", `refs/remotes/${holder}/main`, "main");
	}
	await git(repo, "checkout", "-q", "quay-work");
}

/** Take main in, the join left to be committed; a clash leaves it so too. */
const takeMainIn = () =>
	git(repo, "merge", "--no-commit", "--no-ff", "main").catch(() => undefined);

/** A main whose own commit holds a refused line, a refused path and a file changed. */
const MAINS_OWN = {
	"notes/quay.md": `first\nsecond\n${REFUSED}\n`,
	"notes/new.md": `${REFUSED}\n`,
	"deploy/wharf.yml": "steps: []\n",
};

/** The refusal's words, or nothing where the commit isn't refused. */
async function refused(stages?: readonly string[], reads: Exec = exec) {
	const objection = await publicCommitObjection(
		reads,
		{ dir: repo, message: CLEAN, ...(stages ? { stages } : {}) },
		TOLD,
	);
	return objection && "refusal" in objection ? objection.refusal : undefined;
}

describe("a commit that takes in a main a public remote holds", () => {
	beforeEach(() =>
		parted(
			{ "notes/quay.md": "first\nsecond\n" },
			{ "src/quay.ts": "export const quay = 1;\n" },
			MAINS_OWN,
			"origin",
		),
	);

	it("goes through, though main's own lines and paths are ones the list names", async () => {
		await takeMainIn();

		expect(await refused()).toBeUndefined();
		expect(await refused([])).toBeUndefined();
	});

	it("is refused for a line and a path the join writes by hand, and for none of main's beside them", async () => {
		await takeMainIn();
		lay(
			"notes/quay.md",
			`first\nsecond\n${REFUSED}\nby hand: build.tideline.inner.example\n`,
		);
		lay("cargo/hold.zip", "PK");
		await git(repo, "add", "-A");

		const words = await refused();

		expect(words).toContain("- notes/quay.md line 4, by the rule inner-host");
		expect(words).toContain("- the path cargo/hold.zip, by the rule archive");
		expect(words).not.toContain("notes/quay.md line 3");
		expect(words).not.toContain("notes/new.md");
		expect(words).not.toContain("wharf.yml");
	});

	it("is refused for a line the join changes in a file main wrote", async () => {
		await takeMainIn();
		lay("notes/new.md", "see build.tideline.inner.example\n");

		expect(await refused([])).toContain(
			"- notes/new.md line 1, by the rule inner-host",
		);
	});
});

describe("a commit that takes main in where a file clashes", () => {
	beforeEach(async () => {
		await parted(
			{ "notes/quay.md": "first\nsecond\nthird\n" },
			{ "notes/quay.md": "first\nthe branch's second\nthird\n" },
			{ ...MAINS_OWN, "notes/quay.md": `first\n${REFUSED}\nthird\n` },
			"origin",
		);
		await takeMainIn();
	});

	it("is refused for a line written on the branch's side of the clash, and not for main's side of it", async () => {
		lay(
			"notes/quay.md",
			`first\nthe branch's second\nat build.tideline.inner.example\n${REFUSED}\nthird\n`,
		);

		for (const stages of [[], undefined]) {
			const words = await refused(stages);

			expect(words).toContain("- notes/quay.md line 3, by the rule inner-host");
			expect(words).not.toContain("notes/quay.md line 4");
			expect(words).not.toContain("notes/new.md");
			expect(words).not.toContain("wharf.yml");
			await git(repo, "add", "-A");
		}
	});

	it("goes through where the clash is settled with each side's own words", async () => {
		lay("notes/quay.md", `first\nthe branch's second\n${REFUSED}\nthird\n`);

		expect(await refused([])).toBeUndefined();
	});
});

describe("a commit that concludes a merge the reading can't judge", () => {
	const MAINS_LINE = "- notes/new.md line 1, by the rule inner-host";

	/** The join of a main the remote `holder` holds, or none does, left to be committed. */
	async function joined(holder?: string): Promise<void> {
		await parted(
			{ "notes/quay.md": "first\nsecond\n" },
			{ "src/quay.ts": "export const quay = 1;\n" },
			MAINS_OWN,
			holder,
		);
		await takeMainIn();
	}

	/** `exec`, with each git whose arguments `fails` picks ending 128. */
	const failing =
		(fails: (args: string[]) => boolean): Exec =>
		(command, args) =>
			fails(args)
				? Promise.resolve({ code: 128, stdout: "", stderr: "fatal" })
				: exec(command, args);

	it("is read against HEAD alone where no remote holds what it takes in", async () => {
		await joined();

		expect(await refused()).toContain(MAINS_LINE);
	});

	it("is read against HEAD alone where only a remote that isn't public holds what it takes in", async () => {
		await git(repo, "remote", "add", "inner", "git@quay.example:shoal/skiff");
		await joined("inner");

		expect(await refused()).toContain(MAINS_LINE);
	});

	it.each([
		["keeps its branches beneath a public remote's", "origin/inner"],
		["is one a public remote's name reads as a pattern over", "outer"],
	])(
		"is read against HEAD alone where the remote that holds what it takes in isn't public and %s",
		async (_what, inner) => {
			const url = (remote: string) => `remote.${remote}.url`;
			await git(repo, "config", url(inner), "git@quay.example:shoal/skiff");
			await git(repo, "config", url("o*"), "git@quay.example:tideline/tern");
			await joined(inner);

			expect(await refused()).toContain(MAINS_LINE);
		},
	);

	it("is read against HEAD alone where it takes in more commits than one, or names what it takes in no way git does", async () => {
		await joined("origin");
		const main = await git(repo, "rev-parse", "main");
		const head = await git(repo, "rev-parse", "HEAD");

		for (const named of [`${main}\n${head}\n`, "main\n", ""]) {
			writeFileSync(join(repo, ".git", "MERGE_HEAD"), named);

			expect(await refused(), JSON.stringify(named)).toContain(MAINS_LINE);
		}
	});

	it.each([
		[
			"where the merge's mark lies",
			(args: string[]) => args.includes("--git-path"),
		],
		[
			"whether a public remote holds what it takes in",
			(args: string[]) => args.includes("rev-list"),
		],
		[
			"what it adds to the commit it takes in",
			(args: string[]) =>
				args.includes("diff") &&
				args.some((arg) => /^[0-9a-f]{40}$/u.test(arg)),
		],
	])(
		"is read against HEAD alone where git can't say %s",
		async (_what, fails) => {
			await joined("origin");

			expect(await refused(undefined, failing(fails))).toContain(MAINS_LINE);
		},
	);
});

describe("a commit of a file left clashing outside a merge", () => {
	it("is refused for a line written where it clashed", async () => {
		await parted(
			{ "notes/quay.md": "first\nsecond\nthird\n" },
			{ "notes/quay.md": "first\nthe branch's second\nthird\n" },
			{ "notes/quay.md": "first\nmain's second\nthird\n" },
			"origin",
		);
		await git(repo, "cherry-pick", "--no-commit", "main").catch(
			() => undefined,
		);
		lay("notes/quay.md", `first\nthe branch's second\n${REFUSED}\nthird\n`);

		expect(await refused([])).toContain(
			"- notes/quay.md line 3, by the rule inner-host",
		);
	});
});

describe("the lines a diff adds, where git says a clashing file's changes after another's", () => {
	it("are the other file's alone", () => {
		const diff = [
			"diff --git a/notes.md b/notes.md",
			"--- a/notes.md",
			"+++ b/notes.md",
			"@@ -1,0 +2 @@",
			"+second",
			"diff --cc quay.md",
			"index 2505368,6e209be..0000000",
			"--- a/quay.md",
			"+++ b/quay.md",
			"@@@ -2,1 -2,1 +2,3 @@@",
			" +the branch's",
			"+ main's",
			"++by hand",
		].join("\n");

		expect(addedLines(diff)).toEqual([
			{ path: "notes.md", line: 2, text: "second" },
		]);
	});
});
