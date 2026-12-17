/**
 * Staging paths by name where one of them is gone, against git itself.
 *
 * `git add` refuses every path it was handed when one of them is in
 * neither the working tree nor the index, and that is what the old side
 * of a `git mv` is, and a file `git rm` took: the index already holds
 * the removal, so there is nothing left to add and nothing wrong. Only a
 * path in none of the tree, the index and the head commit is worth
 * refusing, and the refusal has to name it, since git names the first
 * alone.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { createGitAuthor } from "../../../lib/core/work/index.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

let repo: string;

/** A repo whose head holds `old.ts`, `kept.ts` and two files in `gone/`. */
beforeEach(async () => {
	repo = await freshRepo("author-named-gone");
	mkdirSync(join(repo, "gone"));
	for (const path of ["old.ts", "kept.ts", "gone/a.ts", "gone/b.ts"]) {
		writeFileSync(join(repo, path), `// ${path}\n`);
	}
	await git(repo, "add", "-A");
	await git(repo, "commit", "-qm", "four files");
});

afterEach(() => disposeRepo(repo));

const author = () => createGitAuthor({ exec: spawnExec() });

/** What staging `paths` is refused with, or nothing where it is not. */
const refusal = (paths: string[]) =>
	author()
		.stage(repo, paths)
		.then(
			() => undefined,
			(error: unknown) => String(error),
		);

/** What the index holds beyond the head commit, a status and a path a line. */
const staged = () =>
	git(repo, "diff", "--cached", "--no-renames", "--name-status");

describe("staging a named path whose file is gone", () => {
	it("stages a rename named by both its old path and its new", async () => {
		await git(repo, "mv", "old.ts", "new.ts");

		await author().stage(repo, ["old.ts", "new.ts"]);

		expect(await staged()).toBe("A\tnew.ts\nD\told.ts");
	});

	it("stages the rest where one path's removal is staged already", async () => {
		await git(repo, "rm", "-q", "old.ts");
		writeFileSync(join(repo, "kept.ts"), "// kept, and changed\n");

		await author().stage(repo, ["old.ts", "kept.ts"]);

		expect(await staged()).toBe("M\tkept.ts\nD\told.ts");
	});

	it("stages nothing more where every path's removal is staged already", async () => {
		await git(repo, "rm", "-q", "-r", "gone", "old.ts");
		writeFileSync(join(repo, "kept.ts"), "// kept, changed and not named\n");

		await author().stage(repo, ["gone", "old.ts"]);

		expect(await staged()).toBe("D\tgone/a.ts\nD\tgone/b.ts\nD\told.ts");
	});

	// Git's own add does this one, so it passed before the others did: it
	// is held here so the paths that are gone are all told in one place.
	it("stages the removal of a tracked file that is gone from the tree alone", async () => {
		rmSync(join(repo, "old.ts"));

		await author().stage(repo, ["old.ts"]);

		expect(await staged()).toBe("D\told.ts");
	});

	// Untracking a file and ignoring it leaves it on disk, where git's add
	// refuses it as ignored: its removal is what there is to record.
	it("stages the rest where a path's removal is staged and its file stays, ignored", async () => {
		await git(repo, "rm", "-q", "--cached", "old.ts");
		writeFileSync(join(repo, ".gitignore"), "old.ts\n");

		await author().stage(repo, ["old.ts", ".gitignore"]);

		expect(await staged()).toBe("A\t.gitignore\nD\told.ts");
	});

	// A sparse index leaves a removal outside its cone out of a diff asked
	// by that path, so the head commit is what says the path was tracked.
	it("stages the rest where the removal is of a path a sparse index leaves out", async () => {
		await git(repo, "sparse-checkout", "init", "--cone", "--sparse-index");
		await git(repo, "rm", "-q", "--sparse", "gone/a.ts");
		writeFileSync(join(repo, "kept.ts"), "// kept, and changed\n");

		await author().stage(repo, ["gone/a.ts", "kept.ts"]);

		expect(await staged()).toBe("D\tgone/a.ts\nM\tkept.ts");
	});
});

describe("staging a named path that is nowhere", () => {
	it("refuses, naming the path and that the others were left, with a way on", async () => {
		await git(repo, "mv", "old.ts", "new.ts");
		writeFileSync(join(repo, "kept.ts"), "// kept, and changed\n");

		const refused = await refusal(["kept.ts", "never.ts", "old.ts", "new.ts"]);

		expect(refused).toMatch(/^Error: No path was staged in \S+: "never\.ts" /);
		expect(refused).toContain(
			'"never.ts" is in none of its working tree, its index and its head ' +
				"commit, so git has no change of it to record, and the 3 other " +
				"paths named were left as they were. Name it as `git -C ",
		);
		expect(refused).toContain(
			`\`git -C ${repo} status --short --untracked-files=all\` spells it, ` +
				"or leave it out if it is not listed there, and record again.",
		);
		expect(
			await staged(),
			"nothing staged beyond the rename git itself staged",
		).toBe("A\tnew.ts\nD\told.ts");
	});

	it("names every such path, and says nothing of others where none was named", async () => {
		const refused = await refusal(["never.ts", "nor/this.ts"]);

		expect(refused).toContain(
			'"never.ts" and "nor/this.ts" are in none of its working tree, its ' +
				"index and its head commit, so git has no change of them to " +
				"record. Name each as `git -C ",
		);
		expect(refused).not.toContain("other path");
	});

	// An empty folder lists no file, and is in the tree all the same.
	it("names three such paths and no empty folder, which git takes and adds nothing for", async () => {
		mkdirSync(join(repo, "empty"));

		const refused = await refusal(["a.ts", "empty", "b.ts", "c.ts"]);

		expect(refused).toContain('"a.ts", "b.ts" and "c.ts" are in none of');
		expect(refused).toContain(
			"and the 1 other path named was left as it was. Name each as",
		);
	});
});

describe("staging a named path git refuses for another cause", () => {
	/** A file git ignores, a file beyond a link, and a staged removal. */
	beforeEach(async () => {
		writeFileSync(join(repo, ".gitignore"), "*.log\n");
		writeFileSync(join(repo, "run.log"), "a line\n");
		symlinkSync("gone", join(repo, "link"));
		await git(repo, "rm", "-q", "old.ts");
	});

	// Each stands on disk, so none is nowhere, and what is wrong with it
	// is git's to say: an add of the rest, or the first add's own failure.
	it.each([
		["an ignored file beside a staged removal", ["old.ts", "run.log"]],
		["an ignored file alone", ["run.log"]],
		["a file beyond a link, beside a staged removal", ["old.ts", "link/a.ts"]],
		["a path outside the tree", ["../outside.ts"]],
	])("leaves %s in git's own words", async (_, paths) => {
		const refused = await refusal(paths);

		expect(refused).toMatch(/^Error: Staging work in \S+ failed: /);
		expect(refused).toContain(paths.at(-1));
		expect(refused).not.toContain("in none of");
	});
});
