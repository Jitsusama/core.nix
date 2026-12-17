/**
 * The words the spend tool's groupings are said by, and the tool
 * taking each. The ledger keeps a hypha under `quest`; the tool's
 * `by` says hypha, and an older call's word still groups the same.
 */

import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	groupingOf,
	SAID_GROUPINGS,
	saidGrouping,
	withGroupingSaid,
} from "../../../extensions/spend-workflow/grouping.ts";
import { loadedSpendTool } from "./loaded-tool.ts";

describe("a grouping as the tool says it", () => {
	it("says hypha where the ledger keeps quest, and every other as kept", () => {
		expect(saidGrouping("quest")).toBe("hypha");
		expect(saidGrouping("repo")).toBe("repo");
		expect(saidGrouping("budget")).toBe("budget");
	});

	it("offers hypha and never the older word", () => {
		expect(SAID_GROUPINGS).toEqual([
			"repo",
			"hypha",
			"document",
			"model",
			"day",
			"session",
			"kind",
			"thinking",
			"role",
			"budget",
		]);
	});

	it("is the ledger's own grouping, said the new way or the old", () => {
		expect(groupingOf("hypha")).toBe("quest");
		expect(groupingOf("quest")).toBe("quest");
		expect(groupingOf("model")).toBe("model");
		expect(groupingOf("budget")).toBe("budget");
	});

	it("is none where the call names none, or names what the tool lacks", () => {
		expect(groupingOf(undefined)).toBeUndefined();
		expect(groupingOf("hyphae")).toBeUndefined();
	});
});

describe("a call that groups by the older word", () => {
	it("is taken as saying hypha, so the schema that shows only that takes it", () => {
		expect(withGroupingSaid({ by: "quest", limit: 3 })).toEqual({
			by: "hypha",
			limit: 3,
		});
	});

	it("comes back as it was where it says no older word", () => {
		const call = { by: "model" };
		expect(withGroupingSaid(call)).toEqual(call);
		expect(withGroupingSaid({ limit: 3 })).toEqual({ limit: 3 });
		expect(withGroupingSaid("by")).toBe("by");
	});
});

describe("the spend tool", () => {
	let dir: string;

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "spend-grouping-"));
		mkdirSync(join(dir, "agent", "sessions"), { recursive: true });
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	const { tool: spend, answer } = loadedSpendTool(() => dir);

	it("declares hypha among what it groups by, and quest nowhere in its words", () => {
		const tool = spend();
		const declared = JSON.stringify(tool.parameters);
		expect(declared).toContain('"hypha"');
		expect(declared).not.toContain('"quest"');
		expect(tool.description).toContain("Group by repo, hypha, document");
	});

	it("groups by hypha when asked by hypha", async () => {
		expect(await answer({ by: "hypha" })).toContain("Cost by hypha");
	});

	it("groups the same when asked by the older word", async () => {
		expect(await answer({ by: "quest" })).toContain("Cost by hypha");
	});
});
