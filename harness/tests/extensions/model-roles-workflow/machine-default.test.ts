/**
 * The model a machine starts a session on where its start names none,
 * read from settings files as pi keeps them.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { machineDefault } from "../../../extensions/model-roles-workflow/machine-default.ts";

let root: string;
let agentDir: string;
let cwd: string;

/** Write `settings` where pi reads a folder's own. */
function settingsIn(folder: string, settings: object): void {
	mkdirSync(folder, { recursive: true });
	writeFileSync(join(folder, "settings.json"), JSON.stringify(settings));
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "machine-default-"));
	agentDir = join(root, "agent");
	cwd = join(root, "work");
	mkdirSync(agentDir);
	mkdirSync(cwd);
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("the model a machine starts a session on", () => {
	it("is the provider and model its account's settings name", () => {
		settingsIn(agentDir, {
			defaultProvider: "anthropic",
			defaultModel: "claude-opus-5-5",
		});
		expect(machineDefault(cwd, agentDir)).toEqual({
			provider: "anthropic",
			id: "claude-opus-5-5",
		});
	});

	it("is nothing where the settings name no default, or only half of one", () => {
		expect(machineDefault(cwd, agentDir), "no settings at all").toBeUndefined();
		settingsIn(agentDir, { defaultModel: "claude-opus-5-5" });
		expect(machineDefault(cwd, agentDir), "a model alone").toBeUndefined();
		settingsIn(agentDir, { defaultProvider: "anthropic" });
		expect(machineDefault(cwd, agentDir), "a provider alone").toBeUndefined();
	});
});
