/**
 * A conversation closed for good takes its folder out of each root it
 * kept one in, and nothing else out of any.
 */

import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { takeArtifactsOf } from "../../../lib/core/internal/artifacts/closed.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";

const CLOSED = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d01";
const OTHER = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d02";

describe("takeArtifactsOf", () => {
	let top: string;
	let results: string;
	let bundles: string;

	beforeEach(() => {
		top = fs.mkdtempSync(path.join(os.tmpdir(), "closed-"));
		results = path.join(top, "tool-results");
		bundles = path.join(top, "web-bundles");
	});

	afterEach(() => {
		removeTree(top);
	});

	/** A session's folder in `root`, holding an owner record and one file. */
	function kept(root: string, session: string): string {
		const dir = path.join(root, session);
		fs.mkdirSync(path.join(dir, "r-aaaaaa"), { recursive: true });
		fs.writeFileSync(path.join(dir, "owner.json"), "{}");
		fs.writeFileSync(path.join(dir, "r-aaaaaa", "dom.html"), "<p/>");
		return dir;
	}

	it("removes the closed conversation's folder from every root, and no other's", async () => {
		const mine = [kept(results, CLOSED), kept(bundles, CLOSED)];
		const theirs = [kept(results, OTHER), kept(bundles, OTHER)];

		const taken = await takeArtifactsOf(CLOSED, [results, bundles]);

		expect(taken, "what it took, by folder").toEqual({ took: mine, left: [] });
		for (const dir of mine)
			expect(fs.existsSync(dir), `${dir} is gone`).toBe(false);
		for (const dir of theirs)
			expect(fs.existsSync(dir), `${dir} is kept`).toBe(true);
	});

	it("takes nothing, and says nothing, where the conversation kept none", async () => {
		kept(results, OTHER);

		expect(await takeArtifactsOf(CLOSED, [results, bundles])).toEqual({
			took: [],
			left: [],
		});
		expect(fs.existsSync(bundles), "it made no root").toBe(false);
	});

	it("leaves a link laid at the folder's name, and what it leads to, saying why", async () => {
		const elsewhere = kept(top, "someone-elses");
		fs.mkdirSync(results);
		const laid = path.join(results, CLOSED);
		fs.symlinkSync(elsewhere, laid);

		const taken = await takeArtifactsOf(CLOSED, [results]);

		expect(taken.took, "a link is no folder of the conversation's").toEqual([]);
		expect(taken.left).toEqual([
			{ dir: laid, why: "it is no folder of its own" },
		]);
		expect(
			fs.existsSync(path.join(elsewhere, "owner.json")),
			"what the link leads to is untouched",
		).toBe(true);
	});

	it.each(["", ".", ".."])(
		"refuses %j as no conversation's id, removing nothing",
		async (id) => {
			const stays = kept(results, OTHER);

			await expect(takeArtifactsOf(id, [results])).rejects.toThrow(
				"no conversation's id",
			);
			expect(fs.existsSync(stays), `${stays} is kept`).toBe(true);
			expect(fs.existsSync(results), "the root stands").toBe(true);
		},
	);

	it("reads an id that holds a way out of the root as one folder's name", async () => {
		const stays = kept(results, OTHER);
		const beside = kept(top, "beside");

		const taken = await takeArtifactsOf("../beside", [results]);

		expect(taken, "no folder is named so in the root").toEqual({
			took: [],
			left: [],
		});
		expect(fs.existsSync(beside), `${beside} is kept`).toBe(true);
		expect(fs.existsSync(stays), `${stays} is kept`).toBe(true);
	});
});
