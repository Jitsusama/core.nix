/**
 * What a replay judges trunk by in a checkout with no trunk of
 * origin's, asked of real git.
 *
 * A tree may be cut with two remotes and only the other one's trunk
 * viewed. There a branch with one commit of its own, asked onto a
 * sibling cut from an older trunk, was replayed with every commit the
 * sibling lacked, trunk's own among them: 1,610, halting on files the
 * branch never touched. So trunk is judged by the one other remote that
 * views one, or by the trunk the caller names, and a replay nothing can
 * judge is refused before it begins once it would take more commits
 * than a branch holds.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { createGitRebaser } from "../../../lib/core/work/rebase.ts";
import { UNJUDGED_MOST } from "../../../lib/core/work/trunk-judged.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

let repo: string;

/** How many commits trunk gained between the sibling's cut and the branch's. */
const TRUNK_MOVED = 3;

/**
 * A sibling cut from trunk with a commit of its own, trunk moved on by
 * {@link TRUNK_MOVED} commits, and the branch cut from there with one
 * commit of its own, left checked out. No remote's trunk is viewed.
 */
beforeEach(async () => {
	repo = await freshRepo("rebase-trunk-judged");
	await git(repo, "commit", "-q", "--allow-empty", "-m", "start");
	await git(repo, "checkout", "-q", "-b", "sibling");
	await commit("sibling.txt", "the sibling's\n", "on sibling");
	await git(repo, "checkout", "-q", "main");
	for (let nth = 1; nth <= TRUNK_MOVED; nth += 1) {
		await commit(`trunk-${nth}.txt`, `${nth}\n`, `trunk ${nth}`);
	}
	await git(repo, "checkout", "-q", "-b", "topic");
	await commit("mine.txt", "only on topic\n", "mine");
});

afterEach(() => disposeRepo(repo));

/** The commit `ref` names. */
const head = async (ref = "HEAD") => (await git(repo, "rev-parse", ref)).trim();

/** Commit `text` as the file at `path`, on the branch checked out. */
async function commit(path: string, text: string, subject: string) {
	writeFileSync(join(repo, path), text);
	await git(repo, "add", path);
	await git(repo, "commit", "-q", "-m", subject);
}

/** The subjects of the commits above the sibling, oldest first. */
async function above(): Promise<string[]> {
	const said = await git(
		repo,
		"log",
		"--reverse",
		"--format=%s",
		"sibling..HEAD",
	);
	return said.trim().split("\n").filter(Boolean);
}

/** Have the checkout view `remote`'s trunk where local main stands. */
async function views(remote: string) {
	await git(repo, "remote", "add", remote, `/nowhere/${remote}`);
	await git(repo, "update-ref", `refs/remotes/${remote}/main`, "main");
}

/** Give the branch more commits of its own than an unjudged replay takes. */
async function pastTheBound() {
	for (let nth = 0; nth < UNJUDGED_MOST; nth += 1) {
		await git(repo, "commit", "-q", "--allow-empty", "-m", `more ${nth}`);
	}
}

const rebaser = () => createGitRebaser({ exec: spawnExec() });

describe("a replay onto a sibling where origin's trunk isn't viewed", () => {
	it("is judged by the one other remote's trunk, and leaves trunk's commits off", async () => {
		await git(repo, "remote", "add", "origin", "/nowhere/origin");
		await views("upstream");

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(
			outcome,
			"one commit of its own, trunk's three left on trunk",
		).toMatchObject({
			kind: "replayed",
			commits: 1,
			trunk: { name: "upstream/main", left: TRUNK_MOVED },
		});
		expect(outcome, "trunk was judged").not.toHaveProperty("unjudged");
		expect(await above(), "trunk's commits stay off the branch").toEqual([
			"mine",
		]);
	});

	it("is judged by origin's trunk where another remote views one too", async () => {
		await views("upstream");
		await views("origin");

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "origin's trunk is asked first").toMatchObject({
			kind: "replayed",
			commits: 1,
			trunk: { name: "origin/main", left: TRUNK_MOVED },
		});
	});

	it("is judged by the branch another remote's HEAD names as its trunk", async () => {
		await git(repo, "remote", "add", "upstream", "/nowhere/upstream");
		const trunk = "refs/remotes/upstream/trunk";
		await git(repo, "update-ref", trunk, "main");
		await git(repo, "symbolic-ref", "refs/remotes/upstream/HEAD", trunk);

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "that remote's trunk isn't called main").toMatchObject({
			kind: "replayed",
			commits: 1,
			trunk: { name: "upstream/trunk", left: TRUNK_MOVED },
		});
	});

	it("is judged by no remote's trunk whose history the branch shares none of", async () => {
		await git(repo, "remote", "add", "vendor", "/nowhere/vendor");
		const tree = (
			await git(repo, "hash-object", "-w", "-t", "tree", "/dev/null")
		).trim();
		const apart = (await git(repo, "commit-tree", tree, "-m", "apart")).trim();
		await git(repo, "update-ref", "refs/remotes/vendor/main", apart);

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "another repository's trunk judged this one").toMatchObject(
			{ kind: "replayed", unjudged: true },
		);
	});

	it("is judged by neither of two other remotes' trunks", async () => {
		await views("upstream");
		await views("mirror");

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "two trunks name no one trunk").toMatchObject({
			kind: "replayed",
			unjudged: true,
		});
	});

	it("takes trunk's commits when replayed onto that remote's trunk itself", async () => {
		await views("upstream");
		await git(repo, "checkout", "-q", "main");
		await commit("later.txt", "trunk moved on\n", "later on trunk");
		await git(repo, "update-ref", "refs/remotes/upstream/main", "main");
		await git(repo, "checkout", "-q", "topic");

		const outcome = await rebaser().rebase(repo, "upstream/main");

		expect(outcome, "one commit of its own").toMatchObject({
			kind: "replayed",
			commits: 1,
		});
		expect(outcome, "trunk holds all it has").not.toHaveProperty("trunk");
		expect(outcome, "trunk was judged").not.toHaveProperty("unjudged");
		expect(await head("HEAD~1"), "it sits on trunk's tip").toBe(
			await head("main"),
		);
	});
});

describe("a replay no remote's trunk can judge", () => {
	it("is refused before it begins, past the most an unjudged one takes", async () => {
		await pastTheBound();
		const before = await head();

		const outcome = await rebaser().rebase(repo, "sibling");

		const would = UNJUDGED_MOST + 1 + TRUNK_MOVED;
		expect(outcome, "the count is read before any commit moves").toEqual({
			kind: "refused",
			reason: `topic isn't replayed onto sibling: this tree has no remote trunk to judge by, or more than one, so which of the ${would} commits sibling lacks are topic's own isn't known, and a replay of them all would carry trunk's as though they were. Name trunk with trunk, such as trunk:main, and only the commits above it are replayed.`,
		});
		expect(await head(), "the branch stays where it was").toBe(before);
		expect(
			existsSync(join(repo, ".git", "rebase-merge")),
			"no replay was begun",
		).toBe(false);
	});

	it("is refused past that most where two other remotes have a trunk, naming one", async () => {
		await views("upstream");
		await views("mirror");
		await pastTheBound();
		const before = await head();

		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "two trunks judged a replay past the most").toMatchObject({
			kind: "refused",
			reason: expect.stringContaining("such as trunk:mirror/main,"),
		});
		expect(await head(), "the branch stays where it was").toBe(before);
	});

	it("replays as git does under that most, and says trunk went unjudged", async () => {
		const outcome = await rebaser().rebase(repo, "sibling");

		expect(outcome, "a small replay still runs").toMatchObject({
			kind: "replayed",
			commits: 1 + TRUNK_MOVED,
			unjudged: true,
		});
	});

	it("is judged by the trunk the caller names", async () => {
		await pastTheBound();

		const outcome = await rebaser().rebase(repo, "sibling", { trunk: "main" });

		expect(outcome, "only the commits above the named trunk").toMatchObject({
			kind: "replayed",
			commits: UNJUDGED_MOST + 1,
			trunk: { name: "main", left: TRUNK_MOVED },
		});
	});

	it("replays whole onto the trunk the caller names", async () => {
		await git(repo, "checkout", "-q", "main");
		await commit("later.txt", "trunk moved on\n", "later on trunk");
		await git(repo, "checkout", "-q", "topic");

		const outcome = await rebaser().rebase(repo, "main", { trunk: "main" });

		expect(outcome, "every commit is its own").toMatchObject({
			kind: "replayed",
			commits: 1,
		});
		expect(outcome, "none of trunk's is left off").not.toHaveProperty("trunk");
		expect(outcome, "trunk was judged").not.toHaveProperty("unjudged");
	});

	it("is refused by a named trunk git doesn't know", async () => {
		const before = await head();

		const outcome = await rebaser().rebase(repo, "sibling", {
			trunk: "nosuch",
		});

		expect(outcome, "a misspelt trunk judged the replay").toMatchObject({
			kind: "refused",
			reason: expect.stringContaining("which commit nosuch is"),
		});
		expect(await head(), "the branch stays where it was").toBe(before);
	});

	it("takes a trunk named with spaces alone as none named", async () => {
		const outcome = await rebaser().rebase(repo, "sibling", { trunk: " " });

		expect(outcome, "no trunk was named").toMatchObject({
			kind: "replayed",
			unjudged: true,
		});
	});

	it("refuses a named trunk that git would read as an option", async () => {
		const outcome = await rebaser().rebase(repo, "sibling", {
			trunk: "--exec=true",
		});

		expect(outcome, "a dash opens an option, not a commit").toMatchObject({
			kind: "refused",
			reason: expect.stringContaining("opens with a dash"),
		});
	});
});

describe("a named trunk where a remote's is viewed", () => {
	it("judges in the remote's place", async () => {
		await views("origin");
		await git(repo, "update-ref", "refs/remotes/origin/main", "sibling~1");

		const outcome = await rebaser().rebase(repo, "sibling", { trunk: "main" });

		expect(outcome, "the caller's word of trunk wins").toMatchObject({
			kind: "replayed",
			commits: 1,
			trunk: { name: "main", left: TRUNK_MOVED },
		});
	});
});
