/**
 * What a halt says is still ahead of it, in the work tool's answer.
 *
 * A halt that names only the commit it stopped on reads as the last one,
 * and a branch whose later commits change the same file halts again at
 * each. So the answer counts the commits still to replay that change a
 * path in conflict and names them, under the paths, at the first halt, a
 * resumed one and a restack's alike.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { aheadLines } from "../../../extensions/work-integration/tools/ahead.ts";
import { git } from "../../support/git-fixture.ts";
import { cut, work } from "./worked.ts";

/** Write a file and commit it, on whatever branch the tree is on. */
async function commit(
	tree: string,
	path: string,
	text: string,
	subject: string,
) {
	writeFileSync(join(tree, path), text);
	await git(tree, "add", path);
	await git(tree, "commit", "-q", "-m", subject);
}

/** The short name git gives the commit on topic whose subject is `subject`. */
async function short(tree: string, subject: string): Promise<string> {
	return (
		await git(tree, "log", "--format=%h", `--grep=^${subject}$`, "-1", "topic")
	).trim();
}

/**
 * A tree on topic, whose first, third and fourth commits each add to a
 * list main has added to at the same place since.
 */
async function topicAddingThrice(): Promise<string> {
	const { path } = await cut();
	await git(path, "checkout", "-q", "main");
	await commit(path, "list.txt", "a\nz\n", "list");
	await git(path, "checkout", "-q", "topic");
	await git(path, "reset", "-q", "--hard", "main");
	await commit(path, "list.txt", "a\nb\nz\n", "add b");
	await commit(path, "other.txt", "other\n", "elsewhere");
	await commit(path, "list.txt", "a\nb\nc\nz\n", "add c");
	await commit(path, "list.txt", "a\nb\nc\nd\nz\n", "add d");
	await git(path, "checkout", "-q", "main");
	await commit(path, "list.txt", "a\nm\nz\n", "add m");
	await git(path, "checkout", "-q", "topic");
	return path;
}

describe("the lines a halt says what is ahead in", () => {
	const commits = (n: number) =>
		Array.from({ length: n }, (_, at) => ({
			commit: `abc000${at}`,
			subject: `change ${at}`,
		}));

	it("says nothing when no commit ahead changes a conflicted path", () => {
		expect(aheadLines(undefined, ["list.txt"])).toEqual([]);
	});

	it("counts those that do among all still to replay, and names each", () => {
		expect(aheadLines({ left: 3, again: commits(2) }, ["list.txt"])).toEqual([
			"   2 of the 3 commits still to replay change list.txt too, so each may halt here again:",
			"     abc0000 change 0",
			"     abc0001 change 1",
		]);
	});

	it("speaks of one commit as one", () => {
		expect(aheadLines({ left: 3, again: commits(1) }, ["list.txt"])[0]).toBe(
			"   1 of the 3 commits still to replay changes list.txt too, so it may halt here again:",
		);
		expect(aheadLines({ left: 1, again: commits(1) }, ["list.txt"])[0]).toBe(
			"   The one commit still to replay changes list.txt too, so it may halt here again:",
		);
	});

	it("says so when every commit still to replay does", () => {
		expect(aheadLines({ left: 2, again: commits(2) }, ["list.txt"])[0]).toBe(
			"   All 2 commits still to replay change list.txt too, so each may halt here again:",
		);
	});

	it("names no one file when several are in conflict", () => {
		expect(
			aheadLines({ left: 2, again: commits(2) }, ["list.txt", "rows.txt"])[0],
		).toBe(
			"   All 2 commits still to replay change a file in conflict here too, so each may halt here again:",
		);
	});

	it("names the first five and counts the rest", () => {
		const lines = aheadLines({ left: 9, again: commits(7) }, ["list.txt"]);

		expect(lines).toHaveLength(7);
		expect(lines.at(-2)).toBe("     abc0004 change 4");
		expect(lines.at(-1)).toBe("     and 2 others");
	});
});

describe("a rebase that halts with more of the same ahead", () => {
	it("names the commits ahead under the conflicted path", async () => {
		const tree = await topicAddingThrice();

		const answer = await work({ action: "rebase", onto: "main" });

		expect(answer.text).toContain(
			[
				`   ${GLYPH.dirty} list.txt`,
				"   2 of the 3 commits still to replay change list.txt too, so each may halt here again:",
				`     ${await short(tree, "add c")} add c`,
				`     ${await short(tree, "add d")} add d`,
			].join("\n"),
		);
	});

	it("names those left when a resume halts again", async () => {
		const tree = await topicAddingThrice();
		await work({ action: "rebase", onto: "main" });
		writeFileSync(join(tree, "list.txt"), "a\nb\nm\nz\n");

		const answer = await work({ action: "resume" });

		expect(answer.text).toContain(
			[
				`   ${GLYPH.dirty} list.txt`,
				"   The one commit still to replay changes list.txt too, so it may halt here again:",
				`     ${await short(tree, "add d")} add d`,
			].join("\n"),
		);
	});

	it("names them when a restack halts", async () => {
		const tree = await topicAddingThrice();
		await work({ action: "track", name: "topic" });

		const answer = await work({ action: "restack", trunk: "main" });

		expect(answer.text).toContain(
			[
				`   ${GLYPH.dirty} list.txt`,
				"   2 of the 3 commits still to replay change list.txt too, so each may halt here again:",
				`     ${await short(tree, "add c")} add c`,
				`     ${await short(tree, "add d")} add d`,
			].join("\n"),
		);
	});
});
