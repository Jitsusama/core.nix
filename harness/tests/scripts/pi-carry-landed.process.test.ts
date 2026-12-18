/**
 * pi-carry settle --landed, run as a node runs it: what its landing
 * said piped in on standard input, each line one JSON object, the
 * record of the session said last where the letting-go ran, and the
 * code it ends with.
 */

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../lib/internal/carry/help.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { removeAll } from "../lib/internal/carry/support/machines.ts";
import {
	leavingAndArriving,
	linesOf,
	PI_CARRY,
	piCarry,
} from "./support/carry-machines.ts";

const QUEST = "QEST-20261107-LANDED";
const SESSION = "01a19111-pi-landed";

const made: string[] = [];
afterEach(() => removeAll(made));

/** pi-carry's lines and exit code under `env`, with `handed` on its standard input. */
function landedSaid(env: NodeJS.ProcessEnv, handed: string, ...args: string[]) {
	const ran = spawnSync(
		"node",
		["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", PI_CARRY, ...args],
		{ env, input: handed, encoding: "utf8" },
	);
	return { code: ran.status, lines: linesOf(ran.stdout) };
}

/** What a landing's node hands: the machine landed on and its arrival. */
const HANDED = JSON.stringify({
	on: "elsewhere-machine",
	arrival: { session: SESSION, whole: true, at: "2026-11-07T21:00:00.000Z" },
});

/** The settle of the session's scratch, asked `--landed` under `env`. */
const settled = (env: NodeJS.ProcessEnv) =>
	landedSaid(env, HANDED, "settle", QUEST, "--session", SESSION, "--landed");

/** Why a scratch stays whole where the asking sees no process of the machine. */
const APART =
	"This settle runs in a process space of its own, where it can't see whether a process of the machine works in the scratch, so nothing of it goes.";
/** Why one stays whole on a word that names no machine the session came from. */
const NOT_FROM =
	"What elsewhere-machine said doesn't name this machine as the one the session came from, as a harness from before this doesn't.";

describe("pi-carry settle --landed", () => {
	it("judges the scratch a carry left here by what was handed, keeps it whole where that rests nothing, and says the session's record last", {
		timeout: 60_000,
	}, async () => {
		const { cache, from } = await leavingAndArriving(made, QUEST, SESSION);
		const scratch = join(
			cache,
			"pi",
			"agentic-harness.pi",
			"quest-workspace",
			QUEST,
		);
		mkdirSync(scratch, { recursive: true });
		writeFileSync(join(scratch, "notes.md"), "kept\n");
		const carried = await piCarry(from.env, QUEST, "--to", "elsewhere-machine");
		expect(carried.code, "it left whole").toBe(0);

		const { code, lines } = settled(from.env);

		expect(code).toBe(0);
		expect(lines).toEqual([
			{
				kind: "scratch",
				path: expect.stringMatching(/quest-workspace\/QEST-20261107-LANDED$/),
				did: "stays",
				why: expect.any(String),
			},
			{
				kind: "record",
				session: SESSION,
				to: "elsewhere-machine",
				whole: false,
				lacks: expect.arrayContaining([
					"No settle of its whole carry is known of on this machine, so its trees aren't known let go.",
				]),
			},
		]);
		// What was handed names no machine the session came from, which
		// is said unless this run sees no process of the machine at all.
		expect([APART, NOT_FROM]).toContain((lines[0] as { why: string }).why);
		expect(existsSync(join(scratch, "notes.md")), "the note").toBe(true);
		expect(
			existsSync(join(scratch, "handover", thisMachine())),
			"its handover",
		).toBe(true);
	});

	it("ends 1 where no carry of the session lies on the machine", {
		timeout: 60_000,
	}, async () => {
		const { from } = await leavingAndArriving(made, QUEST, SESSION);

		const { code, lines } = settled(from.env);

		expect(code).toBe(1);
		expect(lines).toEqual([
			{ kind: "failed", why: expect.stringContaining("holds no done file") },
		]);
	});

	it.each([
		[
			"what was handed is no such object",
			"[]",
			["settle", QUEST, "--session", SESSION],
		],
		[
			"a tree is named beside it",
			HANDED,
			["settle", QUEST, "--session", SESSION, "--tree", "/t"],
		],
		["another verb is given it", HANDED, ["takes"]],
		[
			"a pass ahead's mark is said beside it",
			HANDED,
			["settle", QUEST, "--session", SESSION, "--whole"],
		],
		[
			"a pass's number follows it",
			HANDED,
			["settle", QUEST, "--session", SESSION, "3"],
		],
	])(
		"is refused as asked wrongly where %s",
		{ timeout: 60_000 },
		async (_what, handed, args) => {
			const { from } = await leavingAndArriving(made, QUEST, SESSION);

			const { code, lines } = landedSaid(from.env, handed, ...args, "--landed");

			expect(code).toBe(ASKED_WRONGLY);
			expect(lines).toEqual([{ kind: "failed", why: expect.any(String) }]);
		},
	);
});
