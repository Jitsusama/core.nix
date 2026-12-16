/**
 * What the host's journal says of the folders a conversation closed
 * for good kept for its tools: which went, which stand and why, and
 * nothing where it kept none.
 */
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { closedLeftovers } from "../../../host/service/closed-leftovers.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";

const ID = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d01";
const NAMED = `8B7C6D01 (${ID})`;

describe("closedLeftovers", () => {
	let top: string;
	let results: string;
	let bundles: string;

	beforeEach(() => {
		top = fs.mkdtempSync(path.join(os.tmpdir(), "closed-leftovers-"));
		results = path.join(top, "tool-results");
		bundles = path.join(top, "web-bundles");
		fs.mkdirSync(results);
		fs.mkdirSync(bundles);
	});

	afterEach(() => {
		removeTree(top);
	});

	it("removes both folders and names them, a line for the conversation", async () => {
		const stored = path.join(results, ID);
		const read = path.join(bundles, ID);
		fs.mkdirSync(path.join(read, "r-aaaaaa"), { recursive: true });
		fs.mkdirSync(stored);
		fs.writeFileSync(path.join(stored, "result-00000000000000aa.json"), "{}");

		const line = await closedLeftovers(ID, [results, bundles]);

		expect(line).toBe(
			`${NAMED}: what its tools kept went with its close (${stored}, ${read})`,
		);
		expect(fs.existsSync(stored), `${stored} is gone`).toBe(false);
		expect(fs.existsSync(read), `${read} is gone`).toBe(false);
	});

	it("says nothing of a conversation whose tools kept nothing", async () => {
		expect(await closedLeftovers(ID, [results, bundles])).toBeUndefined();
	});

	it("says what stands and why, beside what went", async () => {
		const stored = path.join(results, ID);
		fs.mkdirSync(stored);
		const laid = path.join(bundles, ID);
		fs.symlinkSync(top, laid);

		const line = await closedLeftovers(ID, [results, bundles]);

		expect(line).toBe(
			`${NAMED}: what its tools kept went with its close (${stored}); ${laid} stands, since it is no folder of its own`,
		);
		expect(fs.existsSync(results), "what the link leads to stands").toBe(true);
	});

	it("answers a line, never a rejection, for an id that names no folder", async () => {
		expect(await closedLeftovers("..", [results])).toContain(
			"what its tools kept wasn't taken with its close",
		);
		expect(fs.existsSync(results), "the root stands").toBe(true);
	});
});
