/**
 * merge-gate.sh, whole, where the package is a folder of origin's
 * repository (GATE_FOLDER in gate-objects.sh): bash running the gate on
 * a cloud room whose main holds, under the folder, what the gate judges
 * a change against, with this checkout's Biome and vitest installed in
 * the folder. They run for real, so this file is in the process lane.
 * The gates after it, each run alone with stand-ins, are
 * gate-here-folder.test.ts's.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs copies of them, made below.
import "../../scripts/gate-objects.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a room is the commit's own, which each case
// commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import "../../scripts/merge-gate.sh";
import { plantParentByGraph } from "./support/commit-graph.ts";
import { forgeAsMerged } from "./support/forged-object.ts";
import { folderRead, scriptsReading } from "./support/gate-folder.ts";
import {
	gateState,
	judgedOnMain,
	KEPT_TEST,
	keptTest,
	LOOSE,
	OLD,
	SUPPRESSION_LIST,
	suppressionList,
	tooled,
} from "./support/merge-gate-fixture.ts";
import {
	answer,
	CHECK,
	kept,
	type Machine,
	machine as room,
	runs,
} from "./support/room-gates.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

describe("merge-gate.sh where the package is a folder of origin's repository", () => {
	const PKG = folderRead();
	const GATE = (): string => join(scriptsReading(made, PKG), "merge-gate.sh");

	/**
	 * A room whose main holds, under the folder, what merge-gate.sh
	 * judges a change against and the check a commit carries, with Biome
	 * and vitest installed in the folder. They run for real, so the
	 * room's stand-in for node goes, and the gate's state is where Biome
	 * reads a nested config.
	 */
	async function judging(): Promise<Machine> {
		const on = { ...(await room(made)), state: gateState(made) };
		rmSync(join(on.bin, "node"));
		const files = {
			...judgedOnMain(),
			"scripts/lent-check-run.sh": CHECK,
			"scripts/pi-host.ts": "export const host = 1;\n",
			"scripts/judged-by-main.txt": `${PKG}/scripts/**\n`,
		};
		await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
		for (const [file, text] of Object.entries(files)) {
			const path = join(on.checkout, PKG, file);
			mkdirSync(dirname(path), { recursive: true });
			writeFileSync(path, text);
		}
		await git(on.checkout, "add", PKG);
		await git(on.checkout, "commit", "-q", "-m", "the package");
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");
		tooled(join(on.checkout, PKG));
		return on;
	}

	/**
	 * Commits `files`, each with its text, on `branch` cut from origin's
	 * main, or from `from` where a case names another commit.
	 */
	async function changed(
		on: Machine,
		files: Record<string, string>,
		branch = "work",
		from = "origin/main",
	): Promise<string> {
		await git(on.checkout, "checkout", "-q", "-B", branch, from);
		for (const [file, text] of Object.entries(files)) {
			const path = join(on.checkout, file);
			mkdirSync(dirname(path), { recursive: true });
			writeFileSync(path, text);
		}
		await git(on.checkout, "add", ...Object.keys(files));
		await git(on.checkout, "commit", "-q", "-m", "change");
		return git(on.checkout, "rev-parse", "HEAD");
	}

	it.each([
		["the checkout's top", (on: Machine) => on.checkout],
		["a folder of the package", (on: Machine) => join(on.checkout, PKG, "lib")],
	])(
		"judges the folder, started at %s, and hands the commit asked to the gates after it",
		{ timeout: 60_000 },
		async (_, started) => {
			const on = await judging();
			const sha = await changed(on, {
				[`${PKG}/lib/tidy.ts`]: "export const tidy = 1;\n",
				"elsewhere/untidy.ts": "export   const untidy=1\n",
			});

			const answered = await answer(
				{ ...on, checkout: started(on) },
				GATE(),
				sha,
			);

			expect(answered.code, answered.said).toBe(0);
			const head = new RegExp(
				`the check passed here at ${sha} \\(the folder ${PKG} as ([0-9a-f]{40})\\)`,
			).exec(answered.said)?.[1];
			expect(head, answered.said).toBeDefined();
			expect(answered.said, "each gate made the same commit").toContain(
				`host-gate: ${sha} (the folder ${PKG} as ${head}) touches nothing`,
			);
		},
	);

	it("refuses a file under the folder that Biome faults, named from the package's top", {
		timeout: 60_000,
	}, async () => {
		const on = await judging();
		const sha = await changed(on, {
			[`${PKG}/lib/untidy.ts`]: "export   const untidy=1\n",
		});

		const answered = await answer(on, GATE(), sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`merge-gate: Biome faults 1 file(s) at ${sha} (the folder ${PKG} as `,
		);
		expect(answered.said).toContain("lib/untidy.ts");
		expect(answered.said).not.toContain(`${PKG}/lib/untidy.ts`);
		expect(runs(on)).toBe(0);
	});

	it("refuses a head that conflicts with main under the folder, in its own words", {
		timeout: 60_000,
	}, async () => {
		const on = await judging();
		const sha = await changed(on, {
			[`${PKG}/lib/both.ts`]: "export const both = 1;\n",
		});
		await changed(
			on,
			{ [`${PKG}/lib/both.ts`]: "export const both = 2;\n" },
			"main",
		);
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");

		const answered = await answer(on, GATE(), sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain("doesn't merge cleanly with main");
		expect(answered.said).not.toContain("than its own changes there make");
		expect(runs(on)).toBe(0);
	});

	it.each([
		["refuses it, where no commit owns up to it", "the check goes", 1],
		[
			"lets it out, where a commit of the repository's owns up to it",
			`the check goes with its code\n\nTest-Gone: ${KEPT_TEST}`,
			0,
		],
	])(
		"names a test file taken out under the folder from the package's top, and %s",
		{ timeout: 60_000 },
		async (_, message, code) => {
			const on = await judging();
			await changed(on, { [`${PKG}/${KEPT_TEST}`]: keptTest() }, "main");
			await git(on.checkout, "push", "-q", "origin", "main");
			await git(on.checkout, "fetch", "-q", "origin");
			await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
			await git(on.checkout, "rm", "-q", `${PKG}/${KEPT_TEST}`);
			await git(on.checkout, "commit", "-q", "-m", message);
			const sha = await git(on.checkout, "rev-parse", "HEAD");

			const answered = await answer(on, GATE(), sha);

			expect(answered.code, answered.said).toBe(code);
			expect(answered.said).toContain(
				code === 1
					? `  Test-Gone: ${KEPT_TEST}\n`
					: `each owned up to in a commit's message; that passes, said here:\n  ${KEPT_TEST}\n`,
			);
			expect(answered.said).not.toContain(`${PKG}/${KEPT_TEST}`);
		},
	);

	it.each([
		["a folder that is no checkout", async (on: Machine) => on.state],
		[
			"a checkout whose folder is a repository begun there",
			async (on: Machine) => {
				await git(join(on.checkout, PKG), "init", "-q");
				return on.checkout;
			},
		],
	])("judges nothing started from %s", async (_, started) => {
		const on = await judging();
		const sha = await changed(on, {
			[`${PKG}/lib/tidy.ts`]: "export const tidy = 1;\n",
		});
		const from = await started(on);

		const answered = await answer({ ...on, checkout: from }, GATE(), sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`is in no checkout that holds the folder ${PKG} as its own`,
		);
		expect(answered.said).not.toContain(`(the folder ${PKG} as `);
		expect(runs(on)).toBe(0);
	});

	// The cases merge-gate.test.ts holds the gate to with the package at
	// the repository's top, here where it reads a folder: once the
	// scripts name one, those judge a copy with the word emptied, and
	// only these the scripts that merge.
	describe("reads only what it hashed, whatever the checkout says", () => {
		const UNTIDY = {
			[`${PKG}/lib/untidy.ts`]: "export   const untidy=1\n",
		};

		it("judges the head origin holds, though the checkout forges it as merged", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const sha = await changed(on, UNTIDY);
			await git(on.checkout, "push", "-q", "origin", "HEAD:work");
			const main = await git(on.checkout, "rev-parse", "origin/main");
			await forgeAsMerged(on.checkout, sha, main);
			const forged = await git(on.checkout, "diff", "--name-only", main, sha);
			expect(forged, "the forged head reads as no change").toBe("");

			const answered = await answer(on, GATE(), sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain("lib/untidy.ts");
		});

		it.each(["GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"])(
			"refuses a forged head, though %s names the checkout's objects",
			{ timeout: 60_000 },
			async (variable) => {
				const on = await judging();
				const sha = await changed(on, UNTIDY);
				const main = await git(on.checkout, "rev-parse", "origin/main");
				await forgeAsMerged(on.checkout, sha, main);
				const common = await git(
					on.checkout,
					"rev-parse",
					"--path-format=absolute",
					"--git-common-dir",
				);

				const answered = await answer(on, GATE(), sha, undefined, {
					[variable]: join(common, "objects"),
				});

				expect(answered.code, answered.said).toBe(1);
				expect(answered.said, "the forgery refused").toContain(
					`${sha} couldn't be fetched whole, from this checkout or from origin`,
				);
				expect(answered.said, "judged as no change").not.toContain(
					"host-gate:",
				);
			},
		);

		it("refuses a change Biome would format, whatever the checkout's commit-graph says", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const sha = await changed(on, UNTIDY);
			await git(on.checkout, "checkout", "-q", "-B", "moved", "origin/main");
			await git(on.checkout, "commit", "-q", "--allow-empty", "-m", "moves");
			const behind = await git(on.checkout, "rev-parse", "HEAD");
			await git(on.checkout, "commit", "-q", "--allow-empty", "-m", "again");
			await git(on.checkout, "push", "-q", "origin", "HEAD:main");
			await git(on.checkout, "fetch", "-q", "origin");
			// A graph naming the head as a parent of main's commit before its
			// newest would make the head the commit the two were cut from.
			const main = await git(on.checkout, "rev-parse", "origin/main");
			await plantParentByGraph(on.checkout, behind, sha);
			const planted = await git(on.checkout, "merge-base", main, sha);
			expect(planted, "the graph names the head as merged").toBe(sha);

			const answered = await answer(on, GATE(), sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain("lib/untidy.ts");
		});

		it.each([
			["at the repository's top", ""],
			["in the package's folder", PKG],
		])(
			"merges a list as git does by default, whatever the checkout's attributes %s say",
			{ timeout: 60_000 },
			async (_, where) => {
				const on = await judging();
				// The head lists a new suppression beside OLD's line, which main
				// then takes off: merged as a union both lines would stand.
				const sha = await changed(on, {
					[`${PKG}/scripts/new.sh`]: LOOSE,
					[`${PKG}/${SUPPRESSION_LIST}`]: suppressionList(
						`${OLD} 1`,
						"scripts/new.sh 1",
					),
				});
				await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
				await git(on.checkout, "rm", "-q", `${PKG}/${OLD}`);
				writeFileSync(
					join(on.checkout, PKG, SUPPRESSION_LIST),
					suppressionList(),
				);
				await git(on.checkout, "commit", "-q", "-a", "-m", "old goes");
				await git(on.checkout, "push", "-q", "origin", "main");
				await git(on.checkout, "fetch", "-q", "origin");
				writeFileSync(
					join(on.checkout, where, ".gitattributes"),
					"*.txt merge=union\n",
				);

				const answered = await answer(on, GATE(), sha);

				expect(answered.code, answered.said).toBe(1);
				expect(answered.said).toContain("doesn't merge cleanly with main");
				expect(answered.said).toContain(SUPPRESSION_LIST);
				expect(runs(on)).toBe(0);
			},
		);
	});

	describe("asked for its pass, by a folder HARNESS_GATE_OUT names", () => {
		const TIDY = { [`${PKG}/lib/tidy.ts`]: "export const tidy = 1;\n" };
		/** How a check that held nothing against the base ends, as the gate reads it. */
		const HELD_NOTHING = [
			'echo "lent-check-run: nothing here was held against $1, whose own checkout was never run" >&2',
			'echo "lent-check-run: passed" >&2',
		];

		it("writes that the commit asked passed against origin's main, once every gate has", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const sha = await changed(on, TIDY);
			const main = await git(on.checkout, "rev-parse", "origin/main");
			const out = join(folder(made, "out"), "pass");

			const answered = await answer(on, GATE(), sha, undefined, {
				HARNESS_GATE_OUT: out,
			});

			expect(answered.code, answered.said).toBe(0);
			expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
			const log = readFileSync(
				join(out, `gate-${sha.slice(0, 8)}.log`),
				"utf8",
			).split("\n");
			expect(log[0]).toBe(`head ${sha} base ${main} tip none`);
			// The repository's own gate tells this gate's log from another
			// folder's, which leaves files of the same names, by these words.
			expect(log[1], "the line that says whose pass it is").toMatch(
				new RegExp(
					`^the folder ${PKG}, judged as [0-9a-f]{40} against [0-9a-f]{40}$`,
				),
			);
			// The check this commit carries says nothing of the base.
			expect(log.slice(2), "how the log ends").toEqual([
				"held against the base: not said",
				"rc=0",
				"",
			]);
			expect(readdirSync(out).sort(), "what the folder holds").toEqual([
				`gate-${sha.slice(0, 8)}.log`,
				"rc.txt",
			]);
			expect(answered.said).toContain(
				`host-gate: the pass for ${sha} against ${main} is written in ${out}`,
			);
		});

		// A head cut on another is gated while that one lands. The check
		// the head carries moves origin's main to the commit under it, so
		// the first two gates judge beside the main of before and the last
		// beside one that holds what lay under the head. A head cut on
		// main, gated while another's change lands, is judged so too, and
		// what it makes with that change is a merged run's to weigh.
		const standsFrom = async (
			cutOn: (under: string) => string,
		): Promise<void> => {
			const on = await judging();
			const main = await git(on.checkout, "rev-parse", "origin/main");
			const under = await changed(
				on,
				{ [`${PKG}/lib/under.ts`]: "export const under = 1;\n" },
				"under",
			);
			await git(on.checkout, "push", "-q", "origin", "under");
			const sha = await changed(
				on,
				{
					...TIDY,
					[`${PKG}/scripts/lent-check-run.sh`]: [
						`git --git-dir='${on.origin}' update-ref refs/heads/main ${under}`,
						...HELD_NOTHING,
						"",
					].join("\n"),
				},
				"work",
				cutOn(under),
			);
			const out = join(folder(made, "out"), "pass");

			const answered = await answer(on, GATE(), sha, undefined, {
				HARNESS_GATE_OUT: out,
			});

			expect(answered.code, answered.said).toBe(0);
			expect(
				await git(on.origin, "rev-parse", "refs/heads/main"),
				"origin's main, once the check has run",
			).toBe(under);
			const log = readFileSync(
				join(out, `gate-${sha.slice(0, 8)}.log`),
				"utf8",
			).split("\n");
			expect(log[0]).toBe(`head ${sha} base ${main} tip none`);
			expect(log[1], "the folder's commits each gate judged").toMatch(
				new RegExp(
					`^the folder ${PKG}, judged as [0-9a-f]{40} against [0-9a-f]{40} as the whole gate began, and as [0-9a-f]{40} against [0-9a-f]{40} by the last gate, which began after origin's main moved to ${under}$`,
				),
			);
			expect(log.slice(2), "how the log ends").toEqual([
				"held against the base: nothing",
				"rc=0",
				"",
			]);
			expect(answered.said).toContain(
				`host-gate: the pass for ${sha} against ${main} is written in ${out}`,
			);
		};

		it.each([
			["what lay under the head lands", (under: string) => under],
			[
				"main takes a change to the package the head doesn't hold",
				() => "origin/main",
			],
		])(
			"writes the pass against the main it began on, where %s while its gates run",
			{ timeout: 60_000 },
			(_, cutOn) => standsFrom(cutOn),
		);

		// The same gates, handed down what merge-gate.sh itself hands,
		// where the check the head carries moves origin's main to a commit
		// the head doesn't hold, which changes a script main's gate judges
		// by its own copy.
		it("ends 1, writing none, where main takes a script its gate judges by that the head doesn't hold while its gates run", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const beside = await changed(
				on,
				{ [`${PKG}/scripts/beside.sh`]: "echo beside\n" },
				"beside",
			);
			await git(on.checkout, "push", "-q", "origin", "beside");
			const sha = await changed(on, {
				...TIDY,
				[`${PKG}/scripts/lent-check-run.sh`]: [
					`git --git-dir='${on.origin}' update-ref refs/heads/main ${beside}`,
					...HELD_NOTHING,
					"",
				].join("\n"),
			});
			const out = join(folder(made, "out"), "pass");

			const answered = await answer(on, GATE(), sha, undefined, {
				HARNESS_GATE_OUT: out,
			});

			expect(answered.code, answered.said).toBe(1);
			expect(
				await git(on.origin, "rev-parse", "refs/heads/main"),
				"origin's main, once the check has run",
			).toBe(beside);
			expect(answered.said).toContain(
				`host-gate: ${sha} passed, but origin's main moved under ${PKG} while the gates ran (the folder as `,
			);
			expect(answered.said).toContain(
				` at ${beside} now), so no one main is what it passed against and no pass is written.`,
			);
			expect(
				existsSync(out) ? readdirSync(out) : [],
				"what the folder named for the pass holds",
			).toEqual([]);
		});

		// A pass made against one main stands against a later one only
		// where the base excused nothing the head showed. The check a
		// commit carries ends by saying whether it ran the base's own
		// checkout, and the pass says it on, in its third line, which the
		// repository's own gate reads letter for letter.
		describe("says in its third line what was held against the base", () => {
			const NEVER =
				'echo "lent-check-run: nothing here was held against $1, whose own checkout was never run" >&2';
			const RAN =
				'echo "lent-check-run: what failed here was held against $1, whose own checkout was run" >&2';
			const PASSED = 'echo "lent-check-run: passed" >&2';

			/**
			 * The pass's third line for a head whose check is `check`, and
			 * which changes `moved` beside it.
			 */
			async function third(
				check: string[] | undefined,
				given: NodeJS.ProcessEnv = {},
				moved: Record<string, string> = TIDY,
			): Promise<string | undefined> {
				const on = await judging();
				const sha = await changed(on, {
					...moved,
					...(check === undefined
						? {}
						: {
								[`${PKG}/scripts/lent-check-run.sh`]: `${check.join("\n")}\n`,
							}),
				});
				const out = join(folder(made, "out"), "pass");

				const answered = await answer(on, GATE(), sha, undefined, {
					HARNESS_GATE_OUT: out,
					...given,
				});

				expect(answered.code, answered.said).toBe(0);
				const log = readFileSync(
					join(out, `gate-${sha.slice(0, 8)}.log`),
					"utf8",
				).split("\n");
				expect(log, "the pass's lines").toHaveLength(5);
				expect(log[3], "the line after it").toBe("rc=0");
				return log[2];
			}

			it("nothing, where the check ended saying it never ran the base's own checkout", {
				timeout: 60_000,
			}, async () => {
				expect(await third(["echo checked", NEVER, PASSED])).toBe(
					"held against the base: nothing",
				);
			});

			it("that the base's own checkout was run, where the check ended saying so", {
				timeout: 60_000,
			}, async () => {
				expect(await third(["echo checked", RAN, PASSED])).toBe(
					"held against the base: its own checkout was run",
				);
			});

			// No check runs for a head that moves nothing of the package, so
			// nothing says what was held, whatever the asking shell names.
			it("that it was not said, where the head moves nothing of the package and no check ran", {
				timeout: 60_000,
			}, async () => {
				expect(
					await third(
						undefined,
						{ HARNESS_GATE_HELD: "nothing" },
						{ "beside.txt": "beside the package\n" },
					),
				).toBe("held against the base: not said");
			});

			it.each([
				["said neither", [PASSED], {}],
				[
					"said it never ran it, and then more before it passed",
					[NEVER, "echo more >&2", PASSED],
					{},
				],
				[
					"said it never ran it and passed, and then more",
					[NEVER, PASSED, "echo more >&2"],
					{},
				],
				[
					"said it never ran another base's",
					[NEVER.replace("$1", "$(git rev-parse HEAD)"), PASSED],
					{},
				],
				[
					"said it ran another base's",
					[RAN.replace("$1", "$(git rev-parse HEAD)"), PASSED],
					{},
				],
				[
					"said neither, though the gate's own shell names the word for nothing",
					undefined,
					{ HARNESS_GATE_HELD: "nothing" },
				],
			])(
				"that it was not said, where the check %s",
				{
					timeout: 60_000,
				},
				async (_what, check, given) => {
					expect(await third(check, given)).toBe(
						"held against the base: not said",
					);
				},
			);
		});

		it.each([
			[
				"refused for what it changes",
				(on: Machine) =>
					changed(on, {
						[`${PKG}/lib/untidy.ts`]: "export   const untidy=1\n",
					}),
			],
			[
				"refused before it is read, as a commit nothing holds",
				() => Promise.resolve("1".repeat(40)),
			],
		])(
			"leaves none where the head is %s, taking away what earlier runs left",
			{ timeout: 60_000 },
			async (_, refused) => {
				const on = await judging();
				const sha = await refused(on);
				const out = folder(made, "out");
				// As a run that passed this very commit left them, beside
				// another commit's log and an answer a run was stopped
				// writing.
				for (const left of [
					"rc.txt",
					"rc.txt.4242",
					`gate-${sha.slice(0, 8)}.log`,
					"gate-0a1b2c3d.log",
				])
					writeFileSync(join(out, left), "rc=0\n");

				const answered = await answer(on, GATE(), sha, undefined, {
					HARNESS_GATE_OUT: out,
				});

				expect(answered.code, answered.said).toBe(1);
				expect(readdirSync(out), "what the folder holds").toEqual([]);
			},
		);

		it.each(["lent-check-gate.sh", "host-gate.sh"])(
			"writes none for %s asked alone, which judged less than the whole",
			{ timeout: 60_000 },
			async (gate) => {
				const on = await judging();
				const sha = await changed(on, TIDY);
				const out = folder(made, "out");
				const alone = join(scriptsReading(made, PKG), gate);

				const answered = await answer(on, alone, sha, undefined, {
					HARNESS_GATE_OUT: out,
					HARNESS_GATE_WHOLE: "",
				});

				expect(answered.code, answered.said).toBe(0);
				expect(readdirSync(out), "what the folder holds").toEqual([]);
				expect(answered.said).toContain(
					`host-gate: no pass is written for ${sha}, since it was asked alone`,
				);
			},
		);

		it("passes, saying it wrote none, where no folder is named", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const sha = await changed(on, TIDY);

			const answered = await answer(on, GATE(), sha);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(
				`host-gate: ${sha} passed, and no pass is written, since HARNESS_GATE_OUT names no folder for it`,
			);
		});

		it.each([
			[
				"can't be made, its path running through a file",
				(held: string) => {
					writeFileSync(join(held, "file"), "");
					return join(held, "file", "pass");
				},
			],
			[
				"holds an earlier answer that can't be taken out, being a folder with a file in it",
				(held: string) => {
					mkdirSync(join(held, "rc.txt"));
					writeFileSync(join(held, "rc.txt", "kept"), "");
					return held;
				},
			],
		])(
			"judges nothing for a folder that %s, naming it and the call that asks again",
			async (_, named) => {
				const on = await judging();
				const sha = await changed(on, TIDY);
				const out = named(folder(made, "out"));
				const gate = GATE();

				const answered = await answer(on, gate, sha, undefined, {
					HARNESS_GATE_OUT: out,
				});

				expect(answered.code, answered.said).toBe(1);
				expect(answered.said).toContain(
					`merge-gate: ${out}, the folder HARNESS_GATE_OUT names, can't be made ready for this run's pass`,
				);
				expect(answered.said).toContain(
					`ask again: HARNESS_GATE_OUT=FOLDER bash ${gate} ${sha}`,
				);
				expect(answered.said).not.toContain("Biome passes");
				expect(runs(on)).toBe(0);
			},
		);

		it("judges nothing for a folder named from where it was started", async () => {
			const on = await judging();
			const sha = await changed(on, TIDY);
			const gate = GATE();

			const answered = await answer(on, gate, sha, undefined, {
				HARNESS_GATE_OUT: "pass",
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				"merge-gate: HARNESS_GATE_OUT names pass, which is no whole path",
			);
			expect(answered.said).toContain(
				`ask again: HARNESS_GATE_OUT=FOLDER bash ${gate} ${sha}`,
			);
			expect(
				existsSync(join(on.checkout, PKG, "pass")),
				"a folder made where the gate stands, the package's folder",
			).toBe(false);
			expect(answered.said).not.toContain("Biome passes");
			expect(runs(on)).toBe(0);
		});

		it("hands none of its words to what a gate runs at the head, so its tests of the gates write no pass by accident", {
			timeout: 60_000,
		}, async () => {
			const on = await judging();
			const sha = await changed(on, {
				...TIDY,
				[`${PKG}/scripts/lent-check-run.sh`]:
					'echo "handed [$HARNESS_GATE_OUT] and [$HARNESS_GATE_WHOLE] and [$HARNESS_GATE_HELD]"\n',
			});
			const out = folder(made, "out");

			const answered = await answer(on, GATE(), sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_HELD: "nothing",
			});

			expect(answered.code, answered.said).toBe(0);
			expect(kept(on, sha, "lent-check")).toBe("handed [] and [] and []\n");
		});
	});
});
