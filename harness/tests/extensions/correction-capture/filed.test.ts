/**
 * A rule filed where the agent fence keeps the rules read-only. The
 * fence refuses a fenced session's commands and its own file tools
 * the rules' folder (lib/internal/fence/fence-read-only.ts), and
 * `capture_lesson` writes from pi's own process, which is in no
 * fence: it files and removes a rule there all the same.
 */

import { mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import correctionCapture from "../../../extensions/correction-capture/index.ts";
import { fenceRefusesWrite } from "../../../lib/internal/fence/fence.ts";
import { type CalledTool, fakePi } from "../../support/fake-pi.ts";

let home: string;

beforeEach(() => {
	home = realpathSync(mkdtempSync(join(tmpdir(), "rule-filed-")));
	// The store is opened in the account's data folder: a made-up one.
	vi.stubEnv("HOME", home);
	vi.stubEnv("XDG_DATA_HOME", "");
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

/** The tool the extension registers, as a session calls it. */
function captureLesson(): CalledTool {
	const pi = fakePi();
	correctionCapture(pi);
	const [tool] = pi.recorded.tools;
	if (tool?.name !== "capture_lesson") throw new Error("no capture_lesson");
	return tool as unknown as CalledTool;
}

/** The rules on disk in the made-up home, as pi reads them for a prompt. */
function onDisk(): { id: string; text: string }[] {
	const file = join(
		home,
		".local/share/pi/agentic-harness.pi/governance/rules.json",
	);
	return JSON.parse(readFileSync(file, "utf8"));
}

describe("capture_lesson where the fence keeps the rules read-only", () => {
	it("files a rule, and removes it, in the folder a fenced session's file tools are refused", async () => {
		const tool = captureLesson();
		const file = join(
			home,
			".local/share/pi/agentic-harness.pi/governance/rules.json",
		);

		const filed = await tool.execute(
			"1",
			{ rules: ["Say the cause first."] },
			undefined,
			undefined,
			{},
		);

		expect(filed.content[0]?.text).toContain("Filed 1 rule");
		const [rule] = onDisk();
		expect(rule?.text).toBe("Say the cause first.");
		expect(
			fenceRefusesWrite(file, { home, runtimeDir: undefined }),
			"the file tools of a fenced session are refused the same file",
		).toBe(true);

		await tool.execute("2", { remove: rule?.id }, undefined, undefined, {});

		expect(onDisk()).toEqual([]);
	});
});
