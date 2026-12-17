/**
 * What a halted replay says is still ahead of it, asked of real git.
 *
 * A replay halts a commit at a time. On 16 December a branch of several
 * commits, replayed onto a main that had changed a list each of them
 * added to, halted at one after another, and each halt read as the last:
 * nothing said how many commits were still to come or that they changed
 * the same file. So a halt names the commits still to replay that change
 * a path now in conflict, which is as much as can be known before the
 * conflict in hand is settled.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { createGitRebaser } from "../../../lib/core/work/rebase.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

let repo: string;

beforeEach(async () => {
	repo = await freshRepo("ahead");
	await commit("list.txt", "a\nz\n", "list");
});

afterEach(() => {
	disposeRepo(repo);
});

/** Write a file and commit it, on whatever branch is checked out. */
async function commit(path: string, text: string, subject: string) {
	writeFileSync(join(repo, path), text);
	await git(repo, "add", path);
	await git(repo, "commit", "-q", "-m", subject);
}

/** The short name git gives the commit whose subject is `subject`. */
async function short(subject: string): Promise<string> {
	return (
		await git(repo, "log", "--format=%h", `--grep=^${subject}$`, "-1", "topic")
	).trim();
}

/**
 * A topic that adds to the list in its first, third and fourth commits,
 * and a main that added to it at the same place since.
 */
async function topicAddingThrice() {
	await git(repo, "checkout", "-q", "-b", "topic");
	await commit("list.txt", "a\nb\nz\n", "add b");
	await commit("other.txt", "other\n", "elsewhere");
	await commit("list.txt", "a\nb\nc\nz\n", "add c");
	await commit("list.txt", "a\nb\nc\nd\nz\n", "add d");
	await git(repo, "checkout", "-q", "main");
	await commit("list.txt", "a\nm\nz\n", "add m");
	await git(repo, "checkout", "-q", "topic");
}

describe("a halted replay", () => {
	it("names the commits still to replay that change a conflicted path", async () => {
		await topicAddingThrice();

		const outcome = await createGitRebaser({ exec: spawnExec() }).rebase(
			repo,
			"main",
		);

		expect(outcome).toMatchObject({
			kind: "halted",
			conflicted: ["list.txt"],
			ahead: {
				left: 3,
				again: [
					{ commit: await short("add c"), subject: "add c" },
					{ commit: await short("add d"), subject: "add d" },
				],
			},
		});
	});

	it("names fewer once resumed, and none at the last", async () => {
		await topicAddingThrice();
		const rebaser = createGitRebaser({ exec: spawnExec() });
		await rebaser.rebase(repo, "main");

		writeFileSync(join(repo, "list.txt"), "a\nb\nm\nz\n");
		const second = await rebaser.resume(repo);
		writeFileSync(join(repo, "list.txt"), "a\nb\nc\nm\nz\n");
		const third = await rebaser.resume(repo);

		expect(second).toMatchObject({
			kind: "halted",
			ahead: {
				left: 1,
				again: [{ commit: await short("add d"), subject: "add d" }],
			},
		});
		expect(third).toMatchObject({ kind: "halted", conflicted: ["list.txt"] });
		expect(third).not.toHaveProperty("ahead");
	});

	it("says nothing of commits ahead that leave the conflicted path alone", async () => {
		await git(repo, "checkout", "-q", "-b", "topic");
		await commit("list.txt", "a\nb\nz\n", "add b");
		await commit("other.txt", "other\n", "elsewhere");
		await git(repo, "checkout", "-q", "main");
		await commit("list.txt", "a\nm\nz\n", "add m");
		await git(repo, "checkout", "-q", "topic");

		const outcome = await createGitRebaser({ exec: spawnExec() }).rebase(
			repo,
			"main",
		);

		expect(outcome).toMatchObject({ kind: "halted" });
		expect(outcome).not.toHaveProperty("ahead");
	});

	it("keeps a subject whole, tabs and hashes in it included", async () => {
		await git(repo, "checkout", "-q", "-b", "topic");
		await commit("list.txt", "a\nb\nz\n", "add b");
		await commit("list.txt", "a\nb\nc\nz\n", "add c # with\ta tab");
		await git(repo, "checkout", "-q", "main");
		await commit("list.txt", "a\nm\nz\n", "add m");
		await git(repo, "checkout", "-q", "topic");

		const outcome = await createGitRebaser({ exec: spawnExec() }).rebase(
			repo,
			"main",
		);

		expect(outcome).toMatchObject({
			ahead: { left: 1, again: [{ subject: "add c # with\ta tab" }] },
		});
	});
});
