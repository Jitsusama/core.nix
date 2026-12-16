/**
 * The queue and the guards that refuse work on the person's own
 * machine each ask where the machine works, and the extension hands
 * them one reader: a config that can't be read is then said once
 * between them, not once by the queue as the session starts and again
 * by a guard at its first World build (council 000029, F13).
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import priorityWorkflow from "../../../extensions/priority-workflow/index.ts";

type Handler = (event: unknown, ctx: unknown) => Promise<unknown>;

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "one-reader-"));
	vi.stubEnv("XDG_RUNTIME_DIR", join(root, "runtime"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	vi.stubEnv("SUBAGENT_RUN_ID", "");
	const config = join(root, "config", "pi", "agentic-harness.pi");
	mkdirSync(config, { recursive: true });
	// Each key out of shape, so the queue's asking and a guard's both
	// meet a fault of their own.
	writeFileSync(
		join(config, "config.json"),
		JSON.stringify({
			version: 1,
			sections: { workplace: { ownMachine: "tern.example", timedProjects: 7 } },
		}),
	);
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

it("says a config that can't be read once between the queue and the guards", async () => {
	const handlers = new Map<string, Handler[]>();
	const pi = {
		on: (name: string, handler: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), handler]),
		events: { on: () => () => {}, emit: () => {} },
	} as unknown as ExtensionAPI;
	const warned: string[] = [];
	const ctx = {
		cwd: root,
		hasUI: true,
		ui: { notify: (said: string) => warned.push(said) },
		sessionManager: { getSessionId: () => "session-a" },
	};
	const fire = async (name: string, event: object) => {
		for (const handler of handlers.get(name) ?? [])
			await handler({ type: name, ...event }, ctx);
	};
	const ran = process.platform;
	// A Mac keeps the queue with no cgroup to place work in.
	Object.defineProperty(process, "platform", { value: "darwin" });
	try {
		priorityWorkflow(pi);
	} finally {
		Object.defineProperty(process, "platform", { value: ran });
	}

	await fire("session_start", { reason: "startup" });
	const atStart = warned.length;
	await fire("tool_call", {
		toolName: "bash",
		toolCallId: "call-1",
		input: { command: "tec build //a:b" },
	});
	await fire("session_shutdown", {});

	expect({ atStart, afterAWorldBuild: warned.length }).toEqual({
		atStart: 1,
		afterAWorldBuild: 1,
	});
	expect(warned[0]).toMatch(
		/^No heavy build and no elsewhere run is refused on this machine, and none of its runs is timed: /u,
	);
});
