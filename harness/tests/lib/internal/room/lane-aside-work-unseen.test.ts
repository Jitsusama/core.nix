/**
 * What a keep of a folder's git work would pass over unseen, and
 * what it would remove or weigh wrongly: a file git is told to skip,
 * a submodule's store with no files, an environment that names
 * another repository, files moved aside that are a link, past the
 * bound or under a read-only folder, a bundle weighed by its commits
 * alone, a keep before whose copy of the moved files changed, and a
 * folder beside the keeps that is no keep.
 */

import { randomBytes } from "node:crypto";
import {
	chmodSync,
	mkdirSync,
	readdirSync,
	rmSync,
	symlinkSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { PATCH_MOST } from "../../../../lib/internal/room/lane-aside-keep.ts";
import { workKept } from "../../../../lib/internal/room/lane-aside-work.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	commit,
	exec,
	folder,
	removeAll,
} from "../carry/support/machines.ts";
import { asideIn, keepOf, keepsIn, NAME, NOTE, NOW } from "./support/aside.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const aside = () => asideIn(made);

/** `exec`, and every command it was asked to run. */
function listening(): { heard: string[][]; exec: Exec } {
	const heard: string[][] = [];
	return {
		heard,
		exec: (command, args) => {
			heard.push([command, ...args]);
			return exec(command, args);
		},
	};
}

/** The folder of files moved aside in `clone`'s git folder, holding one run with one file. */
function movedAside(clone: string): string {
	const run = join(clone, ".git", "kept-aside", "run");
	mkdirSync(run, { recursive: true });
	writeFileSync(join(run, "a"), "moved\n");
	return run;
}

describe("a folder set aside holding git work no status shows", () => {
	it("stays aside where a file stands that its index says to skip, which no patch takes", async () => {
		const { at, clone, asking, kept } = await aside();
		await git(clone, "update-index", "--skip-worktree", "README.md");
		writeFileSync(join(clone, "README.md"), "changed where git skips\n");
		expect(await git(clone, "status", "--porcelain")).toBe("");

		const work = await workKept(asking, at, NOTE);

		expect(work).toContain(
			`the repository at ${clone} holds a file no patch of its changes takes (It holds README.md, which git is told to pass over`,
		);
		expect(keepsIn(kept)).toEqual([]);
	});

	it("stays aside where a submodule's store lies in a repository's git folder with no files of its own in the folder", async () => {
		const { at, clone, asking, kept } = await aside();
		const other = await bareOrigin(made);
		await git(
			clone,
			"-c",
			"protocol.file.allow=always",
			"submodule",
			"add",
			"-q",
			other,
			"sub",
		);
		const whole = await workKept(asking, at, NOTE);
		await git(clone, "submodule", "deinit", "-q", "-f", "sub");

		const work = await workKept(
			{ ...asking, now: () => NOW + 60_000 },
			at,
			NOTE,
		);

		expect(keepOf(whole).asked).toBe(2);
		expect(work).toBe(
			`the repository at ${clone} holds a submodule's store at ${join(clone, ".git", "modules", "sub")} whose files lie nowhere in the folder, so no git of the sweep keeps what it holds`,
		);
		expect(keepsIn(kept)).toEqual([`${NAME}/20261219T090000000Z`]);
	});

	it("stays aside, no git run, where the sweeper's own environment names a repository for every git", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		const { heard, exec: heardExec } = listening();

		const work = await workKept(
			{ ...asking, exec: heardExec, env: { GIT_DIR: "/elsewhere/.git" } },
			at,
			NOTE,
		);

		expect(work).toBe(
			"the sweeper's own environment sets GIT_DIR, under which a git reads another repository than the one it is run in",
		);
		expect(heard).toEqual([]);
		expect(keepsIn(kept)).toEqual([]);
	});
});

describe("the files a history guard moved aside in a folder set aside", () => {
	it("keep the folder aside where what lies at their place is a link, which a copy would keep as a link", async () => {
		const { at, clone, asking, kept } = await aside();
		const elsewhere = folder(made, "elsewhere");
		writeFileSync(join(elsewhere, "a"), "not in the git folder\n");
		symlinkSync(elsewhere, join(clone, ".git", "kept-aside"));

		expect(await workKept(asking, at, NOTE)).toBe(
			`the repository at ${clone} holds files a history guard moved aside that couldn't be kept: ${join(clone, ".git", "kept-aside")} is no real folder`,
		);
		expect(keepsIn(kept)).toEqual([]);
	});

	it("keep the folder aside before any bundle is written or any file summed where they hold more than a keep takes", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		const big = join(movedAside(clone), "built.bin");
		writeFileSync(big, "");
		truncateSync(big, PATCH_MOST + 1);
		const { heard, exec: heardExec } = listening();

		const work = await workKept({ ...asking, exec: heardExec }, at, NOTE);

		expect(work).toBe(
			`the repository at ${clone} holds ${PATCH_MOST + 7} bytes in files a history guard moved aside, more than the ${PATCH_MOST} a keep takes of them`,
		);
		expect(heard.filter((ran) => ran.includes("bundle"))).toEqual([]);
		expect(keepsIn(kept)).toEqual([]);
	});

	it("leave nothing of a keep that fails after them, though a folder among them lets nothing be written in it", async () => {
		const { at, clone, asking, kept } = await aside();
		const locked = join(movedAside(clone), "locked");
		mkdirSync(locked);
		writeFileSync(join(locked, "b"), "under a folder nothing writes in\n");
		chmodSync(locked, 0o555);
		const full = "the disk it lies on is 91% full";
		let asked = 0;
		const room = () => {
			asked += 1;
			return asked > 1 ? full : undefined;
		};

		try {
			expect(await workKept({ ...asking, room }, at, NOTE)).toBe(full);
			expect(keepsIn(kept)).toEqual([]);
		} finally {
			chmodSync(locked, 0o755);
		}
	});

	it.each<[string, (copy: string) => void]>([
		[
			"a file of its copy was written over",
			(copy) => writeFileSync(join(copy, "run", "a"), "other\n"),
		],
		["its copy is gone", (copy) => rmSync(copy, { recursive: true })],
	])(
		"are kept afresh, beside a keep before that held them, where %s",
		async (_what, spoil) => {
			const { at, clone, asking, kept } = await aside();
			movedAside(clone);
			const first = keepOf(await workKept(asking, at, NOTE));
			spoil(join(first.at, "repository-1.kept-aside"));

			const again = await workKept({ ...asking, now: () => NOW + 60_000 }, at, {
				...NOTE,
				kept: { at: first.at },
			});

			expect(keepOf(again).at).toBe(join(kept, NAME, "20261219T090100000Z"));
			expect(keepsIn(kept)).toHaveLength(2);
		},
	);
});

describe("the disk's room for a keep of a folder set aside", () => {
	it("is asked for the bundle's files as well as its commits, and twice over, since the read of its pack writes them again", async () => {
		const { at, clone, asking } = await aside();
		writeFileSync(join(clone, "built.bin"), randomBytes(8192));
		await git(clone, "add", "built.bin");
		await git(clone, "commit", "-q", "-m", "feat: a file git can't make small");
		const asked: number[] = [];
		const room = (more: number) => {
			asked.push(more);
			return undefined;
		};

		keepOf(await workKept({ ...asking, room }, at, NOTE));

		expect(asked[0]).toBeGreaterThanOrEqual(2 * 8192);
	});
});

describe("a folder beside the keeps of a folder set aside", () => {
	it("stays where its name is no keep's, and goes where it is a keep a pass cut short left", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		keepOf(await workKept(asking, at, NOTE));
		mkdirSync(join(kept, NAME, "20261219T085900000Z"));
		mkdirSync(join(kept, NAME, "restore"));
		writeFileSync(join(kept, NAME, "restore", "notes.md"), "a person's\n");

		await workKept({ ...asking, now: () => NOW + 60_000 }, at, NOTE);

		expect(readdirSync(join(kept, NAME)).sort()).toEqual([
			"20261219T090000000Z",
			"restore",
		]);
	});
});
