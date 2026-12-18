/**
 * The machine's sweep of the trees a carry brought, where a tree
 * nobody holds has work its remote lacks: that work is put aside in
 * its checkout first, read back there and said, and only then does
 * the tree go, forced only where that keep holds a file of it; where
 * it can't be kept so, or stands after all, the tree stands as it was.
 * No git of it starts a program the tree's checkout names.
 * What keeps a tree whatever keep is on offer is told in
 * `carried-swept-kept.test.ts`, the keep itself in
 * `tests/lib/internal/quest/workspace/carried-here.test.ts`.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { LISTED_FIRST_MS } from "../../../lib/core/work/listed-first.ts";
import type { GiveBackGit } from "../../../lib/internal/quest/workspace/carried-here.ts";
import { git } from "../../support/git-fixture.ts";
import {
	AS,
	carriedPassRig,
	carriedTree,
	checkout,
	hypha,
	hyphae,
	lineOf,
	type Passed,
	pass,
	ran,
	records,
	root,
	SESSION,
	standing,
} from "./support/carried-pass.ts";

carriedPassRig();

/** A commit on the tree at `path` that no remote's branch holds. */
async function commitUnpushed(path: string): Promise<void> {
	writeFileSync(join(path, "notes.txt"), "a whole thought\n");
	await git(path, "add", "notes.txt");
	await git(path, ...AS, "commit", "-qm", "a thought");
}

/**
 * A moment after every file a case has written by now: its files
 * carry the machine's own clock, and a keep takes only work that lay
 * still since the tree's first listing.
 */
const afterNow = (): number => Date.now() + 60_000;

/** The refs the checkout holds that keep a tree's work. */
const asides = async (): Promise<string[]> =>
	(await git(checkout, "for-each-ref", "--format=%(refname)", "refs/pi-aside"))
		.split("\n")
		.filter((line) => line !== "");

/** What a pass wrote to the sweep's log, as each line's first key. */
const keys = (logged: readonly Record<string, unknown>[]): string[] =>
	logged.map((line) => Object.keys(line)[0] ?? "");

/** The lines a pass said of the tree at `path`. */
const linesOf = (told: readonly string[], path: string): string[] =>
	told.filter((line) => line.includes(path));

/** The words of the gits a pass ran so far that were told to force. */
const forced = (): string[][] => ran.filter((args) => args.includes("--force"));

/** What a status of the tree at `path` says, asked so that it writes no index. */
const statusOf = (path: string): Promise<string> =>
	git(path, "--no-optional-locks", "status", "--porcelain");

/** A pass that first lists, at `first`, then the one a day on, each noting checkouts in `noted`. */
async function listedThenADayOn(
	first: number,
	noted: string[] = [],
): Promise<{ listing: Passed; due: Passed }> {
	const more = { asides: (one: string) => void noted.push(one) };
	const listing = await pass(first, more);
	return { listing, due: await pass(first + LISTED_FIRST_MS, more) };
}

describe("a carried tree nobody holds that has work its remote lacks", () => {
	it.each([
		[
			"a commit on it that no remote's branch holds",
			commitUnpushed,
			"1 commit on it is on no remote",
			"a whole thought",
			// The keep holds no file of it, so git's own look stands.
			0,
		],
		[
			"a file never added",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "half a thought\n");
			},
			"it holds uncommitted work",
			"half a thought",
			1,
		],
		[
			"a file never added, where its checkout's settings hide such files from a status",
			async (path: string) => {
				await git(checkout, "config", "status.showUntrackedFiles", "no");
				writeFileSync(join(path, "notes.txt"), "half a thought\n");
			},
			"it holds uncommitted work",
			"half a thought",
			1,
		],
		[
			"a commit no remote holds and a file changed since it",
			async (path: string) => {
				await commitUnpushed(path);
				writeFileSync(join(path, "notes.txt"), "and more of it\n");
			},
			"it holds uncommitted work, and 1 commit on it is on no remote",
			"and more of it",
			1,
		],
	])(
		"goes a day after its first listing, its work put aside in its checkout first, where it holds %s",
		async (_what, make, holds, notes, forces) => {
			const path = await carriedTree();
			hyphae.naming.set(SESSION, [hypha("QEST-1")]);
			await make(path);
			const noted: string[] = [];

			const { listing, due } = await listedThenADayOn(afterNow(), noted);

			expect(lineOf(listing.told, path)).toContain(
				`listed now and left standing, since every session its records name ended, by the node's word; a pass a day after its first listing releases it, its work put aside first (${holds}) as a commit under refs/pi-aside/ in its checkout, kept 30 days, and then by \`git worktree remove\` there, forced only where that commit holds a file of it, its branch left there, where it reads the same then.`,
			);
			expect(standing(path)).toBe("gone");
			expect(forced(), "the gits told to force").toHaveLength(forces);
			expect(readdirSync(records), "its records").toEqual([]);
			expect(keys(due.logged)).toEqual([
				"carriedTreeAsked",
				"carriedTreeKeptFirst",
				"carriedTreeReleased",
			]);
			const [ref = ""] = await asides();
			const commit = (await git(checkout, "rev-parse", ref)).trim();
			expect(due.logged[1]).toMatchObject({ ref, commit, checkout });
			expect(await git(checkout, "show", `${ref}:notes.txt`)).toBe(notes);
			const said = `work is put aside as ${ref}, the commit ${commit}, in ${checkout}, kept 30 days there,`;
			const [kept = "", gone = ""] = linesOf(due.told, path);
			expect(kept, "said before the tree is touched").toContain(
				`: its ${said}`,
			);
			expect(gone).toMatch(/: released\.$/);
			expect(
				noted,
				"the checkouts noted as holding kept work, before the keep and once it holds",
			).toEqual([checkout, checkout]);
			const [[, journey = ""] = []] = due.journaled;
			expect(journey).toContain(`Its ${said}`);
			expect(journey).toContain(
				`\`git -C ${checkout} show -s ${ref}\` says how it is brought back.`,
			);
		},
	);

	it("is listed with the work it holds and how that is kept, and nothing changes, where only a list is asked", async () => {
		const path = await carriedTree();
		await commitUnpushed(path);

		const { told } = await pass(afterNow(), { listOnly: true });

		expect(lineOf(told, path)).toContain(
			"would be released, its work put aside first (1 commit on it is on no remote) as a commit under refs/pi-aside/ in its checkout, kept 30 days, and then by `git worktree remove` there, forced only where that commit holds a file of it, its branch left there, since every session its records name ended, by the node's word.",
		);
		expect(told.at(-1)).toContain("a pass would release 1");
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		expect(await asides()).toEqual([]);
		expect(standing(join(root, "carried-trees-listed.json"))).toBe("gone");
	});

	it("stands as it was where its work was written since its first listing, and goes a day after that", async () => {
		const path = await carriedTree();
		const first = afterNow();
		await pass(first);
		// The machine's clock is behind the pass's own, so its index is
		// dated a moment after that listing, as work written since is.
		const since = new Date(first + 60_000);
		await commitUnpushed(path);
		const own = (await git(path, "rev-parse", "--absolute-git-dir")).trim();
		utimesSync(join(own, "index"), since, since);

		const day = await pass(first + LISTED_FIRST_MS);

		expect(lineOf(day.told, path)).toContain(
			"stays, since its work couldn't be put aside first, so it stands: git's index of it changed within the day.",
		);
		expect(keys(day.logged)).toEqual(["carriedTreeAsked", "carriedTreeKept"]);
		expect(await asides()).toEqual([]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		expect(readdirSync(records), "its record stands").toHaveLength(1);
		expect(
			JSON.parse(readFileSync(join(root, "carried-trees-listed.json"), "utf8")),
			"listed anew, from the pass that left it",
		).toEqual({ [path]: first + LISTED_FIRST_MS });

		await pass(first + 2 * LISTED_FIRST_MS);

		expect(standing(path)).toBe("gone");
		expect(await asides()).toHaveLength(1);
	});

	it("stands, nothing kept and nothing forced, where a keep before this one left its index's copy and its work can't be put aside", async () => {
		const path = await carriedTree();
		const own = (await git(path, "rev-parse", "--absolute-git-dir")).trim();
		writeFileSync(join(own, "index.before-aside"), "");
		writeFileSync(join(path, "notes.txt"), "half a thought\n");

		const { due } = await listedThenADayOn(afterNow());

		expect(lineOf(due.told, path)).toContain(
			"stays, since its work couldn't be put aside first, so it stands:",
		);
		expect(await asides()).toEqual([]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		expect(
			await git(path, "status", "--porcelain"),
			"its work, as unstaged as it was",
		).toBe("?? notes.txt");
		expect(forced(), "the gits told to force").toEqual([]);
	});

	it("goes, the files gone from it kept as work nobody committed, where a removal stopped part way left it so", async () => {
		const path = await carriedTree();
		const [name = ""] = (await git(path, "ls-files")).split("\n");
		rmSync(join(path, name));

		const { listing } = await listedThenADayOn(afterNow());

		expect(lineOf(listing.told, path)).toContain(
			"its work put aside first (it holds uncommitted work)",
		);
		expect(standing(path)).toBe("gone");
		const [ref = ""] = await asides();
		expect(
			(await git(checkout, "ls-tree", "-r", "--name-only", ref)).split("\n"),
			"the files the keep holds",
		).not.toContain(name);
	});

	it("stands as it was, its record put back, its work kept and said, where git then won't remove it, and goes a day on", async () => {
		const path = await carriedTree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const exec = spawnExec({ timeoutMs: 60_000 });
		const wontRemove: GiveBackGit = {
			exec: async (command, args) =>
				args.includes("worktree") && args.includes("remove")
					? { code: 1, stdout: "", stderr: "a case has this git fail" }
					: exec(command, args),
			fenced: false,
		};
		const first = afterNow();
		await pass(first);

		const { told, logged } = await pass(first + LISTED_FIRST_MS, {
			sight: { git: wontRemove },
		});

		const [ref = ""] = await asides();
		const [kept = "", stays = ""] = linesOf(told, path);
		expect(kept).toContain(`: its work is put aside as ${ref}, the commit `);
		expect(stays).toContain(
			"its work as it then was is kept, for 30 days, by the ref said before this, and its index is put back as it was",
		);
		expect(await statusOf(path), "its work, as unstaged as it was").toBe(
			"?? notes.txt",
		);
		expect(keys(logged)).toEqual([
			"carriedTreeAsked",
			"carriedTreeKeptFirst",
			"carriedTreeKept",
		]);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		const [record = ""] = readdirSync(records);
		expect(
			JSON.parse(readFileSync(join(records, record), "utf8")),
			"its record, as it read before the take",
		).toMatchObject({ sessions: [SESSION] });

		await pass(first + 2 * LISTED_FIRST_MS);

		expect(standing(path)).toBe("gone");
		expect(await asides(), "a ref for each keep of it").toHaveLength(2);
	});

	it("stands, nothing forced, its work as the keep found it kept, where a file is written to it as its checkout reads the keep back", async () => {
		const path = await carriedTree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const exec = spawnExec({ timeoutMs: 60_000 });
		// Past the keep's own last look at the tree, and before the
		// take's: nothing holds a tree still between the two.
		const writtenLate: GiveBackGit = {
			exec: async (command, args) => {
				if (args.includes("merge-base")) {
					writeFileSync(join(path, "late.txt"), "written as it was kept\n");
				}
				return exec(command, args);
			},
			fenced: false,
		};
		const first = afterNow();
		await pass(first);

		const { told } = await pass(first + LISTED_FIRST_MS, {
			sight: { git: writtenLate },
		});

		expect(linesOf(told, path).at(-1)).toContain(
			"stays, since a file of it was written as its work was put aside; its work as it then was is kept, for 30 days, by the ref said before this, and its index is put back as it was.",
		);
		expect(forced(), "the gits told to force").toEqual([]);
		expect(await statusOf(path)).toBe("?? late.txt\n?? notes.txt");
		const [ref = ""] = await asides();
		expect(
			(await git(checkout, "ls-tree", "-r", "--name-only", ref)).split("\n"),
			"the files the keep holds",
		).not.toContain("late.txt");
	});

	it("starts no hook written to its checkout after the take looked at its settings", async () => {
		const path = await carriedTree();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const first = afterNow();
		await pass(first);
		const ranAt = join(root, "hook-ran");
		const hooks = join(checkout, ".git", "hooks");
		const exec = spawnExec({ timeoutMs: 60_000 });
		// Written as the keep's first staging is asked for, past every
		// look at the tree's settings: git runs it at each write of an
		// index, unless told to take no hook from the repository.
		const hookedLate: GiveBackGit = {
			exec: async (command, args) => {
				if (args.includes("add") && !existsSync(`${ranAt}.laid`)) {
					mkdirSync(hooks, { recursive: true });
					writeFileSync(
						join(hooks, "post-index-change"),
						`#!/bin/sh\n: > '${ranAt}'\n`,
						{ mode: 0o755 },
					);
					writeFileSync(`${ranAt}.laid`, "");
				}
				return exec(command, args);
			},
			fenced: false,
		};

		await pass(first + LISTED_FIRST_MS, { sight: { git: hookedLate } });

		expect(standing(path)).toBe("gone");
		expect(await asides()).toHaveLength(1);
		expect(standing(join(hooks, "post-index-change"))).toBe("stands");
		expect(standing(ranAt), "what the hook leaves where it ran").toBe("gone");
	});

	it("stands, nothing put aside, where its checkout can't be noted as one that holds kept work", async () => {
		const path = await carriedTree();
		await commitUnpushed(path);
		const first = afterNow();
		const more = {
			asides: () => {
				throw new Error("the note of checkouts couldn't be written");
			},
		};
		await pass(first, more);

		const { told } = await pass(first + LISTED_FIRST_MS, more);

		expect(lineOf(told, path)).toContain(
			"stays, since its checkout couldn't be noted as one that holds kept work, so nothing of it was put aside and it stands: the note of checkouts couldn't be written.",
		);
		expect(standing(join(path, "notes.txt"))).toBe("stands");
		expect(await asides()).toEqual([]);
	});

	it("goes all the same, said, where its checkout can't be noted again once it holds the ref", async () => {
		const path = await carriedTree();
		await commitUnpushed(path);
		const first = afterNow();
		let asked = 0;
		const more = {
			asides: () => {
				asked += 1;
				if (asked === 2) {
					throw new Error("the note of checkouts couldn't be written");
				}
			},
		};
		await pass(first, more);

		const { told } = await pass(first + LISTED_FIRST_MS, more);

		expect(standing(path)).toBe("gone");
		expect(await asides()).toHaveLength(1);
		expect(told.join("\n")).toContain(
			`carried tree ${path}: ${checkout} couldn't be noted again as holding that ref: the note of checkouts couldn't be written.`,
		);
	});
});
