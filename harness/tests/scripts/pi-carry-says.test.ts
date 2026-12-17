/**
 * pi-carry arrive --say: what the arrived session starts in and under,
 * said by the arrival itself as its last lines, so a room's launcher
 * starts one program where it started three.
 */

import { readdirSync, truncateSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../lib/internal/carry/help.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import {
	leavingWith,
	linesOf,
	machineIn,
	piCarry,
	piCarrySaid,
} from "./support/carry-machines.ts";

const QUEST = "QEST-20261107-SAYS01";
const SESSION = "01a19111-pi-says-where";

const made: string[] = [];
afterEach(() => removeAll(made));

/** One machine a session left by a carry, and one it arrives on. */
async function carriedBetween() {
	const cache = folder(made, "cache");
	const from = await leavingWith(made, cache, QUEST, SESSION);
	const to = machineIn(made, "arriving", cache);
	const carried = await piCarry(from.env, QUEST, "--to", "elsewhere-machine");
	expect(carried.code, "it left whole").toBe(0);
	const handover = join(
		cache,
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
		QUEST,
		"handover",
		thisMachine(),
	);
	const arriving = ["--from", thisMachine(), "--session", SESSION];
	return { to, handover, arriving };
}

describe("pi-carry arrive --say", () => {
	it("says where and fence last, each as its own verb says it, after the arrival's lines", {
		timeout: 60_000,
	}, async () => {
		const { to, arriving } = await carriedBetween();

		const arrived = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"where,fence",
		);

		const where = await piCarrySaid(to.env, "where", QUEST, ...arriving);
		const fence = await piCarrySaid(to.env, "fence", QUEST, ...arriving);
		const lines = arrived.stdout.split("\n");
		expect(arrived.code, arrived.stderr).toBe(0);
		expect(where.stdout, "where names a folder").not.toBe("");
		expect(
			fence.stdout,
			"this carry kept no fence, so fence says nothing",
		).toBe("");
		expect(
			lines.slice(-3),
			"the folder, an empty line for the fence no carry kept, and the end",
		).toEqual([where.stdout.trimEnd(), "", ""]);
		expect(
			linesOf(lines.slice(0, -3).join("\n")).at(-1),
			"every line before them is the arrival's own",
		).toEqual(expect.objectContaining({ kind: expect.any(String) }));
	});

	it("says them in the order asked, and one alone where one is asked", {
		timeout: 60_000,
	}, async () => {
		const { to, arriving } = await carriedBetween();

		const turned = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"fence,where",
		);
		const where = await piCarrySaid(to.env, "where", QUEST, ...arriving);
		const again = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"where",
		);

		expect(turned.code, turned.stderr).toBe(0);
		expect(turned.stdout.split("\n").slice(-3)).toEqual([
			"",
			where.stdout.trimEnd(),
			"",
		]);
		expect(again.code, again.stderr).toBe(0);
		expect(again.stdout.split("\n").slice(-2)).toEqual([
			where.stdout.trimEnd(),
			"",
		]);
	});

	it("says neither where the arrival did not come whole", {
		timeout: 60_000,
	}, async () => {
		const { to, handover, arriving } = await carriedBetween();
		const bundles = readdirSync(handover).filter((name) =>
			name.endsWith(".bundle"),
		);
		for (const name of bundles) truncateSync(join(handover, name), 10);

		const arrived = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"where,fence",
		);

		expect(bundles, "the carry bundled its tree").not.toEqual([]);
		expect(arrived.code, "a tree cut short was refused").toBe(1);
		expect(
			arrived.stdout.split("\n").slice(-2),
			"its last line is the arrival's own, and no folder follows it",
		).toEqual([expect.stringMatching(/^\{.*\}$/), ""]);
	});

	it.each([
		["a word it has no answer for", ["arrive"], "where,room"],
		["a word said twice", ["arrive"], "where,where"],
		["no word at all", ["arrive"], ""],
		["a verb that is no arrival", ["where"], "where"],
	])("refuses %s before it touches anything", async (_what, verb, say) => {
		const to = machineIn(made, "arriving", folder(made, "cache"));

		const refused = await piCarrySaid(
			to.env,
			...verb,
			QUEST,
			"--from",
			thisMachine(),
			"--session",
			SESSION,
			"--say",
			say,
		);

		expect(refused.code).toBe(ASKED_WRONGLY);
		expect(linesOf(refused.stdout)).toEqual([
			{
				kind: "failed",
				why: "Say what an arrival says last with --say where, --say fence or --say where,fence, and to arrive alone.",
			},
		]);
	});
});
