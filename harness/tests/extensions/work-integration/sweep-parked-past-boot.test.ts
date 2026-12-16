/**
 * The sweep's own sign of live sessions counts one parked before a
 * boot.
 *
 * A boot ends every park marker, so the mesh reads a parked session
 * gone until it is woken: on 10 December the first sweep after a boot
 * read 55 such sessions' trees as held by ended sessions only. The
 * sign is asked here as the sweep asks it, with the boot handed in,
 * so the case doesn't hang on how long the test's machine has run.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { useSigns } from "../../../extensions/work-integration/use-signs.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-parked-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const DAY_MS = 24 * 60 * 60 * 1000;

/** Writes a session's record, ended as given `daysAgo`, a month by default. */
function ended(sessionId: string, endReason: string, daysAgo = 30): void {
	const sessions = join(
		root,
		"state",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"sessions",
	);
	mkdirSync(sessions, { recursive: true });
	const then = new Date(Date.now() - daysAgo * DAY_MS).toISOString();
	writeFileSync(
		join(sessions, `${sessionId}.json`),
		JSON.stringify({
			sessionId,
			instanceId: "instance",
			cwd: `/work/${sessionId}`,
			openedAt: then,
			closedAt: then,
			endReason,
		}),
	);
}

const HOUR_MS = 60 * 60 * 1000;

it("counts a parked session's folder for seven days from its park whatever the boot, and says which it left out", async () => {
	// With no clock a park kept the tree its folder lies in for good:
	// on 16 December a Mac held 44 trees for sessions parked up to a
	// month before.
	ended("parked-six-days", "parked", 6);
	ended("parked-eight-days", "parked", 8);
	const passed = new Map<string, "aged" | "sealed">();

	const folders = await useSigns(
		() => Date.now() - HOUR_MS,
		passed,
	).sessionFolders?.();

	expect(folders).toContain("/work/parked-six-days");
	expect(folders).not.toContain("/work/parked-eight-days");
	expect([...passed]).toEqual([["parked-eight-days", "aged"]]);
});

it("counts a session parked before a boot as live for a day past the boot, and no longer", async () => {
	ended("parked-long-ago", "parked");
	ended("quit-long-ago", "quit");

	const justBooted = await useSigns(
		() => Date.now() - HOUR_MS,
	).liveSessions?.();
	const bootedDaysAgo = await useSigns(
		() => Date.now() - 48 * HOUR_MS,
	).liveSessions?.();

	expect(
		justBooted?.has("parked-long-ago"),
		"an hour after the boot, its trees are still its own",
	).toBe(true);
	expect(
		justBooted?.has("quit-long-ago"),
		"one somebody closed holds nothing",
	).toBe(false);
	expect(
		bootedDaysAgo?.has("parked-long-ago"),
		"two days after the boot, nobody woke it",
	).toBe(false);
});
