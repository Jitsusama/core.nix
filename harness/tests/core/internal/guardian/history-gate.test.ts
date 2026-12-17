import { describe, expect, it } from "vitest";
import {
	detectDestructiveCommand,
	detectStoreUpkeep,
} from "../../../../lib/core/internal/guardian/history-gate.ts";

describe("detectDestructiveCommand", () => {
	it("detects each irrecoverable form", () => {
		for (const cmd of [
			"git push --force",
			"git reset --hard",
			"git clean -fd",
			"git branch -D feature",
			"git checkout -- .",
		]) {
			expect(detectDestructiveCommand(cmd)?.severity).toBe("irrecoverable");
		}
	});

	it("ignores a non-destructive command", () => {
		expect(detectDestructiveCommand("git status")).toBeNull();
		expect(detectDestructiveCommand("git commit -m x")).toBeNull();
	});

	it("grades --force-with-lease as risky and --force as irrecoverable", () => {
		// Ordering is load-bearing: the lease pattern must win over the
		// bare --force pattern, or a safer command is graded as the
		// harsher severity.
		expect(
			detectDestructiveCommand("git push --force-with-lease")?.severity,
		).toBe("risky");
		expect(detectDestructiveCommand("git push --force")?.severity).toBe(
			"irrecoverable",
		);
	});

	it("grades rebase as risky and reset --hard as irrecoverable", () => {
		expect(detectDestructiveCommand("git rebase -i HEAD~2")?.severity).toBe(
			"risky",
		);
		expect(detectDestructiveCommand("git reset --hard")?.severity).toBe(
			"irrecoverable",
		);
	});

	it("returns null for an undetected command", () => {
		expect(detectDestructiveCommand("git status")).toBeNull();
	});

	it("carries the description of the matched pattern", () => {
		expect(detectDestructiveCommand("git reset --hard")?.description).toBe(
			"Permanently discards all uncommitted changes.",
		);
	});

	it("carries the command back on the match", () => {
		expect(detectDestructiveCommand("git reset --hard")?.command).toBe(
			"git reset --hard",
		);
	});
});

describe("git upkeep that drops objects from a store", () => {
	it("finds each upkeep word, by the words git knows it by", () => {
		for (const [command, words] of [
			["git gc", "git gc"],
			["git gc --auto", "git gc"],
			["git prune", "git prune"],
			["git prune-packed", "git prune-packed"],
			["git repack -a -d", "git repack"],
			["git maintenance run", "git maintenance run"],
			["git maintenance start", "git maintenance start"],
			["git maintenance register", "git maintenance register"],
			["git reflog expire --expire=now --all", "git reflog expire"],
			["git multi-pack-index expire", "git multi-pack-index expire"],
			["git multi-pack-index repack", "git multi-pack-index repack"],
			[
				"git multi-pack-index --object-dir=objects repack",
				"git multi-pack-index repack",
			],
		] as const) {
			expect(detectStoreUpkeep(command), command).toBe(words);
		}
	});

	it("finds one behind options of git's own", () => {
		for (const command of [
			"git -C ../store gc",
			"git -c gc.auto=0 gc --auto",
			"git -C a -c x=y --no-pager gc",
			// A quoted folder, as a line's skeleton holds it.
			'git -C "" gc',
			"git --git-dir=/srv/store.git gc",
			"git --git-dir /srv/store.git gc",
			"/usr/bin/git gc",
		]) {
			expect(detectStoreUpkeep(command), command).toBe("git gc");
		}
	});

	it("leaves every other word of git's alone", () => {
		for (const command of [
			"git worktree list",
			"git worktree prune",
			"git fetch",
			"git fetch --prune",
			"git pack-refs --all",
			"git remote prune origin",
			"git maintenance stop",
			"git maintenance unregister",
			"git reflog show",
			"git multi-pack-index write",
			"git log --grep gc",
			"git -c gc.auto=0 fetch",
			"git commit -m gc",
			"git checkout gc",
			"git status",
		]) {
			expect(detectStoreUpkeep(command), command).toBeNull();
		}
	});

	it("is none of the commands that throw work away", () => {
		// Whether one is refused turns on the repository it runs in, which
		// the patterns can't know, so it is no match of theirs.
		expect(detectDestructiveCommand("git gc --prune=now")).toBeNull();
	});
});

describe("the safer form of an irrecoverable command", () => {
	it("names a remedy for every irrecoverable form", () => {
		for (const cmd of [
			"git push --force",
			"git reset --hard",
			"git clean -fd",
			"git branch -D feature",
			"git checkout -- .",
		]) {
			expect(detectDestructiveCommand(cmd)?.remedy, cmd).toMatch(/\S/);
		}
	});

	it("leaves a risky command without a remedy", () => {
		expect(detectDestructiveCommand("git rebase main")?.remedy).toBeUndefined();
	});

	it("rewrites a bare force push to a lease, keeping everything else", () => {
		expect(
			detectDestructiveCommand("git push --force origin feature")?.rewrite,
		).toBe("git push --force-with-lease origin feature");
		expect(
			detectDestructiveCommand("cd repo && git push -f origin feature")
				?.rewrite,
		).toBe("cd repo && git push --force-with-lease origin feature");
	});

	it("offers no rewrite where the safe form needs a judgement", () => {
		// Stashing first, or deleting a branch only when merged, changes what
		// the command means, so the agent has to choose it.
		for (const cmd of [
			"git reset --hard",
			"git clean -fd",
			"git branch -D feature",
			"git checkout -- .",
		]) {
			expect(detectDestructiveCommand(cmd)?.rewrite, cmd).toBeUndefined();
		}
	});

	it("does not mistake a commit message for a force push", () => {
		// Only the push's own flag is rewritten; the same text elsewhere in
		// the line is somebody's words.
		expect(detectDestructiveCommand("git push -f origin x-f")?.rewrite).toBe(
			"git push --force-with-lease origin x-f",
		);
	});
});
