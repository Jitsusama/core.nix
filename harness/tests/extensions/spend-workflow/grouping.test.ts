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
import spendWorkflow from "../../../extensions/spend-workflow/index.ts";
import { cleanupSessionResults } from "../../../lib/core/result/location.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { resultSession } from "../../support/result-session.ts";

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
	const ctx = resultSession();
	const saved = {
		agent: process.env.PI_CODING_AGENT_DIR,
		state: process.env.XDG_STATE_HOME,
	};
	let dir: string;
	let pi: FakePi;

	function restore(
		name: "PI_CODING_AGENT_DIR" | "XDG_STATE_HOME",
		value?: string,
	) {
		if (value === undefined) delete process.env[name];
		else process.env[name] = value;
	}

	/** The spend tool as this load registered it. */
	function spend() {
		const tool = pi.recorded.tools.find((one) => one.name === "spend");
		if (!tool) throw new Error("the spend tool was not registered");
		return tool;
	}

	/** What the tool answers a call, its arguments prepared as pi does. */
	async function answer(call: Record<string, unknown>): Promise<string> {
		const tool = spend();
		const prepared = tool.prepareArguments?.(call) ?? call;
		const answered = await tool.execute(
			"a",
			prepared as never,
			undefined,
			undefined,
			ctx as never,
		);
		const said = answered.content[0];
		return said?.type === "text" ? said.text : "";
	}

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "spend-grouping-"));
		process.env.PI_CODING_AGENT_DIR = join(dir, "agent");
		process.env.XDG_STATE_HOME = join(dir, "state");
		mkdirSync(join(dir, "agent", "sessions"), { recursive: true });
		pi = fakePi();
		spendWorkflow(pi);
	});

	afterEach(async () => {
		const ending = pi.recorded.handlers.get("session_shutdown") ?? [];
		for (const handler of ending) await handler({}, {});
		cleanupSessionResults(ctx);
		restore("PI_CODING_AGENT_DIR", saved.agent);
		restore("XDG_STATE_HOME", saved.state);
		rmSync(dir, { recursive: true, force: true });
	});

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
