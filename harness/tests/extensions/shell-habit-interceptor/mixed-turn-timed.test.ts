/**
 * The mixed-turn guard as the interceptor applies it to a timed
 * project's run: what the run times is no VM work to split from the
 * build beside it, and the interceptor knows the run by the words this
 * machine's config tells, which it reads for the call (council 000029,
 * F1).
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import shellHabitInterceptor from "../../../extensions/shell-habit-interceptor/index.ts";
import { forgetRedirects } from "../../../lib/guardian/apply.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";

const TIMED =
	"node /src/tideline/tools/timed.mjs boot -- nix build .#checks.x86_64-linux.vm-a";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mixed-turn-timed-"));
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	restoreSessionModes({});
	forgetRedirects();
	setSessionMode("mixed-turn", "block");
});

afterEach(() => {
	vi.unstubAllEnvs();
	restoreSessionModes({});
	rmSync(root, { recursive: true, force: true });
});

/** Whether the interceptor refuses the call on a machine told `words`. */
async function refusedWhenTold(
	words: readonly string[],
	command = `${TIMED} && cargo build`,
): Promise<boolean> {
	const config = join(root, "config", "pi", "agentic-harness.pi");
	mkdirSync(config, { recursive: true });
	writeFileSync(
		join(config, "config.json"),
		JSON.stringify({
			version: 1,
			sections: { workplace: { timedProjects: words } },
		}),
	);
	let heard: ((event: unknown, ctx: unknown) => Promise<unknown>) | undefined;
	shellHabitInterceptor({
		on: (name: string, handler: typeof heard) => {
			if (name === "tool_call") heard = handler;
		},
		events: { emit: () => {} },
	} as unknown as ExtensionAPI);
	const verdict = await heard?.(
		{
			type: "tool_call",
			toolName: "bash",
			toolCallId: `told-${words.join("-")}`,
			input: { command },
		},
		{ cwd: "/", mode: "interactive" },
	);
	return (verdict as { block?: boolean } | undefined)?.block === true;
}

it("leaves a timed run beside a build alone, by the words the config tells", async () => {
	expect({
		toldAnother: await refusedWhenTold(["shoal"]),
		told: await refusedWhenTold(["tideline"]),
	}).toEqual({ toldAnother: true, told: false });
});

// The whole command reads as a build, so only a look that reads on
// into the shell's body finds the words to read (council 000032, F36).
it("leaves one in a shell's body beside a build alone too", async () => {
	const command = `bash -c '${TIMED}' && cargo build`;

	expect({
		toldAnother: await refusedWhenTold(["shoal"], command),
		told: await refusedWhenTold(["tideline"], command),
	}).toEqual({ toldAnother: true, told: false });
});
