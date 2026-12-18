/**
 * `pi-carry settle <hypha> --session <id> --landed` as a node asks
 * it: what it reads of standard input, what it refuses with nothing
 * looked at, and the code it ends with.
 */

import { describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import {
	HANDED_MOST,
	handedOn,
	type LandedWays,
	landedAnswered,
	opensHere,
} from "../../../../lib/internal/carry/settle-scratch-here.ts";

const HYPHA = "QEST-20261116-AAAAAA";
const HANDED = { on: "osprey", arrival: { session: "s-1", whole: true } };

/** One asking, as `ways` has the machine: its lines, its code and what was shed. */
async function answered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	ways: Partial<LandedWays> = {},
) {
	const lines: object[] = [];
	const shed: unknown[] = [];
	const code = await landedAnswered(
		positionals,
		values,
		(line) => lines.push(line),
		{
			read: async () => JSON.stringify(HANDED),
			shed: async ({ hypha, session, handed, say }) => {
				shed.push({ hypha, session, handed });
				say({ kind: "scratch", path: "/scratch/notes.md", did: "let go" });
				return true;
			},
			...ways,
		},
	);
	return { code, lines, shed };
}

describe("a settle asked with what its landing said", () => {
	it("lets the scratch go by what was handed, says each line and ends 0", async () => {
		const { code, lines, shed } = await answered(["settle", HYPHA], {
			session: "s-1",
		});

		expect(code).toBe(0);
		expect(shed).toEqual([{ hypha: HYPHA, session: "s-1", handed: HANDED }]);
		expect(lines).toEqual([
			{ kind: "scratch", path: "/scratch/notes.md", did: "let go" },
		]);
	});

	it.each([
		["another verb", ["arrive", HYPHA], { session: "s-1" }],
		["no hypha", ["settle"], { session: "s-1" }],
		["what is no hypha's id", ["settle", "notes"], { session: "s-1" }],
		["a word after the hypha", ["settle", HYPHA, "more"], { session: "s-1" }],
		["no session", ["settle", HYPHA], {}],
		["a session's id that is a path", ["settle", HYPHA], { session: "../s" }],
		["a tree beside it", ["settle", HYPHA], { session: "s-1", tree: "/t" }],
		["a machine beside it", ["settle", HYPHA], { session: "s-1", from: "k" }],
	])(
		"is refused with nothing read or looked at, given %s",
		async (_what, positionals, values) => {
			let read = false;
			const { code, lines, shed } = await answered(positionals, values, {
				read: async () => {
					read = true;
					return JSON.stringify(HANDED);
				},
			});

			expect(code).toBe(ASKED_WRONGLY);
			expect(read, "standard input was read").toBe(false);
			expect(shed).toEqual([]);
			expect(lines).toEqual([
				{
					kind: "failed",
					why: expect.stringContaining(
						"pi-carry settle <hypha> --session <id> --landed",
					),
				},
			]);
		},
	);

	it.each([
		["more than is read", async () => undefined],
		["no JSON", async () => "{"],
		["no object", async () => "[1]"],
		["no machine", async () => JSON.stringify({ arrival: {} })],
		["no arrival", async () => JSON.stringify({ on: "osprey" })],
		[
			"what can't be read",
			async () => {
				throw new Error("EIO");
			},
		],
	])(
		"is refused with nothing looked at where standard input holds %s",
		async (_what, read) => {
			const { code, lines, shed } = await answered(
				["settle", HYPHA],
				{ session: "s-1" },
				{ read },
			);

			expect(code).toBe(ASKED_WRONGLY);
			expect(shed).toEqual([]);
			expect(lines).toEqual([
				{
					kind: "failed",
					why: `What was handed on standard input is no JSON object of at most ${HANDED_MOST} bytes naming the machine landed on and its arrival, closed within 20 seconds, so nothing was looked at: hand {"on", "arrival"} on a pipe, then close it.`,
				},
			]);
		},
	);

	it.each([
		[
			"no carry of the session lies here",
			async () => false as const,
			`This machine holds no done file of session s-1 in hypha ${HYPHA}'s handover, so no carry of it left a scratch here to let go.`,
		],
		[
			"which name its carries lie under can't be told",
			async () => ({ untold: "Two names hold a done file." }),
			"Two names hold a done file.",
		],
		[
			"the asking is stopped",
			async () => {
				throw new Error("EACCES");
			},
			"The ask stopped before it was done: EACCES",
		],
	])("ends 1 with a line saying why where %s", async (_what, shed, why) => {
		const { code, lines } = await answered(
			["settle", HYPHA],
			{ session: "s-1" },
			{ shed },
		);

		expect(code).toBe(1);
		expect(lines).toEqual([{ kind: "failed", why }]);
	});

	it("ends 1 with the lines said and no other where an entry's removal began and didn't finish", async () => {
		const kept = {
			kind: "scratch",
			path: "/scratch/runs",
			did: "kept",
		} as const;
		const { code, lines } = await answered(
			["settle", HYPHA],
			{ session: "s-1" },
			{
				shed: async ({ say }) => {
					say(kept);
					return "kept";
				},
			},
		);

		expect(code).toBe(1);
		expect(lines).toEqual([kept]);
	});
});

/** Standard input that hands `pieces`, then ends or, `open`, never does. */
async function* input(pieces: readonly string[], open = false) {
	for (const piece of pieces) yield Buffer.from(piece);
	if (open) await new Promise(() => {});
}

describe("what standard input hands a settle", () => {
	it("is read to its end", async () => {
		expect(await handedOn(input(['{"on":', '"osprey"}']))).toBe(
			'{"on":"osprey"}',
		);
	});

	it("is read whole where its arrival is the most a node hands, with the machine's name around it", async () => {
		// A node holds the arrival alone to 256 KiB, and names the machine beside it.
		const arrival = JSON.stringify("x".repeat(256 * 1024 - 2));
		const whole = `{"on":"${"m".repeat(253)}","arrival":${arrival}}`;

		expect(await handedOn(input([whole]))).toBe(whole);
	});

	it("is read whole with a count of the most parts a carry packs beside that arrival", async () => {
		const arrival = JSON.stringify("x".repeat(256 * 1024 - 2));
		const part = (n: number) => ({
			file: `${"s".repeat(64)}.scratch.${n}.tar`,
			entries: 16_384,
			bytes: 1024 ** 3,
			sha256: "a".repeat(64),
		});
		const parts = Array.from({ length: 4096 }, (_, n) => part(n + 1));
		const counted = JSON.stringify({
			carry: "2026-12-18T19:14:28.571Z",
			parts,
		});
		const whole = `{"on":"${"m".repeat(253)}","arrival":${arrival},"counted":${counted}}`;

		expect(await handedOn(input([whole]))).toBe(whole);
	});

	it.each([
		["holds more than is read", () => input(["x".repeat(HANDED_MOST), "x"])],
		["is a terminal", () => Object.assign(input(["{}"]), { isTTY: true })],
		["isn't closed in time", () => input(["{}"], true)],
	])("is nothing where it %s", async (_what, made) => {
		expect(await handedOn(made(), 50)).toBeUndefined();
	});
});

describe("the process with a file open in a folder, on a machine with no /proc", () => {
	const NONE = "/nowhere/proc";
	const said = (code: number, stdout: string) => async () => ({
		code,
		stdout,
		stderr: "",
	});

	it("is the one lsof names with a file in it, read once for every folder asked of", async () => {
		let runs = 0;
		const openIn = opensHere(async () => {
			runs += 1;
			return said(0, "p41\nn/scratch/runs/one/log.txt\np42\nn/elsewhere\n")();
		}, NONE);

		expect(await openIn("/scratch/runs")).toBe(41);
		expect(await openIn("/scratch/notes.md")).toBeUndefined();
		expect(runs).toBe(1);
	});

	it.each([
		["ended badly, having named some", said(1, "p42\nn/elsewhere\n")],
		["named no open file at all", said(0, "")],
	])("can't be told where lsof %s", async (_what, exec) => {
		expect(await opensHere(exec, NONE)("/scratch/runs")).toBe("untold");
	});
});
