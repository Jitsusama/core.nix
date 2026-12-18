/**
 * The spend tool as one load of its extension registers it, for a test
 * that asks it: loaded before each test over a folder the test made,
 * so no ledger or log of the machine's is read, and ended after it.
 */

import { join } from "node:path";
import { afterEach, beforeEach } from "vitest";
import spendWorkflow from "../../../extensions/spend-workflow/index.ts";
import { cleanupSessionResults } from "../../../lib/core/result/location.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { resultSession } from "../../support/result-session.ts";

/** Where pi keeps its logs, and where the tool keeps its ledger. */
const PLACES = ["PI_CODING_AGENT_DIR", "XDG_STATE_HOME"] as const;

/**
 * Load the spend tool before each test of the block this is called in,
 * its logs under `agent` and its ledger under `state` in the folder
 * `home` names by then, and end it after each. Call it after the hook
 * that makes that folder, so the folder is there first and goes last.
 */
export function loadedSpendTool(home: () => string) {
	const ctx = resultSession();
	const saved = PLACES.map((name) => process.env[name]);
	let pi: FakePi;

	beforeEach(() => {
		process.env.PI_CODING_AGENT_DIR = join(home(), "agent");
		process.env.XDG_STATE_HOME = join(home(), "state");
		pi = fakePi();
		spendWorkflow(pi);
	});

	afterEach(async () => {
		const ending = pi.recorded.handlers.get("session_shutdown") ?? [];
		for (const handler of ending) await handler({}, {});
		cleanupSessionResults(ctx);
		PLACES.forEach((name, at) => {
			const value = saved[at];
			if (value === undefined) delete process.env[name];
			else process.env[name] = value;
		});
	});

	/** The tool as this load registered it. */
	function tool() {
		const found = pi.recorded.tools.find((one) => one.name === "spend");
		if (!found) throw new Error("the spend tool was not registered");
		return found;
	}

	return {
		tool,
		/** What the tool answers a call, its arguments prepared as pi does. */
		async answer(call: Record<string, unknown>): Promise<string> {
			const prepared = tool().prepareArguments?.(call) ?? call;
			const answered = await tool().execute(
				"a",
				prepared as never,
				undefined,
				undefined,
				ctx as never,
			);
			const said = answered.content[0];
			return said?.type === "text" ? said.text : "";
		},
	};
}
