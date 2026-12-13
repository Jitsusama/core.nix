/**
 * A peer's own timed run is leased as heavy work: the peer keeps no
 * list of the projects whose runs are timed, so its own shell call
 * reads the words from the machine's config, for a command that may be
 * one, and hands them to its lease. Dropped there, a stamp would be
 * leased as nothing with every test of the lease itself still green
 * (council 000029, F3).
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { fixture, ownBoard, startSession } from "../support/mesh.ts";

afterEach(() => vi.unstubAllEnvs());

/** Lays this machine's config, telling `workplace`. */
function tells(workplace: object): void {
	const config = join(fixture.root, "config", "pi", "agentic-harness.pi");
	mkdirSync(config, { recursive: true });
	writeFileSync(
		join(config, "config.json"),
		JSON.stringify({ version: 1, sections: { workplace } }),
	);
	vi.stubEnv("XDG_CONFIG_HOME", join(fixture.root, "config"));
}

it("claims a peer's own timed run by the words this machine's config tells, and none told none", async () => {
	const { fire } = await startSession();
	const runs = (toolCallId: string) =>
		fire("tool_call", {
			type: "tool_call",
			toolName: "bash",
			toolCallId,
			input: { command: "cd /src/tideline && npm test" },
		});

	tells({ ownMachine: "tern" });
	await runs("t1");
	const toldNone = ownBoard();

	tells({ ownMachine: "tern", timedProjects: ["tideline"] });
	await runs("t2");

	expect({ toldNone, told: ownBoard() }).toMatchObject({
		toldNone: [],
		told: [{ kind: "heavy", subject: "stamp" }],
	});
});

// The lease says why by the step that is the work, which only the
// words tell from the `cd` before it (council 000032, F39).
it("names the lease by the timed run's own step, by the same words", async () => {
	const { fire } = await startSession();
	const wrapper = "node /src/tideline/tools/timed.mjs cold -- true";
	tells({ timedProjects: ["tideline"] });

	await fire("tool_call", {
		type: "tool_call",
		toolName: "bash",
		toolCallId: "t1",
		input: { command: `cd /srv && ${wrapper}` },
	});

	expect(ownBoard()).toMatchObject([
		{ kind: "heavy", subject: "timed-run", why: wrapper },
	]);
});
