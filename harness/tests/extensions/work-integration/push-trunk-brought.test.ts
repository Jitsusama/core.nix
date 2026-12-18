/**
 * Publishing a branch through the work tool where a hook reads each
 * push against the remote's tips the tree holds, against a bare origin
 * whose trunk moved since the tree last fetched: the trunk is fetched
 * and the push goes at a second try, said in the answer, and a hook
 * that refuses with the trunk held is said as it refused.
 */

import { chmodSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { git } from "../../support/git-fixture.ts";
import { cut, scratchDir, work } from "./worked.ts";

/**
 * A hook as one machine runs before each push: it asks the remote for
 * its trunk's tip, and refuses where the tree lacks that commit, as
 * the trunk's merges would then read as the branch's own.
 */
const READS_HELD_TIPS = [
	"#!/bin/sh",
	'tip=$(git ls-remote "$1" refs/heads/main | cut -f1)',
	'git cat-file -e "$tip^{commit}" 2>/dev/null && exit 0',
	'echo "hook: refused for the trunk\'s own lines" >&2',
	"exit 1",
];

/** A hook that refuses every push. */
const REFUSES_ALL = ["#!/bin/sh", 'echo "hook: never" >&2', "exit 1"];

describe("push, where a hook reads it against the remote's tips the tree holds", () => {
	/**
	 * A tree with a commit of its own and the pre-push hook `hook`,
	 * whose bare origin holds a trunk the tree was cut from. Where
	 * `moved`, the trunk has taken a commit since, which the tree has
	 * not fetched. Answers the tree's path.
	 */
	async function hookedTree(
		hook: readonly string[],
		moved: boolean,
	): Promise<string> {
		const { path } = await cut();
		const origin = join(scratchDir(), "origin.git");
		await git(scratchDir(), "init", "-q", "--bare", "-b", "main", origin);
		await git(path, "remote", "add", "origin", origin);
		await git(path, "push", "-q", "origin", "HEAD:refs/heads/main");
		await git(path, "fetch", "-q", "origin");
		if (moved) {
			const other = join(scratchDir(), "other");
			await git(scratchDir(), "clone", "-q", origin, other);
			// A clone has no name of its own to commit by, as the tree has.
			await git(
				other,
				"-c",
				"user.name=Someone Else",
				"-c",
				"user.email=else@example.invalid",
				"commit",
				"-q",
				"--allow-empty",
				"-m",
				"trunk moves",
			);
			await git(other, "push", "-q", "origin", "HEAD:refs/heads/main");
		}
		await git(path, "commit", "-q", "--allow-empty", "-m", "work");
		const at = join(
			path,
			await git(path, "rev-parse", "--git-path", "hooks/pre-push"),
		);
		writeFileSync(at, [...hook, ""].join("\n"));
		chmodSync(at, 0o755);
		return path;
	}

	/** What the origin holds of `ref`, or nothing. */
	async function originHolds(path: string, ref: string): Promise<string> {
		const read = await git(path, "ls-remote", "origin", `refs/heads/${ref}`);
		return read.split("\t")[0] ?? "";
	}

	it("fetches the trunk the tree lacked, pushes at a second try and says so", async () => {
		const path = await hookedTree(READS_HELD_TIPS, true);

		const pushed = await work({ action: "push" });

		expect(pushed.text).toBe(
			`${GLYPH.tree} topic published to origin, tracking it from now on, at a second try: the first was stopped on this machine, so origin's main, whose tip this tree lacked, was fetched.`,
		);
		expect(pushed.details).toMatchObject({
			published: true,
			trunkBrought: "main",
		});
		expect(await originHolds(path, "topic")).toBe(
			await git(path, "rev-parse", "HEAD"),
		);
		expect(await git(path, "rev-parse", "refs/remotes/origin/main")).toBe(
			await originHolds(path, "main"),
		);
	});

	it("says a refusal as the hook gave it where the tree holds the trunk's tip", async () => {
		const path = await hookedTree(REFUSES_ALL, false);

		const pushed = await work({ action: "push" });

		expect(pushed.text).toContain("hook: never");
		expect(pushed.text).not.toContain("tried again");
		expect(pushed.details).toHaveProperty("error");
		expect(await originHolds(path, "topic")).toBe("");
	});

	it("says both tries where the hook refuses with the trunk brought in too", async () => {
		const path = await hookedTree(REFUSES_ALL, true);

		const pushed = await work({ action: "push" });

		expect(pushed.text).toContain(
			"topic was not pushed. A first push was stopped on this machine, so origin's main, whose tip this tree lacked, was fetched and the push tried again:",
		);
		expect(pushed.text).toContain("hook: never");
		expect(await originHolds(path, "topic")).toBe("");
	});
});
