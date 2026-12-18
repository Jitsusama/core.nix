import { homedir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { commitDirectory } from "../../../extensions/commit-guardian/parse.ts";

describe("where a commit lands", () => {
	it("is the session's directory for a bare commit", () => {
		expect(commitDirectory("git commit -m 'fix: x'", "/session")).toBe(
			"/session",
		);
	});

	it("follows the cd segments before it", () => {
		expect(
			commitDirectory(
				"cd /work && cd tree && git add -A && git commit -m 'fix: x'",
				"/session",
			),
		).toBe("/work/tree");
	});

	it("follows git -C, applied in order, past other global options", () => {
		expect(
			commitDirectory(
				"git -C /work -c user.name=x -C tree commit -m 'fix: x'",
				"/session",
			),
		).toBe("/work/tree");
		expect(commitDirectory("git -C'/work/my tree' commit -m x", "/s")).toBe(
			"/work/my tree",
		);
	});

	it("is not a guess when a cd cannot be resolved", () => {
		expect(
			commitDirectory('cd "$TREE" && git commit -m x', "/session"),
		).toBeUndefined();
	});

	it("follows a cd to a variable the call set before it", () => {
		expect(
			commitDirectory(
				"T1=/work/tree; cd $T1 && git add -A && git commit --amend --no-edit",
				"/session",
			),
		).toBe("/work/tree");
	});

	it("follows git -C to a variable the call set before it, and to a tilde", () => {
		for (const command of [
			"T1=/work/tree; git -C $T1 commit --amend --no-edit",
			'T1=/work/tree && git -C "$T1" add -A && git -C "$T1" commit -m x',
			'T1=/work; git -C"$T1/tree" commit -m x',
			"W=/work; cd $W && T1=tree && git -C $T1 commit -m x",
		]) {
			expect(commitDirectory(command, "/session"), command).toBe("/work/tree");
		}
		expect(commitDirectory("git -C ~/tree commit -m x", "/session")).toBe(
			join(homedir(), "tree"),
		);
	});

	it("keeps a git -C it can't follow as it is written, which names no folder", () => {
		for (const [command, written] of [
			["git -C $T1 commit -m x", "$T1"],
			["T1=/work/tree git -C $T1 commit -m x", "$T1"],
			["false || T1=/work/tree; git -C $T1 commit -m x", "$T1"],
			['git -C "$(pwd)/tree" commit -m x', "$(pwd)/tree"],
		] as const) {
			expect(commitDirectory(command, "/session"), command).toBe(
				join("/session", written),
			);
		}
	});
});
