/**
 * A replay in a tree that holds something uncommitted, asked of real git.
 *
 * A tree with an untracked folder of test logs was refused a replay of
 * three commits that wrote nowhere near it, five times in a day across
 * four sessions, each getting past by moving the logs. So what is
 * untracked is left where it is when nothing the replay writes lands at,
 * under or over it; a tracked change is refused as it always was, and an
 * untracked path the replay does write is refused by name. Nothing
 * untracked is ever moved or removed here, which each case reads back.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { createGitRebaser } from "../../../lib/core/work/rebase.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

let repo: string;

/** What each refusal over an untracked path ends on, for one and for several. */
const ONE_WAY = "Record it, or move it out of the tree, then rebase again.";
const SEVERAL_WAY =
	"Record them, or move them out of the tree, then rebase again.";

beforeEach(async () => {
	repo = await freshRepo("rebase-untracked");
	await git(repo, "checkout", "-q", "-b", "base");
	await commit("base.txt", "on base\n", "on base");
	await git(repo, "checkout", "-q", "-b", "topic", "main");
	await commit("mine.txt", "mine\n", "mine");
});

afterEach(() => {
	disposeRepo(repo);
});

/** Write a file, and the folders over it, without committing it. */
function write(path: string, text: string) {
	mkdirSync(dirname(join(repo, path)), { recursive: true });
	writeFileSync(join(repo, path), text);
}

/**
 * Write files and commit them, on whatever branch is checked out. Added
 * by the names they are, since one here opens with a colon.
 */
async function commit(paths: string | string[], text: string, subject: string) {
	for (const path of [paths].flat()) {
		write(path, text);
		await git(repo, "--literal-pathspecs", "add", path);
	}
	await git(repo, "commit", "-q", "-m", subject);
}

/** Take files out of git in a commit, leaving each in the tree, untracked. */
async function untrack(...paths: string[]) {
	await git(repo, "--literal-pathspecs", "rm", "-q", "--cached", ...paths);
	await git(repo, "commit", "-q", "-m", "out of git");
}

/** The short id of the commit checked out. */
async function short(): Promise<string> {
	return (await git(repo, "rev-parse", "--short", "HEAD")).trim();
}

/** Commit a file on the base, and come back to topic. */
async function onBase(path: string, text: string) {
	await git(repo, "checkout", "-q", "base");
	await commit(path, text, `base writes ${path}`);
	await git(repo, "checkout", "-q", "topic");
}

async function head(ref = "HEAD"): Promise<string> {
	return (await git(repo, "rev-parse", ref)).trim();
}

function replay(onto = "base") {
	return createGitRebaser({ exec: spawnExec() }).rebase(repo, onto);
}

/** The reason a replay was refused with, or nothing where it wasn't. */
async function refusal(onto = "base"): Promise<string | undefined> {
	const outcome = await replay(onto);
	return outcome.kind === "refused" ? outcome.reason : undefined;
}

describe("a replay past what is untracked", () => {
	it("goes ahead, leaving an untracked folder no commit writes where it is", async () => {
		write(".tmp/run.log", "a test's log\n");

		const outcome = await replay();

		expect(outcome).toMatchObject({
			kind: "replayed",
			branch: "topic",
			commits: 1,
			untracked: 1,
		});
		expect(readFileSync(join(repo, ".tmp/run.log"), "utf8")).toBe(
			"a test's log\n",
		);
		expect(existsSync(join(repo, "base.txt")), "the base's file").toBe(true);
		expect(await git(repo, "status", "--porcelain")).toBe("?? .tmp/");
	});

	it("counts each untracked path it left, a folder as one", async () => {
		write(".tmp/run.log", "a log\n");
		write(".tmp/other.log", "another\n");
		write("notes.txt", "notes\n");

		expect(await replay()).toMatchObject({ kind: "replayed", untracked: 2 });
	});

	it("says nothing of untracked paths in a tree that has none", async () => {
		expect(await replay()).not.toHaveProperty("untracked");
	});

	it("leaves one beside files the base and the replayed commits write", async () => {
		// Siblings in one folder are neither under nor over each other.
		await onBase("logs/base.log", "the base's\n");
		await commit("logs/mine.log", "mine\n", "my log");
		write("logs/run.log", "untracked\n");

		expect(await replay()).toMatchObject({ kind: "replayed", untracked: 1 });
		expect(readFileSync(join(repo, "logs/run.log"), "utf8")).toBe(
			"untracked\n",
		);
	});

	it("goes ahead past a path the replayed commits only remove", async () => {
		// Gone from the base too, so nothing the replay does writes there.
		await git(repo, "checkout", "-q", "base");
		await git(repo, "rm", "-q", "README.md");
		await git(repo, "commit", "-q", "-m", "base drops the readme");
		await git(repo, "checkout", "-q", "topic");
		await git(repo, "rm", "-q", "README.md");
		await git(repo, "commit", "-q", "-m", "topic drops the readme");
		write("README.md", "untracked now\n");

		expect(await replay()).toMatchObject({ kind: "replayed", untracked: 1 });
		expect(readFileSync(join(repo, "README.md"), "utf8")).toBe(
			"untracked now\n",
		);
	});
});

describe("a replay refused over a tracked change", () => {
	it("refuses one left unstaged, ending on the step that mends it", async () => {
		write("mine.txt", "changed\n");
		const before = await head();

		const reason = await refusal();

		expect(reason).toBe(
			"This tree has uncommitted changes to 1 tracked file, and a replay would have to move them:\n\n M mine.txt\n\nRecord them, then rebase again.",
		);
		expect(await head(), "the branch moved").toBe(before);
		expect(readFileSync(join(repo, "mine.txt"), "utf8")).toBe("changed\n");
	});

	it("refuses one that is staged", async () => {
		write("new.txt", "staged\n");
		await git(repo, "add", "new.txt");

		expect(await refusal()).toContain("\n\nA  new.txt\n\n");
	});

	it("names the tracked changes alone where untracked paths lie beside them", async () => {
		write("mine.txt", "changed\n");
		write(".tmp/run.log", "a log\n");

		const reason = await refusal();

		expect(reason).toContain(" M mine.txt");
		expect(reason, "an untracked path was named as in the way").not.toContain(
			".tmp",
		);
	});

	it("names a renamed file by both its names", async () => {
		await git(repo, "mv", "mine.txt", "ours.txt");

		expect(await refusal()).toContain("\n\nR  mine.txt -> ours.txt\n\n");
	});

	it("names twenty of many, and counts the rest", async () => {
		for (let nth = 10; nth < 32; nth += 1) {
			write(`new-${nth}.txt`, "staged\n");
		}
		await git(repo, "add", ".");

		const reason = await refusal();

		expect(reason).toContain("changes to 22 tracked files");
		expect(reason).toContain(
			"\nA  new-29.txt\nand 2 more\n\nRecord them, then rebase again.",
		);
		expect(reason).not.toContain("new-30.txt");
	});
});

describe("a replay refused over an untracked path it would write", () => {
	/** Refused, with the tree as it stood: no commit moved, no file touched. */
	async function refusedOver(path: string, text: string): Promise<string> {
		const before = await head();
		const reason = await refusal();
		expect(reason, "the replay wasn't refused").toBeDefined();
		expect(await head(), "the branch moved").toBe(before);
		expect(readFileSync(join(repo, path), "utf8"), path).toBe(text);
		expect(
			existsSync(join(repo, ".git", "rebase-merge")),
			"a replay was left part-way through",
		).toBe(false);
		return reason ?? "";
	}

	it("names one the base holds", async () => {
		await onBase("notes.txt", "the base's\n");
		write("notes.txt", "untracked\n");

		expect(await refusedOver("notes.txt", "untracked\n")).toBe(
			`This tree has 1 untracked path in the way of the replay, which would write there:\n\n?? notes.txt: the base holds it\n\n${ONE_WAY}`,
		);
	});

	it("names one a replayed commit writes, and the commit", async () => {
		// Committed, then taken out of git and left in the tree: replaying
		// the first commit writes the file the tree holds untracked.
		await commit("notes.txt", "committed\n", "notes");
		const wrote = await short();
		await untrack("notes.txt");

		expect(await refusedOver("notes.txt", "committed\n")).toBe(
			`This tree has 1 untracked path in the way of the replay, which would write there:\n\n?? notes.txt: commit ${wrote} writes it\n\n${ONE_WAY}`,
		);
	});

	it("names a folder the base writes under", async () => {
		await onBase(".tmp/kept.txt", "the base's\n");
		write(".tmp/run.log", "a log\n");

		expect(await refusedOver(".tmp/run.log", "a log\n")).toContain(
			"\n\n?? .tmp/: the base holds files under it\n\n",
		);
	});

	it("names a folder a replayed commit writes under", async () => {
		await commit(".tmp/kept.txt", "committed\n", "kept");
		const wrote = await short();
		await untrack(".tmp/kept.txt");

		expect(await refusedOver(".tmp/kept.txt", "committed\n")).toContain(
			`\n\n?? .tmp/: commit ${wrote} writes .tmp/kept.txt, under it\n\n`,
		);
	});

	it("names one the base holds a file over", async () => {
		// The base turns the folder into a file, which the untracked file
		// inside the folder stands under.
		await commit("logs/kept.txt", "tracked\n", "logs");
		await git(repo, "checkout", "-q", "-b", "flat", "topic");
		await git(repo, "rm", "-q", "logs/kept.txt");
		await commit("logs", "a file now\n", "logs is a file");
		await git(repo, "checkout", "-q", "topic");
		await git(repo, "commit", "-q", "--allow-empty", "-m", "mine again");
		write("logs/run.log", "a log\n");

		const before = await head();
		const reason = await refusal("flat");

		expect(reason).toContain(
			"\n\n?? logs/run.log: the base holds a file at logs, over it\n\n",
		);
		expect(await head(), "the branch moved").toBe(before);
		expect(readFileSync(join(repo, "logs/run.log"), "utf8")).toBe("a log\n");
	});

	it("names for each the first commit that writes it, of several writing several", async () => {
		await commit("logs/kept.txt", "tracked\n", "logs");
		await commit(["logs/a.txt", "logs/z.txt"], "first\n", "a and z");
		const first = await short();
		await commit(["logs/a.txt", "logs/b.txt"], "second\n", "a again, and b");
		const second = await short();
		await untrack("logs/a.txt", "logs/b.txt");

		expect(await refusedOver("logs/b.txt", "second\n")).toBe(
			`This tree has 2 untracked paths in the way of the replay, which would write there:\n\n?? logs/a.txt: commit ${first} writes it\n?? logs/b.txt: commit ${second} writes it\n\n${SEVERAL_WAY}`,
		);
	});

	it("names one a replayed commit writes a file over", async () => {
		await commit("data", "a file\n", "data is a file");
		const wrote = await short();
		await git(repo, "rm", "-q", "data");
		await commit("data/kept.txt", "tracked\n", "data is a folder");
		write("data/run.log", "a log\n");

		expect(await refusedOver("data/run.log", "a log\n")).toContain(
			`\n\n?? data/run.log: commit ${wrote} writes data, over it\n\n`,
		);
	});

	it("takes a name git would read as a pattern's mark for the name it is", async () => {
		// Read as a pattern, `:odd.txt` asks after `odd.txt`, which nothing
		// holds, and the path would be judged clear.
		await onBase(":odd.txt", "the base's\n");
		await commit(":mine.txt", "committed\n", "mine, oddly named");
		const wrote = await short();
		await untrack(":mine.txt");
		write(":odd.txt", "untracked\n");

		expect(await refusedOver(":odd.txt", "untracked\n")).toBe(
			`This tree has 2 untracked paths in the way of the replay, which would write there:\n\n?? :mine.txt: commit ${wrote} writes it\n?? :odd.txt: the base holds it\n\n${SEVERAL_WAY}`,
		);
	});

	it("names every one in the way, and none that isn't", async () => {
		await onBase("notes.txt", "the base's\n");
		await onBase("more.txt", "the base's\n");
		write("notes.txt", "untracked\n");
		write("more.txt", "untracked\n");
		write("clear.txt", "untracked\n");

		const reason = await refusedOver("notes.txt", "untracked\n");

		expect(reason).toBe(
			`This tree has 2 untracked paths in the way of the replay, which would write there:\n\n?? more.txt: the base holds it\n?? notes.txt: the base holds it\n\n${SEVERAL_WAY}`,
		);
	});
});
