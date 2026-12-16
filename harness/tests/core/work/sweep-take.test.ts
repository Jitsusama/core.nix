/**
 * What the sweep reads of a tree it has moved aside, just before the
 * tree goes, against real git: the last look there is, since nothing
 * after it asks git whether the tree may be removed.
 */

import { afterEach, describe, expect, it } from "vitest";
import { whyGitKeeps } from "../../../lib/core/work/sweep-take.ts";
import { disposeRepo, git } from "../../support/git-fixture.ts";
import { emptiedSnapshot as emptiedIn } from "./support/emptied-snapshot.ts";
import { monitorWatch } from "./support/monitor-off.ts";
import { exec } from "./support/sweep-live.ts";

const made: string[] = [];
afterEach(() => {
	for (const dir of made.splice(0)) disposeRepo(dir);
});

/** What git's remove would say of a tree holding a change. */
const CHANGED = "it contains modified or untracked files";

/** A snapshot holding only a file deleted and not staged. */
const emptiedSnapshot = () => emptiedIn("sweep-take", made);

describe("why git would keep a snapshot holding only files deleted and not staged", () => {
	it("says nothing while it stands detached at the pin it was offered at", async () => {
		const { tree, commit } = await emptiedSnapshot();

		expect(await whyGitKeeps(exec, tree, commit)).toBeUndefined();
	});

	it("reads its index with git's file monitor off, the listing and the status alike", async () => {
		const { tree, commit } = await emptiedSnapshot();
		const { read, leftOn, watched } = monitorWatch(exec);

		await whyGitKeeps(watched, tree, commit);

		expect(read, "the reads of its index").toEqual([
			{ command: "ls-files", tree },
			{ command: "status", tree },
		]);
		expect(leftOn, "the reads that left the monitor on").toEqual([]);
	});

	it("keeps it where no pin was given, as git's own remove would", async () => {
		const { tree } = await emptiedSnapshot();

		expect(await whyGitKeeps(exec, tree)).toBe(CHANGED);
	});

	it("keeps it once its HEAD has left the pin", async () => {
		const { tree, commit } = await emptiedSnapshot();
		// Held by the tree's own HEAD and reflog alone, which go with it.
		await git(tree, "commit", "-q", "--allow-empty", "-m", "made here");

		expect(await whyGitKeeps(exec, tree, commit)).toBe(CHANGED);
	});

	it("keeps it once it is put on a branch at its pin", async () => {
		const { tree, commit } = await emptiedSnapshot();
		// Deletions on a branch are work begun there.
		await git(tree, "switch", "-q", "-c", "begun-since");

		expect(await whyGitKeeps(exec, tree, commit)).toBe(CHANGED);
	});
});
