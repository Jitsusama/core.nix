/**
 * pi-carry brings FOLDER: whether a session's own carry would bring
 * the checkout it was started in, asked on the machine it would leave
 * by whatever moves idle sessions off it. That program runs outside
 * every fence, as the person, for each such session again and again,
 * so the answer is one line and an exit it can read, and asking
 * changes nothing in the checkout.
 */

import { mkdirSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
import { machineIn, piCarrySaid } from "./support/carry-machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine, and a checkout of its own there with work no remote has. */
async function machine() {
	const one = machineIn(made, "kestrel", folder(made, "cache"));
	const tree = await cloneAt(
		await bareOrigin(made),
		// Under `src`, where the fence keeps a repository's settings.
		join(one.home, "src", "app"),
	);
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	writeFileSync(join(tree, "README.md"), "changed, never committed\n");
	writeFileSync(join(tree, "draft.txt"), "never added\n");
	return { ...one, tree };
}

/** The lines `stdout` holds. */
const linesOf = (stdout: string) =>
	stdout.split("\n").filter((line) => line !== "");

/** Every file under `dir`, with its size and when it was last written. */
function filesIn(dir: string): string[] {
	return readdirSync(dir, { recursive: true, encoding: "utf8" })
		.sort()
		.map((name) => {
			const at = statSync(join(dir, name));
			return `${name} ${at.isDirectory() ? "" : `${at.size} ${at.mtimeMs}`}`;
		});
}

describe("pi-carry brings", () => {
	it("exits 0 and says in one line that the carry brings a checkout with work no remote has", async () => {
		const { env, tree } = await machine();

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain(tree);
		expect(said.stdout).toContain("whole");
	});

	it("exits 0 for a checkout that holds nothing of its own, saying its session leaves nothing of it behind", async () => {
		const { env, home } = await machine();
		const clean = await cloneAt(
			await bareOrigin(made),
			join(home, "src", "clean"),
		);

		const said = await piCarrySaid(env, "brings", clean);

		expect(said.code, said.stderr).toBe(0);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain("leaves nothing of it behind");
	});

	it("says how many worktrees linked to it stay", async () => {
		const { env, home, tree } = await machine();
		await git(tree, "worktree", "add", "-q", join(home, "linked"), "-b", "a");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(said.stdout).toContain("the 1 worktree linked to it");
	});

	it("exits 1 and says in one line what it would not bring, a bisect half done", async () => {
		const { env, tree } = await machine();
		await git(tree, "bisect", "start");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(1);
		expect(linesOf(said.stdout), "one line").toHaveLength(1);
		expect(said.stdout).toContain("a bisect is half done in it");
	});

	it("exits 1 for a folder in no checkout, one that is gone, a checkout's own git folder, and a checkout whose settings the fence doesn't keep", async () => {
		const { env, home, tree } = await machine();
		mkdirSync(join(home, "notes"));
		const unkept = await cloneAt(
			await bareOrigin(made),
			join(home, "projects", "app"),
		);
		writeFileSync(join(unkept, "draft.txt"), "never added\n");

		const plain = await piCarrySaid(env, "brings", join(home, "notes"));
		const gone = await piCarrySaid(env, "brings", join(home, "nowhere"));
		const inside = await piCarrySaid(env, "brings", join(tree, ".git"));
		const outside = await piCarrySaid(env, "brings", unkept);

		const all = [plain, gone, inside, outside];
		expect(all.map((said) => said.code)).toEqual([1, 1, 1, 1]);
		expect(
			all.map((said) => linesOf(said.stdout).length),
			"each in one line",
		).toEqual([1, 1, 1, 1]);
		expect(outside.stdout).toContain("a sandboxed command can write");
	});

	it("exits 66, with why on stderr and nothing on stdout, for a checkout git can't read", async () => {
		const { env, tree } = await machine();
		// A head git can't follow: every question of it ends 128.
		writeFileSync(join(tree, ".git", "HEAD"), "no head\n");

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stdout).toBe(66);
		expect(said.stdout).toBe("");
		expect(said.stderr).toContain("wasn't read: Git ended 128 reading it");
	});

	it.each([
		["no folder", []],
		["two folders", ["/a", "/b"]],
		["a folder not named whole", ["projects/app"]],
		["a word it doesn't take", ["/a", "--session", "s-1"]],
	])("exits 64 when asked with %s", async (_how, words) => {
		const { env } = await machine();

		const said = await piCarrySaid(env, "brings", ...words);

		expect(said.code, said.stdout).toBe(64);
	});

	it("writes nothing in the checkout, or in its git folder", async () => {
		const { env, home, tree } = await machine();
		await git(tree, "worktree", "add", "-q", join(home, "linked"), "-b", "a");
		const before = filesIn(tree);

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(filesIn(tree), "no file of it, or of its git, changed").toEqual(
			before,
		);
	});
});
