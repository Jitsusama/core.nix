/**
 * The heads of a repository's open changes, asked of its host: what is
 * asked, and what of the answer is taken as another cell's branch.
 */

import { describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import {
	MOST_PROPOSED,
	proposedFrom,
	proposedHeads,
	proposedQuery,
} from "../../../lib/mesh/heads-proposed.ts";

/** A host's answer naming these open changes, as its query language says them. */
const answer = (...nodes: object[]) =>
	JSON.stringify({ data: { repository: { pullRequests: { nodes } } } });

/** One open change proposed from a branch of the repository itself. */
const pull = (number: number, headRefName: string, over: object = {}) => ({
	number,
	headRefName,
	isCrossRepository: false,
	...over,
});

describe("what a host is asked for a repository's open changes", () => {
	it("names the repository and asks for the changes moved last, to a bound", () => {
		const query = proposedQuery("github:kestrel/skiff");

		expect(query).toContain('repository(owner: "kestrel", name: "skiff")');
		expect(query).toContain(`first: ${MOST_PROPOSED}`);
		expect(query).toContain("UPDATED_AT");
	});

	it("is nothing for a repository on no host it reads, or a name that is no repository's", () => {
		expect([
			proposedQuery("forge:kestrel/skiff"),
			proposedQuery('github:kestrel/skiff") { id } }'),
			proposedQuery("github:kestrel"),
		]).toEqual([undefined, undefined, undefined]);
	});
});

describe("the branches a host's answer names", () => {
	it("are each open change's, by its number, with no cell said", () => {
		const heads = proposedFrom(
			answer(pull(7, "same-line"), pull(9, "tern/far")),
			new Set(),
		);

		expect(heads).toEqual([
			{ branch: "same-line", cells: [], change: 7 },
			{ branch: "tern/far", cells: [], change: 9 },
		]);
	});

	it("leave out the session's own, a fork's, and a name git can't be handed", () => {
		const heads = proposedFrom(
			answer(
				pull(1, "mine"),
				pull(2, "forked", { isCrossRepository: true }),
				pull(3, "--upload-pack=x"),
				pull(4, "a b"),
				{ number: "5", headRefName: "odd-number", isCrossRepository: false },
				pull(6, "kept"),
			),
			new Set(["mine"]),
		);

		expect(heads.map((one) => one.branch)).toEqual(["kept"]);
	});

	it("are none where the answer is no such answer", () => {
		expect([
			proposedFrom("not json", new Set()),
			proposedFrom(JSON.stringify({ data: null }), new Set()),
			proposedFrom(JSON.stringify({ errors: [{}] }), new Set()),
		]).toEqual([[], [], []]);
	});
});

describe("asking a host for a repository's open changes", () => {
	it("asks once, by its own query, and reads what it answered", async () => {
		const asked: string[][] = [];
		const exec: Exec = async (command, args) => {
			asked.push([command, ...args]);
			return { code: 0, stdout: answer(pull(7, "same-line")), stderr: "" };
		};

		const heads = await proposedHeads(exec, "github:kestrel/skiff", new Set());

		expect(heads).toEqual([{ branch: "same-line", cells: [], change: 7 }]);
		expect(asked).toEqual([
			[
				"gh",
				"api",
				"graphql",
				"-f",
				`query=${proposedQuery("github:kestrel/skiff")}`,
			],
		]);
	});

	it("asks nothing of a repository on no host it reads, and takes a host that fails as naming none", async () => {
		let asked = 0;
		const failing: Exec = async () => {
			asked += 1;
			return { code: 1, stdout: "", stderr: "HTTP 502" };
		};

		expect(
			await proposedHeads(failing, "forge:kestrel/skiff", new Set()),
		).toEqual([]);
		expect(asked).toBe(0);
		expect(
			await proposedHeads(failing, "github:kestrel/skiff", new Set()),
		).toEqual([]);
		expect(asked).toBe(1);
	});
});
