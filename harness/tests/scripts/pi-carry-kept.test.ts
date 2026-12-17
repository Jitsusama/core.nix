/**
 * Carrying a quest's rest on a machine whose host keeps one of its
 * sessions: the program reads the rosters where a host writes them,
 * so the session stays and the run says why, by its host.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { leavingWith, piCarry } from "./support/carry-machines.ts";

const QUEST = "QEST-20261107-CARRY7";
/** An id a roster takes: a host keeps a session by nothing else. */
const SESSION = "01a1be5c-fff0-70a1-9301-f505d5634bf6";

const made: string[] = [];
afterEach(() => removeAll(made));

/** Where the hosts on the machine at `home` keep their rosters. */
function rosters(home: string): string {
	const dir = join(
		home,
		".local",
		"state",
		"pi",
		"agentic-harness.pi",
		"host-rosters",
	);
	mkdirSync(dir, { recursive: true });
	return dir;
}

/** The roster of the host `key`, keeping `session`, as its host writes it. */
function keeps(key: string, session: string): string {
	return JSON.stringify({
		v: 1,
		key,
		sessions: [
			{
				sessionId: session,
				file: `/store/${session}.jsonl`,
				cwd: "/work",
				attended: false,
				since: "2026-11-07T20:00:00.000Z",
			},
		],
	});
}

/** The why of the last line printed, where it is the failed one. */
function failedWhy(lines: readonly unknown[]): string {
	const last = lines.at(-1);
	return typeof last === "object" &&
		last !== null &&
		"kind" in last &&
		last.kind === "failed" &&
		"why" in last &&
		typeof last.why === "string"
		? last.why
		: "";
}

describe("pi-carry, carrying a quest's rest beside a host", () => {
	it("leaves the session a host's roster keeps, and names its host", {
		timeout: 60_000,
	}, async () => {
		const cache = folder(made, "cache");
		const from = await leavingWith(made, cache, QUEST, SESSION);
		writeFileSync(
			join(rosters(from.home), "work-background.json"),
			keeps("work-background", SESSION),
		);

		const carried = await piCarry(from.env, QUEST, "--to", "osprey");

		expect(
			carried.code,
			"a session that stays leaves the carry not whole",
		).toBe(1);
		expect(carried.lines).toContainEqual({ kind: "done", files: [] });
		expect(failedWhy(carried.lines)).toContain(
			`session ${SESSION} stays here: a session the work-background host on this machine keeps`,
		);
	});

	it("leaves the session resting there while a roster can't be read", {
		timeout: 60_000,
	}, async () => {
		const cache = folder(made, "cache");
		const from = await leavingWith(made, cache, QUEST, SESSION);
		const roster = join(rosters(from.home), "work-background.json");
		writeFileSync(roster, "{");

		const carried = await piCarry(from.env, QUEST, "--to", "osprey");

		expect(
			carried.code,
			"a session that stays leaves the carry not whole",
		).toBe(1);
		expect(carried.lines).toContainEqual({ kind: "done", files: [] });
		expect(failedWhy(carried.lines)).toContain(
			`session ${SESSION} stays and one tree a session of this hypha holds stays here: a host's roster here couldn't be read (${roster}), `,
		);
	});
});
