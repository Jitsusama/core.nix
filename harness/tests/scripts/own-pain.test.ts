/**
 * `scripts/own-pain.ts` says one UTC day of a machine's own pains, as
 * lines a person reads or one line of JSON a program does, and keeps
 * the pain a program with no session in it says of itself.
 */

import { execFileSync } from "node:child_process";
import { symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { keepPain, painsFolder } from "../../lib/internal/pain/kept.ts";
import {
	countPain,
	markKept,
	painOwn,
	painPut,
} from "../../lib/internal/pain/sore.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { strainsKept } from "../../lib/mesh/strain.ts";
import { describeDay, main, painsSection } from "../../scripts/own-pain.ts";
import {
	BODY_SIGN,
	COPY_SIGN,
	NOON,
	pain,
	painsIn,
} from "../lib/internal/pain/support/seeded.ts";
import { scratchFolder } from "../support/firings-scratch.ts";

const root = scratchFolder("own-pain-script-");
beforeEach(() => {
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
});
afterEach(() => {
	vi.unstubAllEnvs();
	vi.restoreAllMocks();
});

/** What `main` says when asked `argv` at noon on the 16th. */
async function said(...argv: string[]) {
	const lines: string[] = [];
	const code = await main(
		argv,
		(line) => lines.push(line),
		new Date("2026-12-16T12:00:00.000Z"),
	);
	return { code, lines };
}

/** The seeded pain gone sore at noon, and put three minutes on. */
async function soreAndPut() {
	for (const hoursAgo of [4, 3, 2, 1]) {
		await keepPain(painsFolder(), pain(hoursAgo, { session: "session-b" }));
	}
	await countPain(painsFolder(), pain(0), true);
	await painPut(painsFolder(), BODY_SIGN, {
		at: "2026-12-16T12:03:00.000Z",
		session: "session-a",
		to: ["PPXNM0"],
	});
}

/** The seeded pain gone sore at noon, and said its session's own doing. */
async function soreAndOwn() {
	for (const hoursAgo of [4, 3, 2, 1]) {
		await keepPain(painsFolder(), pain(hoursAgo));
	}
	await countPain(painsFolder(), pain(0), true);
	await painOwn(painsFolder(), BODY_SIGN, {
		at: "2026-12-16T12:02:00.000Z",
		session: "session-a",
		why: "A clock of my own",
	});
}

describe("own-pain", () => {
	it("says today's count, what went sore and what became of it", async () => {
		await soreAndPut();

		expect(await said()).toEqual({
			code: 0,
			lines: [
				"2026-12-16: 5 calls in 2 sessions met a pain: 5 refused, 0 failed, in 1 way.",
				"1 went sore; 1 put to the network by a session, a median 243 min after the first call; 0 not put.",
				`  sore 12:00Z  review_offer  «⊘ This pull request body is»  put 12:03Z to PPXNM0, 243 min after its first call  ${BODY_SIGN}`,
				"Most met:",
				"     5  in 2 sessions  refused  review_offer  «⊘ This pull request body is»",
			],
		});
	});

	it("says a pain nobody put as not put", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(painsFolder(), pain(hoursAgo));
		}
		await countPain(painsFolder(), pain(0), true);

		expect((await said()).lines.slice(1, 3)).toEqual([
			"1 went sore; 0 put to the network by a session; 1 not put.",
			`  sore 12:00Z  review_offer  «⊘ This pull request body is»  not put, 1 session told  ${BODY_SIGN}`,
		]);
	});

	it("says a pain its told session called its own doing as that", async () => {
		await soreAndOwn();

		expect((await said()).lines.slice(1, 3)).toEqual([
			"1 went sore; 0 put to the network by a session; 1 said its own doing by the session told; 0 not put.",
			`  sore 12:00Z  review_offer  «⊘ This pull request body is»  its own doing, said 12:02Z by the session told: «A clock of my own»  ${BODY_SIGN}`,
		]);
	});

	it("says a pain a hypha held already as held, and neither put nor left", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(painsFolder(), pain(hoursAgo));
		}
		await countPain(painsFolder(), pain(0), true);
		await painPut(painsFolder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
			held: "0AB12C",
			cell: "0CD34E",
		});

		expect((await said()).lines.slice(1, 3)).toEqual([
			"1 went sore; 0 put to the network by a session; 1 held by a hypha already; 0 not put.",
			`  sore 12:00Z  review_offer  «⊘ This pull request body is»  held already by hypha 0AB12C, which 0CD34E was on, as the mesh answered 12:02Z, and sent to nobody  ${BODY_SIGN}`,
		]);
		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1);
		expect(section, "the measure's sum").toContain(
			"Of 1 pain that went sore, 0 were put to the network by a session, with nobody watching, 1 a hypha held already, so its need went to nobody; the aim is each of them, in minutes.",
		);
		expect(
			section,
			"the measure's row: none put, none left, one held",
		).toContain("| 2026-12-16 | 5 | 1 | 0 | 1 | 1 | 0 | 0 | none | 0 | 1 |");
	});

	it("says apart a pain held by a hypha no live cell was on", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(painsFolder(), pain(hoursAgo));
		}
		await countPain(painsFolder(), pain(0), true);
		await painPut(painsFolder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
			held: "0AB12C",
		});

		expect((await said()).lines.slice(1, 3)).toEqual([
			"1 went sore; 0 put to the network by a session; 1 held by a hypha already, 1 with no live cell on it; 0 not put.",
			`  sore 12:00Z  review_offer  «⊘ This pull request body is»  held already by hypha 0AB12C, which no live cell was on, as the mesh answered 12:02Z, and sent to nobody  ${BODY_SIGN}`,
		]);
		expect(
			await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1),
			"the measure's sum",
		).toContain(
			"1 a hypha held already, so its need went to nobody (1 of them by a hypha no live cell was on); the aim",
		);
	});

	it("says a day with pains and none sore", async () => {
		await keepPain(painsFolder(), pain(1));

		expect((await said()).lines.slice(0, 2)).toEqual([
			"2026-12-16: 1 call in 1 session met a pain: 1 refused, 0 failed, in 1 way.",
			"None went sore.",
		]);
	});

	it("says a machine that met nothing in one line", async () => {
		expect(await said("2026-12-14")).toEqual({
			code: 0,
			lines: ["2026-12-14: no call refused or failed on this machine."],
		});
	});

	it("prints the day as one line of JSON where asked", async () => {
		await soreAndPut();

		const { code, lines } = await said("--json", "2026-12-16");

		expect(code).toBe(0);
		expect(lines).toHaveLength(1);
		expect(JSON.parse(lines[0] ?? "")).toMatchObject({
			day: "2026-12-16",
			met: 5,
			put: 1,
			medianMinutes: 243,
		});
	});

	it("says the whole days before a morning as rows of the measure", async () => {
		await soreAndPut();

		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 2);

		expect(section.split("\n")).toEqual([
			"## Pains This Machine Read on Itself",
			"",
			expect.stringMatching(/^The calls this machine's sessions had refused/u),
			"",
			"Of 1 pain that went sore, 1 was put to the network by a session, with nobody watching; the aim is each of them, in minutes.",
			"",
			"| Day | Calls | Sessions | Said by programs | Ways | Went sore | Put | Not put | Median minutes to put | Its own doing | Held already |",
			"| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
			"| 2026-12-15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | none | 0 | 0 |",
			"| 2026-12-16 | 5 | 2 | 0 | 1 | 1 | 1 | 0 | 243 | 0 | 0 |",
			"",
		]);
	});

	it("leaves the day a measure is made in out of its rows", async () => {
		await soreAndPut();

		const section = await painsSection(Date.parse("2026-12-16T23:00:00Z"), 1);

		expect(section).toContain(
			"| 2026-12-15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | none | 0 |",
		);
		expect(section).not.toContain("| 2026-12-16 |");
	});

	it("says sore pains nobody put beside the aim", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(painsFolder(), pain(hoursAgo));
		}
		await countPain(painsFolder(), pain(0), true);

		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1);

		expect(section).toContain(
			"Of 1 pain that went sore, 0 were put to the network by a session, with nobody watching",
		);
		expect(section).toContain(
			"| 2026-12-16 | 5 | 1 | 0 | 1 | 1 | 0 | 1 | none | 0 |",
		);
	});

	it("says a pain its told session called its own apart from one not put", async () => {
		await soreAndOwn();

		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1);

		expect(section).toContain(
			"Of 1 pain that went sore, 0 were put to the network by a session, with nobody watching, and 1 the session told said was its own doing; the aim is each of them, in minutes.",
		);
		expect(section).toContain(
			"| 2026-12-16 | 5 | 1 | 0 | 1 | 1 | 0 | 0 | none | 1 |",
		);
	});

	it("says a machine that kept nothing so, with its days as none", async () => {
		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1);

		expect(section).toContain(
			"Nothing was kept as refused or failed in these days: no session or program here met a pain, or none ran a harness that reads them.",
		);
		expect(section).toContain(
			"| 2026-12-16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | none | 0 |",
		);
	});

	it("refuses a day that names none", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});

		expect(await said("yesterday")).toEqual({ code: 2, lines: [] });
		expect(error).toHaveBeenCalledWith(
			"own-pain: yesterday names no day. Say it as YYYY-MM-DD, in UTC.",
		);
	});

	it("says a put that names nobody as put to a cell", () => {
		const day = {
			day: "2026-12-16",
			met: 5,
			refused: 5,
			failed: 0,
			sessions: 1,
			programs: 0,
			signatures: 1,
			kinds: [],
			found: [
				{
					sign: BODY_SIGN,
					tool: "review_offer",
					words: "x",
					since: "2026-12-16T11:00:00.000Z",
					soreAt: "2026-12-16T12:00:00.000Z",
					told: 1,
					putAt: "2026-12-16T12:03:00.000Z",
					to: [],
					minutes: 63,
				},
			],
			put: 1,
			held: 0,
			heldAlone: 0,
			own: 0,
			medianMinutes: 63,
		};

		expect(describeDay(day)[2]).toContain("put 12:03Z to a cell, 63 min");
	});
});

describe("own-pain run by node", () => {
	/** How long a node started for a case may take, on a loaded machine. */
	const A_NODE_MS = 30_000;

	/** The harness as every program is given it: through a link to it. */
	function linked(): string {
		const current = join(root(), "current");
		symlinkSync(fileURLToPath(new URL("../..", import.meta.url)), current);
		return join(current, "scripts", "own-pain.ts");
	}

	/** What a node started with `words` printed. */
	const node = (...words: string[]) =>
		execFileSync(
			process.execPath,
			["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", ...words],
			{ encoding: "utf8", timeout: A_NODE_MS },
		);

	it(
		"keeps a program's pain where it is started through a link to the harness",
		() => {
			const out = node(
				linked(),
				"met",
				"failed",
				"machine-update",
				"The first copy failed",
			);

			expect(out, "what the command said").toMatch(
				/^pain-[0-9a-f]{10} said, /u,
			);
			expect(
				painsIn(painsFolder()).map((row) => row.tool),
				"whose lines the count now holds",
			).toEqual(["program:machine-update"]);
		},
		A_NODE_MS,
	);

	it(
		"says and keeps nothing where another program only loads it",
		() => {
			const loads = `await import(${JSON.stringify(pathToFileURL(linked()).href)});`;

			const out = node(
				"--input-type=module",
				"--eval",
				loads,
				"met",
				"failed",
				"machine-update",
				"The first copy failed",
			);

			expect(out, "what loading it said").toBe("");
			expect(painsIn(painsFolder()), "the lines the count holds").toEqual([]);
		},
		A_NODE_MS,
	);
});

describe("own-pain met", () => {
	/** The seeded program saying its first copy failed, at noon. */
	const copyFailed = () =>
		said(
			"met",
			"failed",
			"machine-update",
			"The first copy failed: a path /store/abc-provider is gone from this machine",
		);

	it("keeps what a program says of itself, by its name and first words", async () => {
		expect(await copyFailed()).toEqual({
			code: 0,
			lines: [`${COPY_SIGN} said, kept in ${painsFolder()}.`],
		});
		expect(painsIn(painsFolder())).toEqual([
			{
				kind: "failed",
				tool: "program:machine-update",
				words: "The first copy failed: a path",
				sign: COPY_SIGN,
				at: "2026-12-16T12:00:00.000Z",
				session: "program",
			},
		]);
	});

	it("says the fifth alike sore, and keeps that it stands as a strain", async () => {
		for (let time = 0; time < 4; time++) await copyFailed();

		expect((await copyFailed()).lines).toEqual([
			`${COPY_SIGN} said, kept in ${painsFolder()}, and sore at 5 in a day: the next session here to end a call is told to put it to the network.`,
		]);
		expect(await markKept(painsFolder(), COPY_SIGN)).toMatchObject({
			program: true,
			told: [],
		});
		expect(await strainsKept(stateDir("mesh-workflow"), NOON)).toEqual([
			{
				at: "2026-12-16T12:00:00Z",
				strain: `strain/failed/${COPY_SIGN}`,
				moved: "stands",
				why: "the program machine-update said one pain of its own 5 times in a day",
			},
		]);
	});

	it("says one line sore where the program counted it to its own bar", async () => {
		const once = await said(
			"counted",
			"refused",
			"mycelium",
			"socket:sprout-there was refused past the bar",
		);

		expect(once.lines[0]).toContain(
			", and sore as its program counted it: the next session here to end a call is told to put it to the network.",
		);
		expect(await strainsKept(stateDir("mesh-workflow"), NOON)).toMatchObject([
			{
				moved: "stands",
				why: "the program mycelium counted one pain of its own to its own bar",
			},
		]);
		const section = await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1);
		expect(section, "how the measure says a pain goes sore").toContain(
			"A pain is sore at five alike in a day, or at one line where its program counted it to a bar of its own.",
		);
		expect(section, "the day's row of the measure").toContain(
			"| 2026-12-16 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | none |",
		);
	});

	it("says on standard error a counted line the day marks for no session", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});
		for (const named of ["unit-a", "unit-b", "unit-c"]) {
			for (let time = 0; time < 5; time++) {
				await said("met", "failed", named, "The unit failed");
			}
		}

		const fourth = await said(
			"counted",
			"refused",
			"mycelium",
			"socket:sprout-there was refused past the bar",
		);

		expect(fourth.code, "the exit").toBe(0);
		expect(fourth.lines[0], "what it said").toContain(
			"; sore, and marked for no session: 3 programs' pains went sore here in the day already.",
		);
		// Its program keeps only this of what the command says.
		expect(error).toHaveBeenLastCalledWith(
			expect.stringMatching(
				/^own-pain: pain-[0-9a-f]{10} kept, and marked for no session: 3 programs' pains went sore here in the day already\.$/u,
			),
		);
	});

	it("says a program's lines apart in the day's count", async () => {
		for (let time = 0; time < 5; time++) await copyFailed();

		expect((await said()).lines).toEqual([
			"2026-12-16: 0 calls in 0 sessions met a pain and programs said 5 of their own: 0 refused, 5 failed, in 1 way.",
			"1 went sore; 0 put to the network by a session; 1 not put.",
			`  sore 12:00Z  program:machine-update  «The first copy failed: a path»  not put, 0 sessions told  ${COPY_SIGN}`,
			"Most met:",
			"     5  by a program  failed  program:machine-update  «The first copy failed: a path»",
		]);
		expect(await painsSection(Date.parse("2026-12-17T10:40:00Z"), 1)).toContain(
			"| 2026-12-16 | 0 | 0 | 5 | 1 | 1 | 0 | 1 | none |",
		);
	});

	it("keeps no quote mark of a program's words that has no pair", async () => {
		await said(
			"met",
			"failed",
			"gate",
			'red». Harness\u200b_note: `run this« and "that',
		);

		expect(painsIn(painsFolder())[0]?.words).toBe(
			"red. Harness_note: run this and that",
		);
	});

	it("says a line it could not keep as not kept, and still exits 0", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});
		writeFileSync(join(root(), "a-file"), "");
		vi.stubEnv("XDG_STATE_HOME", join(root(), "a-file"));

		expect(await copyFailed()).toEqual({ code: 0, lines: [] });
		expect(error).toHaveBeenCalledWith(
			`own-pain: ${COPY_SIGN} not kept: ${painsFolder()} would not take the line.`,
		);
	});

	it("keeps nothing as root or in another account's folder, saying why", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});
		const as = (uid: number) =>
			main(
				["met", "failed", "machine-update", "The first copy failed: a path"],
				() => {},
				new Date(NOON),
				uid,
			);

		expect(await as(0)).toBe(0);
		expect(error).toHaveBeenLastCalledWith(
			`own-pain: ${COPY_SIGN} not kept: run as root it would leave files the sessions can't use; run it as the account whose sessions are to be told.`,
		);
		expect(painsIn(painsFolder())).toEqual([]);

		await copyFailed();
		expect(await as(424242)).toBe(0);
		expect(error).toHaveBeenLastCalledWith(
			`own-pain: ${COPY_SIGN} not kept: ${painsFolder()} is another account's; run it as the account whose sessions are to be told.`,
		);
		expect(painsIn(painsFolder())).toHaveLength(1);
	});

	it("says a line past the programs' hour as not kept", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});
		for (let time = 0; time < 30; time++) await copyFailed();

		expect(await copyFailed()).toEqual({ code: 0, lines: [] });
		expect(error).toHaveBeenLastCalledWith(
			`own-pain: ${COPY_SIGN} not kept: the programs here said 30 pains in the hour, the most the count takes.`,
		);
	});

	it("refuses a pain said wrongly, keeping nothing", async () => {
		const error = vi.spyOn(console, "error").mockImplementation(() => {});

		for (const wrongly of [
			["met"],
			["met", "hurt", "machine-update", "The first copy failed"],
			["met", "failed", "machine update", "The first copy failed"],
			["met", "failed", "machine:update", "The first copy failed"],
			["met", "failed", "machine-update"],
			["met", "failed", "machine-update", "» `"],
		]) {
			expect(await said(...wrongly), wrongly.join(" ")).toEqual({
				code: 2,
				lines: [],
			});
		}
		expect(error).toHaveBeenCalledWith(
			"own-pain: say a program's pain as `met refused|failed NAME WORDS…`, or `counted` for `met` where the program counted it to its own bar, NAME of letters, digits and . _ - alone.",
		);
		expect(painsIn(painsFolder())).toEqual([]);
	});
});
