/**
 * pi-carry arrive --say: what the arrived session starts in and under,
 * said by the arrival itself as its last lines, so a room's launcher
 * starts one program where it started three.
 */

import { readdirSync, truncateSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	type Handover,
	readHandover,
	writeHandover,
} from "../../lib/internal/carry/handover.ts";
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

/** Writes the done file in `handover` anew, as `changed` makes it. */
function doneFileAs(
	handover: string,
	changed: (done: Handover) => Handover,
): void {
	const done = readHandover(doneFileOf(handover, SESSION));
	if (done === undefined) throw new Error("the carry wrote no done file");
	writeHandover(handover, changed(done));
}

/** Every file and folder under `top`, by name. */
const allUnder = (top: string) =>
	readdirSync(top, { recursive: true, encoding: "utf8" }).sort();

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

	it("says what PI_SANDBOX takes for the fence its done file names", {
		timeout: 60_000,
	}, async () => {
		const { to, handover, arriving } = await carriedBetween();
		doneFileAs(handover, (done) => ({ ...done, fence: "none" }));

		const arrived = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"fence",
		);

		expect(arrived.code, arrived.stderr).toBe(0);
		expect(arrived.stdout.split("\n").slice(-2)).toEqual(["off", ""]);
	});

	it("ends 1 and says no word where its folder's name holds a line's end", {
		timeout: 60_000,
	}, async () => {
		const { to, handover, arriving } = await carriedBetween();
		const odd = "~/src/app\nstrict";
		doneFileAs(handover, (done) => ({
			...done,
			cwd: odd,
			trees: done.trees.map((tree) => ({ ...tree, path: odd })),
		}));

		const arrived = await piCarrySaid(
			to.env,
			"arrive",
			QUEST,
			...arriving,
			"--say",
			"where,fence",
		);

		expect(
			linesOf(arrived.stdout),
			"the arrival's own lines alone, none of them a failure: it came whole",
		).not.toContainEqual(expect.objectContaining({ kind: "failed" }));
		expect(arrived.code, "a launcher takes nothing of a run that ended 1").toBe(
			1,
		);
		expect(linesOf(arrived.stderr).at(-1)).toEqual({
			kind: "failed",
			why: expect.stringContaining("has a line's end in its name"),
		});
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
		["a word it has no answer for", "arrive", ["--say", "where,room"]],
		["a word said twice", "arrive", ["--say", "where,where"]],
		["no word at all", "arrive", ["--say", ""]],
		["the flag twice", "arrive", ["--say", "where", "--say", "fence"]],
		["a verb that is no arrival", "where", ["--say", "where"]],
	])(
		"refuses %s before it touches anything",
		{
			timeout: 60_000,
		},
		async (_what, verb, saying) => {
			const { to, arriving } = await carriedBetween();
			const cache = to.env.XDG_CACHE_HOME ?? "";
			const before = [allUnder(to.home), allUnder(cache)];

			const refused = await piCarrySaid(
				to.env,
				verb,
				QUEST,
				...arriving,
				...saying,
			);

			expect(
				[allUnder(to.home), allUnder(cache)],
				"a carry waits to arrive, and nothing of it was made or moved",
			).toEqual(before);
			expect(refused.code).toBe(ASKED_WRONGLY);
			expect(linesOf(refused.stdout)).toEqual([
				{
					kind: "failed",
					why: "Say what an arrival says last with --say where, --say fence or --say where,fence, and to arrive alone.",
				},
			]);
		},
	);
});
