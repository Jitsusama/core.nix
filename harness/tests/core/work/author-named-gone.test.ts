/**
 * Staging paths by name where one of them is gone, against git itself.
 *
 * `git add` refuses every path it was handed when one of them is in
 * neither the working tree nor the index, and that is what the old side
 * of a `git mv` is, and a file `git rm` took: the index already holds
 * the removal, so there is nothing left to add and nothing wrong. Five
 * records in a day failed on it. A path that is in the head commit too
 * is the only kind worth refusing, and the refusal has to name it, since
 * git names the first alone.
 */

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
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

	it("stages the removal of a tracked file that is gone from the tree alone", async () => {
		rmSync(join(repo, "old.ts"));

		await author().stage(repo, ["old.ts"]);

		expect(await staged()).toBe("D\told.ts");
	});
});

describe("staging a named path that is nowhere", () => {
	it("refuses, naming the path and that the others were not staged, with a way on", async () => {
		await git(repo, "mv", "old.ts", "new.ts");
		writeFileSync(join(repo, "kept.ts"), "// kept, and changed\n");

		const refused = await author()
			.stage(repo, ["kept.ts", "never.ts", "old.ts", "new.ts"])
			.catch((error: unknown) => String(error));

		expect(refused).toContain('"never.ts" is in none of');
		expect(refused).toContain("the 3 other paths named were not staged");
		expect(refused).toMatch(/git status --short.*record again\.$/s);
		expect(
			await staged(),
			"nothing staged beyond the rename git itself staged",
		).toBe("A\tnew.ts\nD\told.ts");
	});

	it("names every such path, and says nothing of others where none was named", async () => {
		const refused = await author()
			.stage(repo, ["never.ts", "nor/this.ts"])
			.catch((error: unknown) => String(error));

		expect(refused).toContain('"never.ts" and "nor/this.ts" are in none of');
		expect(refused).not.toContain("other path");
	});

	// An empty folder lists no file, and is in the tree all the same.
	it("names no empty folder, which git takes and adds nothing for", async () => {
		mkdirSync(join(repo, "empty"));

		const refused = await author()
			.stage(repo, ["empty", "never.ts"])
			.catch((error: unknown) => String(error));

		expect(refused).toContain('"never.ts" is in none of');
		expect(refused).toContain("the 1 other path named was not staged");
	});

	// An ignored file is in the tree, so it is git's to refuse, in its words.
	it("leaves a failure of another kind in git's own words", async () => {
		writeFileSync(join(repo, ".gitignore"), "*.log\n");
		writeFileSync(join(repo, "run.log"), "a line\n");
		await git(repo, "rm", "-q", "old.ts");

		const refused = await author()
			.stage(repo, ["old.ts", "run.log"])
			.catch((error: unknown) => String(error));

		expect(refused).toMatch(/^Error: Staging work in .* failed: /);
		expect(refused).toContain("run.log");
		expect(existsSync(join(repo, "run.log")), "the file is left").toBe(true);
	});
});
