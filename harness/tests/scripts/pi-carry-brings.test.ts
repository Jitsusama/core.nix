/**
 * pi-carry brings FOLDER: whether a session's own carry would bring
 * the checkout it was started in, asked on the machine it would leave
 * by whatever moves idle sessions off it. That program runs outside
 * every fence, as the person, for each such session again and again,
 * so the answer is one line and an exit it can read, and asking starts
 * no program the checkout's own settings name and changes nothing.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	statSync,
	writeFileSync,
} from "node:fs";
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
		join(one.home, "projects", "app"),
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

	it("exits 1 for a folder that is no checkout's top", async () => {
		const { env, home, tree } = await machine();
		mkdirSync(join(home, "notes"));

		const plain = await piCarrySaid(env, "brings", join(home, "notes"));
		const gone = await piCarrySaid(env, "brings", join(home, "nowhere"));
		const inside = await piCarrySaid(env, "brings", join(tree, ".git"));

		expect([plain.code, gone.code, inside.code]).toEqual([1, 1, 1]);
		expect(
			[plain, gone, inside].map((said) => linesOf(said.stdout).length),
			"each in one line",
		).toEqual([1, 1, 1]);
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

	it("starts no program the checkout's own settings name, and changes nothing in it", async () => {
		const { env, home, tree } = await machine();
		const ran = join(home, "ran");
		const program = join(home, "program.sh");
		writeFileSync(program, `#!/bin/sh\necho ran >> '${ran}'\ncat\n`);
		chmodSync(program, 0o755);
		writeFileSync(join(tree, ".gitattributes"), "* filter=marks\n");
		await git(tree, "config", "filter.marks.clean", program);
		await git(tree, "config", "filter.marks.smudge", program);
		// A monitor is given no input to end on, so this one reads none.
		const monitor = join(home, "monitor.sh");
		writeFileSync(monitor, `#!/bin/sh\necho ran >> '${ran}'\n`);
		chmodSync(monitor, 0o755);
		await git(tree, "config", "core.fsmonitor", monitor);
		await git(tree, "config", "core.hooksPath", join(home, "hooks"));
		mkdirSync(join(home, "hooks"));
		for (const hook of ["post-index-change", "reference-transaction"]) {
			writeFileSync(
				join(home, "hooks", hook),
				`#!/bin/sh\necho ran >> '${ran}'\n`,
			);
			chmodSync(join(home, "hooks", hook), 0o755);
		}
		await git(tree, "worktree", "add", "-q", join(home, "linked"), "-b", "a");
		// Whatever making the worktree ran is not what is asked after.
		const before = filesIn(tree);
		const marked = existsSync(ran) ? statSync(ran).size : 0;

		const said = await piCarrySaid(env, "brings", tree);

		expect(said.code, said.stderr).toBe(0);
		expect(
			existsSync(ran) ? statSync(ran).size : 0,
			"no program its settings name ran",
		).toBe(marked);
		expect(filesIn(tree), "and no file of it, or of its git, changed").toEqual(
			before,
		);
	});
});
