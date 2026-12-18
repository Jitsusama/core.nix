/**
 * A fact retained where the agent fence keeps the memory store
 * read-only. The fence refuses a fenced session's commands and its own
 * file tools the store's folder (lib/internal/fence/fence-read-only.ts)
 * and makes that folder before any session has; the memory tools write
 * from pi's own process, which is in no fence, so they retain, recall
 * and forget there all the same.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	realpathSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import memoryIntegration from "../../../extensions/memory-integration/index.ts";
import { fenceRefusesWrite } from "../../../lib/internal/fence/fence.ts";
import { makeFoldersFirst } from "../../../lib/internal/sandbox/sandbox.ts";
import { clearPromptContributors } from "../../../lib/prompt/index.ts";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";

/** A session in a folder, on no hypha: its facts are the folder's. */
const ctx = {
	cwd: "/work",
	sessionManager: { getSessionId: () => "kept", getEntries: () => [] },
} as unknown as ExtensionContext;

let home: string;
let pi: FakePi;

beforeEach(async () => {
	home = realpathSync(mkdtempSync(join(tmpdir(), "memory-kept-")));
	// The store is opened in the account's state folder: a made-up one.
	vi.stubEnv("HOME", home);
	vi.stubEnv("XDG_STATE_HOME", "");
	vi.stubEnv("XDG_DATA_HOME", "");
	vi.stubEnv("XDG_CONFIG_HOME", "");
	vi.stubEnv("MYCELIUM_REALM", "");
	// As a fence laid before this session began leaves the home: the
	// store's folder made, empty. It makes none in a home with no
	// `.local` of its own.
	mkdirSync(join(home, ".local"));
	makeFoldersFirst(home);
	expect(
		readdirSync(join(home, ".local/state/agentic-harness")),
		"the folder the fence made, empty",
	).toEqual([]);
	pi = fakePi();
	memoryIntegration(pi);
	for (const start of pi.recorded.handlers.get("session_start") ?? []) {
		await start({}, ctx);
	}
});

afterEach(async () => {
	for (const stop of pi.recorded.handlers.get("session_shutdown") ?? []) {
		await stop({}, ctx);
	}
	clearPromptContributors();
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

/** Runs the tool named `name` as the session would, answering its text. */
async function run(
	name: string,
	params: Record<string, unknown>,
): Promise<string> {
	const tool = pi.recorded.tools.find((each) => each.name === name);
	if (tool === undefined) throw new Error(`no tool named ${name}`);
	const result = await tool.execute(
		"call",
		params as never,
		undefined,
		undefined,
		ctx as never,
	);
	return result.content
		.map((part) => (part.type === "text" ? part.text : ""))
		.join("");
}

describe("the memory tools where the fence keeps the store read-only", () => {
	it("retain a fact, recall it and forget it, in the folder a fenced session's file tools are refused", async () => {
		const store = join(home, ".local/state/agentic-harness/memory/memory.db");

		expect(await run("memory_retain", { text: "the gate is gate.sh" })).toBe(
			"Retained #1: the gate is gate.sh",
		);

		expect(existsSync(store), "the store, in the folder the fence made").toBe(
			true,
		);
		expect(await run("memory_recall", {})).toContain("the gate is gate.sh");
		expect(
			fenceRefusesWrite(store, { home, runtimeDir: undefined }),
			"the file tools of a fenced session are refused the same file",
		).toBe(true);

		await run("memory_edit", { id: 1, invalidate: true });

		expect(await run("memory_recall", {})).not.toContain("the gate is gate.sh");
	});
});
