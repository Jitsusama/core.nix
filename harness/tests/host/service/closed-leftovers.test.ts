/**
 * What the host's journal says of the folders a conversation closed
 * for good kept for its tools: nothing as they are moved aside, what
 * went once they are removed, and what stands and why.
 */
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	closedLeftovers,
	takeLeftovers,
} from "../../../host/service/closed-leftovers.ts";
import { CLOSED } from "../../../lib/core/internal/artifacts/closed.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";
import { until } from "../../support/until.ts";

const ID = "0190a6f4-7b1c-7c3e-9d2a-5f1e8b7c6d01";
const NAMED = `8B7C6D01 (${ID})`;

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

/** The leftovers over this test's roots, the conversation read as `read`. */
function leftovers(read: "held" | "unheld" | "unknown" = "unheld") {
	return closedLeftovers({
		roots: [results, bundles],
		held: async () => read,
	});
}

describe("closedLeftovers", () => {
	it("moves both folders aside saying nothing, then says what went as it removes them", async () => {
		const stored = path.join(results, ID);
		const read = path.join(bundles, ID);
		fs.mkdirSync(path.join(read, "r-aaaaaa"), { recursive: true });
		fs.mkdirSync(stored);
		const by = leftovers();

		expect(await by.setAside(ID)).toBeUndefined();
		expect(fs.existsSync(stored), `${stored} is moved`).toBe(false);
		expect(fs.existsSync(read), `${read} is moved`).toBe(false);
		const [movedResults = ""] = fs.readdirSync(path.join(results, CLOSED));
		const [movedBundles = ""] = fs.readdirSync(path.join(bundles, CLOSED));

		expect(await by.take()).toBe(
			`what closed conversations' tools kept went (${path.join(results, CLOSED, movedResults)}, ${path.join(bundles, CLOSED, movedBundles)})`,
		);
		expect(fs.readdirSync(path.join(results, CLOSED))).toEqual([]);
	});

	it("says nothing of a conversation whose tools kept nothing", async () => {
		const by = leftovers();

		expect(await by.setAside(ID)).toBeUndefined();
		expect(await by.take()).toBeUndefined();
	});

	it("says what stands and why where another hold has the conversation", async () => {
		const stored = path.join(results, ID);
		fs.mkdirSync(stored);

		expect(await leftovers("held").setAside(ID)).toBe(
			`${NAMED}: what its tools kept wasn't all taken with its close: ${stored} stands, since a hold on this machine still has the conversation`,
		);
		expect(fs.existsSync(stored), `${stored} stands`).toBe(true);
	});

	it("answers a line, never a rejection, for an id that names no folder", async () => {
		expect(await leftovers().setAside("..")).toContain(
			"what its tools kept wasn't taken with its close",
		);
		expect(fs.readdirSync(results), "the root is as it was").toEqual([]);
	});

	it("reads every roster on the machine unless told how, and leaves what none vouches for", async () => {
		// The sandboxed state folder holds no roster, which proves no close.
		const stored = path.join(results, ID);
		fs.mkdirSync(stored);

		const line = await closedLeftovers({ roots: [results] }).setAside(ID);

		expect(line).toContain(
			"which holds have the conversation couldn't be read whole",
		);
		expect(fs.existsSync(stored), `${stored} stands`).toBe(true);
	});
});

describe("takeLeftovers", () => {
	it("settles once the folder is moved aside, and says what went when it has gone", async () => {
		const stored = path.join(results, ID);
		fs.mkdirSync(stored);
		const said: string[] = [];

		await takeLeftovers(ID, (line) => said.push(line), leftovers());

		expect(fs.existsSync(stored), "moved by the time it settles").toBe(false);
		await until("the journal's line of what went", () => said.length === 1);
		expect(said[0]).toContain("what closed conversations' tools kept went (");
		expect(fs.readdirSync(path.join(results, CLOSED))).toEqual([]);
	});

	it("settles though the removal never ends, and though the journal throws", async () => {
		const never = new Promise<string | undefined>(() => undefined);

		await takeLeftovers(
			ID,
			() => {
				throw new Error("the journal is closed");
			},
			{ setAside: async () => "a line", take: () => never },
		);
	});
});
