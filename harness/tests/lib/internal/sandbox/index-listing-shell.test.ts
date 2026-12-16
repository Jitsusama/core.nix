/**
 * The shell an index is listed with
 * (lib/internal/sandbox/index-gitlinks.ts, `listingShell`): the
 * system's own, found where root alone keeps one, whatever PATH holds.
 * The sweep a cloud machine's unit runs has a PATH of the few programs
 * it names, with no `sh` among them, and every git it asked of a tree
 * was refused for an index the guard couldn't list. Real git and a
 * real PATH, since what is told is which program started.
 */

import {
	accessSync,
	constants,
	mkdtempSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	gitlinksNow,
	listed,
	listingShell,
} from "../../../../lib/internal/sandbox/index-gitlinks.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";

/** The programs a listing runs beside its shell. */
const BESIDE = ["git", "grep", "tr"];

let repo: string;
let bin: string;
let path: string | undefined;

/** Where PATH holds `program`, as this process would run it. */
function onPath(program: string): string {
	for (const folder of (process.env.PATH ?? "").split(delimiter)) {
		const at = join(folder, program);
		try {
			accessSync(at, constants.X_OK);
			return at;
		} catch {
			// Not in this folder.
		}
	}
	throw new Error(`${program} isn't on PATH`);
}

beforeEach(async () => {
	repo = await freshRepo("index-listing-shell");
	bin = mkdtempSync(join(tmpdir(), "listing-shell-"));
	for (const program of BESIDE) {
		symlinkSync(onPath(program), join(bin, program));
	}
	path = process.env.PATH;
});

afterEach(() => {
	process.env.PATH = path;
	rmSync(bin, { recursive: true, force: true });
	disposeRepo(repo);
});

describe("the shell an index is listed with", () => {
	it("is the system's own, by its name in the first folder root alone keeps one in", () => {
		const kept = new Set(["/bin", "/usr/bin"]);

		expect(listingShell((folder) => kept.has(folder))).toBe("/bin/sh");
	});

	it("is whichever PATH finds where root keeps none, as it was", () => {
		expect(listingShell(() => false)).toBe("sh");
	});

	// A machine whose own shell no folder of root's keeps lists as before,
	// by PATH, so there is nothing here to tell.
	it.skipIf(listingShell() === "sh")(
		"lists an index where PATH holds git and no shell",
		async () => {
			const head = (await git(repo, "rev-parse", "HEAD")).trim();
			await git(
				repo,
				"update-index",
				"--add",
				"--cacheinfo",
				`160000,${head},inner`,
			);
			process.env.PATH = bin;

			expect(listed(["-C", repo], join(repo, ".git")), "the look's").toEqual([
				"inner",
			]);
			expect(
				(await gitlinksNow(["-C", repo]))?.map(String),
				"the reading made off pi's loop",
			).toEqual(["inner"]);
		},
	);
});
