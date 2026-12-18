/**
 * `pi-carry settle --tree` as a node runs it for a session that asks
 * the machine it left to let one tree go: node running the script as
 * it stands, on a home a session's carry left a tree in.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { removeAll } from "../lib/internal/carry/support/machines.ts";
import { leavingAndArriving, piCarry } from "./support/carry-machines.ts";

const QUEST = "QEST-20261203-NAMED2";
const SESSION = "01a19111-settle-tree";

/** Each case runs node several times over a repository made for it. */
const LONG = { timeout: 60_000 };

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A machine a session was carried from, its one tree at `~/src/app`,
 * its hypha's scratch holding a temporary folder a settle of the whole
 * carry speaks of; and settling it, of `tree` where one is named.
 */
async function left() {
	const { from, cache } = await leavingAndArriving(made, QUEST, SESSION);
	const carried = await piCarry(from.env, QUEST, "--to", "arriving");
	if (carried.code !== 0) throw new Error("The session was not carried.");
	const temp = join(
		cache,
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
		QUEST,
		"tmp",
	);
	mkdirSync(temp, { recursive: true });
	writeFileSync(join(temp, "core"), "dump");
	const settle = (...more: string[]) =>
		piCarry(from.env, "settle", QUEST, "--session", SESSION, ...more);
	return { from, settle };
}

describe("pi-carry settle --tree", () => {
	it(
		"settles the one tree named, and says nothing a settle of the whole carry says beside it",
		LONG,
		async () => {
			const { from, settle } = await left();

			const named = await settle("--tree", join(from.home, "src", "app"));
			const whole = await settle();

			expect(named).toEqual({
				code: 0,
				lines: [
					// A checkout of its own stays, on a room in other words.
					expect.objectContaining({
						kind: "tree",
						path: "~/src/app",
						did: "stays",
						why: expect.any(String),
					}),
					{ kind: "settled", session: SESSION, let: 0 },
				],
			});
			expect(
				whole.lines.map((line) => (line as { kind: string }).kind),
				"the whole carry's settle speaks of the temporary folder too, and of its record",
			).toEqual(["tree", "scratch", "settled", "record"]);
		},
	);

	it(
		"exits 64, with why, for a path the carry left no tree at",
		LONG,
		async () => {
			const { from, settle } = await left();

			const unnamed = await settle("--tree", join(from.home, "src"));

			expect(unnamed).toEqual({
				code: 64,
				lines: [
					{
						kind: "failed",
						why: `This machine's record of session ${SESSION}'s carry names no tree at ${join(from.home, "src")}, so none is let go; name one of those it left: ~/src/app.`,
					},
				],
			});
		},
	);

	it(
		"exits 1, as a settle of the whole carry does, for a session no carry left from here",
		LONG,
		async () => {
			const { from, settle } = await left();
			const never = "01a19111-never-carried";

			const none = await piCarry(
				from.env,
				"settle",
				QUEST,
				"--session",
				never,
				"--tree",
				join(from.home, "src", "app"),
			);
			const whole = await settle("--session", never);

			expect(none.code).toBe(1);
			expect(none.lines).toEqual([
				{
					kind: "failed",
					why: expect.stringContaining(`names session ${never}`),
				},
			]);
			expect(whole.code, "a whole settle of it ends the same").toBe(1);
		},
	);

	it(
		"is refused by every form but settle, which would pass it over unsaid",
		LONG,
		async () => {
			const { from } = await left();

			const arriving = await piCarry(
				from.env,
				"where",
				QUEST,
				"--from",
				"leaving",
				"--session",
				SESSION,
				"--tree",
				"/a/tree",
			);

			expect(arriving).toEqual({
				code: 64,
				lines: [
					{
						kind: "failed",
						why: "Only a settle takes --tree: pi-carry settle <hypha> --session <id> --tree <path>.",
					},
				],
			});
		},
	);
});
