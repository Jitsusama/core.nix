/**
 * pi-carry ahead, run as it stands: a node asks it a pass of a
 * session's scratch ahead of its carry, and that one landed. What
 * it prints and exits with is all a node reads of it, so each word
 * of the ask is taken here through the script's own reading of it,
 * which no case that calls the answer itself goes through.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../lib/internal/carry/help.ts";
import { PASS_ELSEWHERE } from "../../lib/internal/carry/scratch-ahead-asked.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { wrote } from "../lib/internal/carry/support/scratch-archive.ts";
import { machineIn, piCarry } from "./support/carry-machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261218-AHEADS";
const SESSION = "01a19111-pi-carry-ahead";

/** A machine a session runs on, with a scratch of a note, and its asks. */
function runsOn() {
	const cache = folder(made, "cache");
	const { env } = machineIn(made, "skiff", cache);
	const workspaces = join(cache, "pi", "agentic-harness.pi", "quest-workspace");
	mkdirSync(join(workspaces, QUEST), { recursive: true });
	wrote(join(workspaces, QUEST), "notes.md", "read\n");
	const asks = (...words: string[]) =>
		piCarry(env, "ahead", QUEST, "--session", SESSION, ...words);
	return { env, asks };
}

describe("pi-carry ahead", () => {
	it("answers a pass asked for a machine in one line, and exits 0", async () => {
		const one = runsOn();

		const said = await one.asks("--to", "osprey");

		expect(said).toEqual({
			code: 0,
			lines: [
				{
					kind: "ahead",
					session: SESSION,
					not: "it packs and lays within two seconds of a move",
				},
			],
		});
	}, 60_000);

	it("takes --whole with a pass, and --landed with its number", async () => {
		const one = runsOn();

		const whole = await one.asks("--to", "osprey", "--whole");
		const landed = await one.asks("--to", "osprey", "--landed", "1");

		expect(whole).toMatchObject({ code: 0, lines: [{ kind: "ahead" }] });
		expect(landed).toEqual({
			code: 1,
			lines: [
				{
					kind: "failed",
					why: `Pass 1 is none this machine sent osprey of ${SESSION}'s scratch.`,
				},
			],
		});
	}, 60_000);

	it("refuses a word of a pass on another form", async () => {
		const one = runsOn();

		const said = await piCarry(
			one.env,
			"lays",
			"--session",
			SESSION,
			"--whole",
		);

		expect(said).toEqual({
			code: ASKED_WRONGLY,
			lines: [{ kind: "failed", why: PASS_ELSEWHERE }],
		});
	}, 60_000);
});
