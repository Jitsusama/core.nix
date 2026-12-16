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
import {
	parkedSaid,
	useSigns,
} from "../../../extensions/work-integration/use-signs.ts";
import { sessionFolders } from "../../../lib/core/work/busy-among.ts";
import { clearDiscoveryCache } from "../../../lib/internal/quest/discovery/discovery.ts";
import { presence } from "../../support/worker-node.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-parked-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
});

afterEach(() => {
	clearDiscoveryCache();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const DAY_MS = 24 * 60 * 60 * 1000;

/**
 * Writes a session's record, ended as given `daysAgo`, a month by
 * default, on `quest` where one is given.
 */
function ended(
	sessionId: string,
	endReason: string,
	daysAgo = 30,
	quest?: string,
): void {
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
			...(quest === undefined ? {} : { quest }),
		}),
	);
}

/** Writes a quest's README under the stubbed data folder, at `status`. */
function quest(id: string, status: string): void {
	const folder = join(
		root,
		"data",
		"pi",
		"agentic-harness.pi",
		"quest-workflow",
		"quests",
		id,
	);
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${status}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-01",
			"updated: 2026-12-01",
			"aliases: []",
			"sessions: []",
			"---",
			"",
			"# A Quest",
			"",
		].join("\n"),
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
	expect(parkedSaid(passed), "what the run's line says of them").toEqual({
		parkedFolders: {
			heldDays: 7,
			aged: 1,
			sealed: 0,
			sessions: ["parked-eight-days"],
		},
	});
	expect(parkedSaid(new Map()), "of a run that left none out").toEqual({});
});

it("leaves out a parked session's folder once its quest is concluded, read from the quests as they stand", async () => {
	const done = "QEST-20261201-AAAAAA";
	const underWay = "QEST-20261201-BBBBBB";
	quest(done, "concluded");
	quest(underWay, "active");
	ended("on-a-finished-quest", "parked", 1, done);
	ended("on-a-quest-under-way", "parked", 1, underWay);
	// A quest no realm knows says nothing of being finished.
	ended("on-a-quest-unknown", "parked", 1, "QEST-20261201-CCCCCC");
	const passed = new Map<string, "aged" | "sealed">();

	const folders = await useSigns(
		() => Date.now() - HOUR_MS,
		passed,
	).sessionFolders?.();

	expect(folders).not.toContain("/work/on-a-finished-quest");
	expect(folders).toContain("/work/on-a-quest-under-way");
	expect(folders).toContain("/work/on-a-quest-unknown");
	expect([...passed]).toEqual([["on-a-finished-quest", "sealed"]]);
	expect(parkedSaid(passed)).toEqual({
		parkedFolders: {
			heldDays: 7,
			aged: 0,
			sealed: 1,
			sessions: ["on-a-finished-quest"],
		},
	});
});

it("reads each realm's quests once however many times one run asks the folders", async () => {
	const done = "QEST-20261201-AAAAAA";
	quest(done, "concluded");
	ended("on-a-finished-quest", "parked", 1, done);
	const signs = useSigns(() => Date.now() - HOUR_MS);

	const before = await signs.sessionFolders?.();
	// Opened again while the run goes on: the run reads as it began,
	// and the next run reads the quests afresh.
	quest(done, "active");
	clearDiscoveryCache();
	const after = await signs.sessionFolders?.();
	const next = await useSigns(() => Date.now() - HOUR_MS).sessionFolders?.();

	expect(before).not.toContain("/work/on-a-finished-quest");
	expect(after).not.toContain("/work/on-a-finished-quest");
	expect(next).toContain("/work/on-a-finished-quest");
});

it("says nothing of a park past its days that the mesh still shows, whose folder counts through that", async () => {
	// A park's marker stands until the next boot, and for good on a
	// machine that won't say when it booted: the mesh shows the session
	// all that while, and the days bound its record alone.
	ended("parked-and-shown", "parked", 8);
	ended("parked-and-gone", "parked", 8);
	const passed: string[] = [];

	const folders = await sessionFolders(
		async () => [
			{ ...presence("parked-and-shown"), cwd: "/work/parked-and-shown" },
		],
		{ passed: (session, why) => passed.push(`${session} ${why}`) },
	);

	expect(folders).toContain("/work/parked-and-shown");
	expect(folders).not.toContain("/work/parked-and-gone");
	expect(passed).toEqual(["parked-and-gone aged"]);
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
