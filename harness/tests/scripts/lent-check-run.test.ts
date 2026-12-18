/**
 * lent-check-run.sh's judging as a lent builder runs it: bash running the
 * script as it stands, in a clone holding two commits, the base and a
 * change, with a stand-in pnpm (lent-check-run-pnpm.sh) whose vitest
 * fails what each case's scenario names for each run. A test file that
 * fails runs again, then at the base, then alone at both, twice, and a
 * run with errors outside any test runs again the files they came from,
 * or every test where vitest names none; nothing drove
 * that flow before (1OGSE7's councils on #2718, F, and #2728, E).
 */

import { execFile } from "node:child_process";
import {
	chmodSync,
	copyFileSync,
	existsSync,
	mkdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { isRecord } from "../../lib/internal/record.ts";
import {
	bareOrigin,
	cloneAt,
	folder,
	removeAll,
} from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when one of
// them changes alone; the clone runs copies of them.
import "../../scripts/lent-check-failed.ts";
import "../../scripts/lent-check-left.ts";
import "../../scripts/lent-check-run.sh";
import "./lent-check-run-pnpm.sh";

const run = promisify(execFile);
const ROOT = join(import.meta.dirname, "..", "..");
const STAND_IN = join(import.meta.dirname, "lent-check-run-pnpm.sh");
/** What the run script reads, copied into the clone at its base. */
const COPIED = [
	"scripts/lent-check-run.sh",
	"scripts/lent-check-failed.ts",
	"scripts/lent-check-left.ts",
	"lib/internal/record.ts",
];
/** A package.json whose test:host names two folders of tests. */
const HOSTS_TWO = JSON.stringify({
	scripts: {
		"test:host":
			"PI_HOST_REQUIRED=1 vitest run --project process tests/host/whole tests/host/soak",
	},
});
/** The cores the clone's stand-in `nproc` says the machine has. */
const CORES = 12;
/** A case that fails, as a scenario names it. */
const FAILS = "tests/a.test.ts|a case|expected 1 to be 2\n";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/**
 * A clone at a change on its base, which holds `packageJson`, and a
 * stand-in pnpm and nproc before all else.
 */
async function repository(packageJson = HOSTS_TWO) {
	const origin = await bareOrigin(made);
	const checkout = await cloneAt(origin, join(folder(made, "clone"), "h"));
	for (const file of COPIED) {
		mkdirSync(dirname(join(checkout, file)), { recursive: true });
		copyFileSync(join(ROOT, file), join(checkout, file));
	}
	writeFileSync(join(checkout, "package.json"), packageJson);
	await git(checkout, "add", "package.json", ...COPIED);
	await git(checkout, "commit", "-q", "-m", "base");
	const base = await git(checkout, "rev-parse", "HEAD");
	writeFileSync(join(checkout, "change.txt"), "change\n");
	await git(checkout, "add", "change.txt");
	await git(checkout, "commit", "-q", "-m", "change");
	const bin = folder(made, "bin");
	writeFileSync(
		join(bin, "pnpm"),
		`#!/usr/bin/env bash\nexec bash ${STAND_IN} "$@"\n`,
	);
	chmodSync(join(bin, "pnpm"), 0o755);
	writeFileSync(join(bin, "nproc"), `#!/usr/bin/env bash\necho ${CORES}\n`);
	chmodSync(join(bin, "nproc"), 0o755);
	return { checkout, base, bin, scenario: folder(made, "scenario") };
}

/**
 * What the run script answers where each run `stages` names fails what
 * its text says: its exit, what it said, and the stages that ran.
 */
async function judged(
	stages: Record<string, string>,
	given: NodeJS.ProcessEnv = {},
	packageJson = HOSTS_TWO,
): Promise<{
	code: number;
	said: string;
	ran: string[];
	asked: (stage: string) => string;
	workers: (stage: string) => string;
	unitWorkers: (stage: string) => string;
	commands: string[];
	listed: string[];
}> {
	const on = await repository(packageJson);
	for (const [stage, text] of Object.entries(stages))
		writeFileSync(join(on.scenario, stage), text);
	const env: NodeJS.ProcessEnv = {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		LENT_CHECK_INSIDE: "1",
		SCEN: on.scenario,
		GIT_CONFIG_GLOBAL: "/dev/null",
		GIT_CONFIG_NOSYSTEM: "1",
		...given,
	};
	let code = 0;
	let said: string;
	try {
		const { stdout, stderr } = await run(
			"bash",
			["scripts/lent-check-run.sh", on.base],
			{ cwd: on.checkout, env },
		);
		said = stdout + stderr;
	} catch (error) {
		if (!isRecord(error)) throw error;
		code = typeof error.code === "number" ? error.code : -1;
		said = `${String(error.stdout ?? "")}${String(error.stderr ?? "")}`;
	}
	const lines = (file: string): string[] =>
		existsSync(join(on.scenario, file))
			? readFileSync(join(on.scenario, file), "utf8")
					.split("\n")
					.filter(Boolean)
			: [];
	const ran = lines("log");
	const asked = (stage: string) =>
		readFileSync(join(on.scenario, `asked-${stage}`), "utf8").trim();
	const workers = (stage: string) =>
		readFileSync(join(on.scenario, `workers-${stage}`), "utf8").trim();
	const unitWorkers = (stage: string) =>
		readFileSync(join(on.scenario, `unit-workers-${stage}`), "utf8").trim();
	return {
		code,
		said,
		ran,
		asked,
		workers,
		unitWorkers,
		commands: lines("commands"),
		listed: lines("listed-asked"),
	};
}

/**
 * The runs of a check that fails what fails alone at the head twice
 * and not at the base, in their order.
 */
const ALONE_TWICE = [
	"head",
	"head-again",
	"base",
	"head-alone",
	"base-alone",
	"head-alone-again",
	"base-alone",
];

describe("lent-check-run.sh", () => {
	it("passes where nothing fails, running the changed tests and the package rules once", async () => {
		const answered = await judged({});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual(["head", "package"]);
		expect(answered.said).toContain("lent-check-run: passed");
	});

	it("passes a file that fails once and passes when it runs again", async () => {
		const answered = await judged({ head: FAILS });

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual(["head", "head-again", "package"]);
	});

	it("passes a failure the base shares", async () => {
		const answered = await judged({
			head: FAILS,
			"head-again": FAILS,
			base: FAILS,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual(["head", "head-again", "base", "package"]);
		expect(answered.said).toContain("nothing fails here that passes at");
	});

	it("fails what fails alone at the head twice and not at the base", async () => {
		const answered = await judged({
			head: FAILS,
			"head-again": FAILS,
			"head-alone": FAILS,
			"head-alone-again": FAILS,
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.ran).toEqual(ALONE_TWICE);
		expect(answered.said).toContain("tests/a.test.ts > a case");
		expect(answered.said).toContain("those fail here alone, twice");
	});

	it("passes what fails alone at the head only once", async () => {
		const answered = await judged({
			head: FAILS,
			"head-again": FAILS,
			"head-alone": FAILS,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toContain("head-alone-again");
	});

	it("runs again alone only the files errors outside any test came from, and passes when none come again", async () => {
		const answered = await judged({
			"head.errors": "2\n",
			"head.from": "tests/b.test.ts\ntests/b.test.ts\n",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual(["head", "head-errors", "package"]);
		expect(answered.said).toContain(
			"2 errors came outside any test, from 1 test files, which run again alone",
		);
		expect(answered.asked("head-errors")).toMatch(
			/--no-file-parallelism tests\/b\.test\.ts$/,
		);
	});

	it("runs every test again after errors outside any test that vitest names no file for", async () => {
		const answered = await judged({
			"head.errors": "2\n",
			"head.from": "tests/b.test.ts\n?\n",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual(["head", "head-errors", "package"]);
		expect(answered.said).toContain(
			"from no file vitest names, so every test runs again",
		);
		expect(answered.asked("head-errors")).toMatch(/--changed [0-9a-f]{40}$/);
	});

	it("fails errors outside any test that come again, beside a file that only lost a race", async () => {
		const answered = await judged({
			head: FAILS,
			"head.errors": "1\n",
			"head-errors.errors": "1\n",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.ran).toEqual([
			"head",
			"head-again",
			"head-errors",
			"base-errors",
		]);
		expect(answered.said).toContain("1 errors came outside any test again");
		expect(answered.said).toContain("raises none of them");
	});

	// 5 December: a shell that set PI_HOST_WORKERS had vitest refuse to
	// run its two lanes together, at the head and the base alike, and five
	// gate runs read that as errors the base shares.
	it("fails a vitest that failed before it ran any test, whatever the base does", async () => {
		const answered = await judged({
			"head.none": "",
			"head.errors": "1\n",
			"head-errors.none": "",
			"head-errors.errors": "1\n",
			"base-errors.errors": "1\n",
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.ran, "judged at once, never beside the base").toEqual([
			"head",
		]);
		expect(answered.said).toContain(
			"vitest failed before it ran any test, so nothing was checked",
		);
	});

	// Until 9 December every run went without the count, so a change that
	// reached every test ran the process lane a file at a time: about 52
	// minutes, against under 12 for the two lanes run apart.
	it("gives each judging's first run a process file for each two cores to run at once", async () => {
		const answered = await judged({});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.workers("head")).toBe(String(CORES / 2));
		expect(answered.workers("package")).toBe(String(CORES / 2));
		expect(answered.said).toContain(
			`lent-check-run: a first run's process files run ${CORES / 2} at once, one for each two of ${CORES} cores, which vitest.config.ts caps`,
		);
	});

	it("gives them the count its shell names instead, where it names one", async () => {
		const answered = await judged({}, { PI_HOST_WORKERS: "3" });

		expect(answered.code, answered.said).toBe(0);
		expect(answered.workers("head")).toBe("3");
		expect(answered.workers("package")).toBe("3");
		expect(answered.said).toContain(
			"lent-check-run: a first run's process files run 3 at once, as its shell names, which vitest.config.ts caps",
		);
	});

	// Spliced into the words that start vitest, a count of two words
	// would have `env` run the second in vitest's place.
	it("counts the cores instead where its shell names what is no count", async () => {
		const counts: string[] = [];
		for (const named of ["2 true", "0", "many", "-4", ""]) {
			const answered = await judged({}, { PI_HOST_WORKERS: named });
			expect(answered.code, answered.said).toBe(0);
			counts.push(answered.workers("head"));
		}

		expect(counts).toEqual(new Array(5).fill(String(CORES / 2)));
	});

	// What failed is judged as it always ran, the process lane a file at
	// a time, and the base's own config may not let the two lanes run
	// together with a count at all.
	it("gives no count to a run of what failed, at the head or the base", async () => {
		const answered = await judged(
			{
				head: FAILS,
				"head-again": FAILS,
				"head-alone": FAILS,
				"head-alone-again": FAILS,
			},
			// A count of the script's own name, as a shell might hold.
			{ PI_HOST_WORKERS: "3", at_once: "9" },
		);

		expect(answered.code, answered.said).toBe(1);
		expect(
			["head", "head-again", "base", "head-alone", "base-alone"].map(
				answered.workers,
			),
		).toEqual(["3", "unset", "unset", "unset", "unset"]);
		expect(answered.workers("head-alone-again")).toBe("unset");
	});

	// Errors that come again are looked for at the base, which runs
	// without a count, so the head's run of them goes without one too:
	// errors that only a loaded lender raises would otherwise count
	// against the head alone.
	it("gives no count to every test run again after errors vitest names no file for, at the head or the base", async () => {
		const answered = await judged({
			"head.errors": "2\n",
			"head.from": "?\n",
			"head-errors.errors": "2\n",
			"base-errors.errors": "2\n",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.workers("head")).toBe(String(CORES / 2));
		expect(answered.workers("head-errors")).toBe("unset");
		expect(answered.workers("base-errors")).toBe("unset");
	});

	it("gives no count to the files errors came from, which run again alone", async () => {
		const answered = await judged({
			"head.errors": "2\n",
			"head.from": "tests/b.test.ts\n",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.workers("head-errors")).toBe("unset");
	});

	it("lets errors outside any test that the base raises as well count against neither", async () => {
		const answered = await judged({
			"head.errors": "1\n",
			"head.from": "tests/b.test.ts\n",
			"head-errors.errors": "1\n",
			"base-errors.errors": "3\n",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.ran).toEqual([
			"head",
			"head-errors",
			"base-errors",
			"package",
		]);
		expect(answered.said).toContain("raises errors outside any test as well");
		expect(
			answered.asked("base-errors"),
			"the base runs the same files",
		).toMatch(/--no-file-parallelism tests\/b\.test\.ts$/);
	});

	// A room's gate runs the check as two lanes at once, beside
	// test:host, each in a checkout of its own (scripts/gate-lanes.sh).
	describe("told a lane", () => {
		it("runs the whole check in turn where it is told none", async () => {
			const answered = await judged({});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.commands).toEqual([
				"install",
				"typecheck",
				"knip",
				"load-check",
			]);
			expect(answered.asked("head")).toMatch(
				/^--project unit --project process /,
			);
		});

		it("runs the unit tests the change reaches, and nothing else, as the unit lane", async () => {
			const answered = await judged({}, { LENT_CHECK_LANE: "unit" });

			expect(answered.code, answered.said).toBe(0);
			expect(answered.ran).toEqual(["head"]);
			expect(answered.commands).toEqual(["install"]);
			expect(answered.asked("head")).toMatch(
				/^--project unit --passWithNoTests /,
			);
			expect(answered.asked("head")).toMatch(/--changed [0-9a-f]{40}$/);
			expect(
				answered.workers("head"),
				"no process file is there to count",
			).toBe("unset");
			expect(answered.said).not.toContain("process files run");
		});

		it("runs everything but those unit tests as the rest", async () => {
			const answered = await judged(
				{},
				{ LENT_CHECK_LANE: "rest", PI_HOST_WORKERS: "4" },
			);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.ran).toEqual(["head", "package"]);
			expect(answered.commands).toEqual([
				"install",
				"typecheck",
				"knip",
				"load-check",
			]);
			expect(answered.asked("head")).toMatch(
				/^--project process --passWithNoTests /,
			);
			expect(
				answered.asked("package"),
				"the rules run in both lanes, as they always did",
			).toMatch(/^--project unit --project process /);
			expect(answered.workers("head")).toBe("4");
		});

		it.each(["unit", "rest"])(
			"ends the %s lane on the two lines a gate reads",
			async (lane) => {
				const answered = await judged({}, { LENT_CHECK_LANE: lane });

				expect(answered.code, answered.said).toBe(0);
				expect(answered.said.trimEnd().split("\n").slice(-2)).toEqual([
					expect.stringMatching(
						/^lent-check-run: nothing here was held against [0-9a-f]{40}, whose own checkout was never run$/,
					),
					"lent-check-run: passed",
				]);
			},
		);

		it("judges what fails in a lane as the whole check would, in that lane", async () => {
			const answered = await judged(
				{
					head: FAILS,
					"head-again": FAILS,
					"head-alone": FAILS,
					"head-alone-again": FAILS,
				},
				{ LENT_CHECK_LANE: "unit" },
			);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.ran).toEqual(ALONE_TWICE);
			expect(answered.asked("head-again")).toMatch(/^--project unit /);
			expect(answered.said).toContain("those fail here alone, twice");
		});

		// Every test of a lane runs again after errors no file is named
		// for, and those are the lane's own tests, at the head and the base.
		it("keeps to its lane where every test runs again", async () => {
			const answered = await judged(
				{
					"head.errors": "2\n",
					"head.from": "?\n",
					"head-errors.errors": "2\n",
					"base-errors.errors": "2\n",
				},
				{ LENT_CHECK_LANE: "rest" },
			);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head-errors")).toMatch(/^--project process /);
			expect(answered.asked("base-errors")).toMatch(/^--project process /);
		});

		it("runs the unit lane's first run as many files at once as its gate names", async () => {
			const answered = await judged(
				{},
				{ LENT_CHECK_LANE: "unit", PI_UNIT_WORKERS: "12" },
			);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.unitWorkers("head")).toBe("12");
			expect(answered.said).toContain(
				"lent-check-run: a first run's unit files run 12 at once, as its gate names, which vitest.config.ts holds to the cores",
			);
		});

		// What failed is judged beside a run at the base, which would
		// differ from one given a count in more than the commit.
		it("gives the count to no run past the lane's first", async () => {
			const answered = await judged(
				{
					head: FAILS,
					"head-again": FAILS,
					"head-alone": FAILS,
					"head-alone-again": FAILS,
				},
				{ LENT_CHECK_LANE: "unit", PI_UNIT_WORKERS: "12" },
			);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.unitWorkers("head")).toBe("12");
			for (const stage of ["head-again", "base", "head-alone", "base-alone"])
				expect(answered.unitWorkers(stage), stage).toBe("unset");
		});

		it.each([
			["the rest", { LENT_CHECK_LANE: "rest", PI_UNIT_WORKERS: "12" }],
			["a check told no lane", { PI_UNIT_WORKERS: "12" }],
			[
				"a unit lane named no whole number",
				{ LENT_CHECK_LANE: "unit", PI_UNIT_WORKERS: "12 --run" },
			],
		])(
			"gives %s no count of unit files, whatever its shell names",
			async (_, given) => {
				const answered = await judged({}, given);

				expect(answered.code, answered.said).toBe(0);
				expect(answered.unitWorkers("head")).toBe("unset");
				expect(answered.said).not.toContain("unit files run");
			},
		);

		it("refuses a lane it doesn't know, checking nothing", async () => {
			const on = await repository();
			const ended = await run("bash", ["scripts/lent-check-run.sh", on.base], {
				cwd: on.checkout,
				env: {
					PATH: `${on.bin}:${process.env.PATH ?? ""}`,
					LENT_CHECK_INSIDE: "1",
					LENT_CHECK_LANE: "browser",
					SCEN: on.scenario,
				},
			}).then(
				() => ({ code: 0, stderr: "" }),
				(error: unknown) =>
					isRecord(error)
						? { code: error.code, stderr: String(error.stderr ?? "") }
						: { code: -1, stderr: "" },
			);

			expect(ended.code).toBe(2);
			expect(ended.stderr).toContain(
				"LENT_CHECK_LANE is 'browser', which is neither unit nor rest nor nothing, so nothing was checked",
			);
			expect(
				existsSync(join(on.scenario, "commands")),
				"a check told a lane it doesn't know ran a command all the same",
			).toBe(false);
		});
	});

	// A room's gate tells the rest lane where test:host runs beside it
	// on a runtime: the host's whole suites then ran twice at once, in
	// the rest lane's process files and in test:host, 1,904 s of one
	// gate's rest on 18 December for 652 s of test:host.
	describe("told, as the rest lane, that test:host runs beside it", () => {
		const REST = { LENT_CHECK_LANE: "rest", LENT_CHECK_HOSTED: "1" };
		const LEFT = "--exclude tests/host/whole/** --exclude tests/host/soak/**";
		/** What vitest lists the change as reaching: two files of test:host's. */
		const listed =
			"[process] tests/host/whole/a.test.ts\n" +
			"[process] tests/host/soak/deep/b.test.ts\n" +
			"[process] tests/host/service/c.test.ts\n" +
			"[process] tests/host/whole-other/d.test.ts\n";

		it("leaves the folders test:host names out of its first run, and says how many files the change reaches there", async () => {
			const answered = await judged({ listed }, REST);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head")).toMatch(
				new RegExp(`--changed [0-9a-f]{40} ${LEFT.replaceAll("*", "\\*")}$`),
			);
			expect(answered.said).toContain(
				"lent-check-run: 2 process files this change reaches are left to test:host, which its gate runs beside this lane: tests/host/whole/** tests/host/soak/**",
			);
			expect(answered.listed).toEqual([
				expect.stringMatching(
					/^--project process --filesOnly --changed [0-9a-f]{40}$/,
				),
			]);
		});

		it("runs the rules whole all the same", async () => {
			const answered = await judged({ listed }, REST);

			expect(answered.ran).toEqual(["head", "package"]);
			expect(answered.asked("package")).not.toContain("--exclude");
		});

		it("leaves them out of a run of every test again, after errors outside any test", async () => {
			const answered = await judged({ listed, "head.errors": "1\n" }, REST);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head-errors")).toContain(LEFT);
		});

		it("says the count is unread where vitest can't list what the change reaches", async () => {
			const answered = await judged({ "listed.fails": "" }, REST);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head")).toContain(LEFT);
			expect(answered.said).toContain(
				"lent-check-run: an unread count of process files this change reaches are left to test:host",
			);
		});

		it("leaves nothing out, and says so, where package.json's test:host names no folder of tests", async () => {
			const answered = await judged(
				{ listed },
				REST,
				JSON.stringify({ scripts: { "test:host": "vitest run" } }),
			);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head")).not.toContain("--exclude");
			expect(answered.said).toContain(
				"lent-check-run: 0 process files this change reaches are left to test:host, which its gate runs beside this lane: none, since package.json's test:host names no folder of tests",
			);
		});

		it.each([
			["the rest lane told nothing", { LENT_CHECK_LANE: "rest" }],
			["the unit lane", { LENT_CHECK_LANE: "unit", LENT_CHECK_HOSTED: "1" }],
			["a check told no lane", { LENT_CHECK_HOSTED: "1" }],
		])("leaves nothing out as %s", async (_, given) => {
			const answered = await judged({ listed }, given);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.asked("head")).not.toContain("--exclude");
			expect(answered.said).not.toContain("left to test:host");
			expect(answered.listed, "it listed what it never left").toEqual([]);
		});
	});

	// A pass made against one main stands against a later one only where
	// the base excused nothing, so a passing run ends by saying whether
	// it ever ran the base's own checkout, on the line before its last.
	describe("says, as it passes, whether the base's own checkout was run", () => {
		/** The two lines a passing run ends on. */
		const ending = (said: string): string[] =>
			said.trimEnd().split("\n").slice(-2);

		it.each([
			["nothing fails", {}],
			["a file fails once and passes when it runs again", { head: FAILS }],
			[
				"errors outside any test don't come again",
				{ "head.errors": "2\n", "head.from": "tests/b.test.ts\n" },
			],
		])("that it never was, where %s", async (_what, stages) => {
			const answered = await judged(stages);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.ran.filter((stage) => stage.startsWith("base"))).toEqual(
				[],
			);
			expect(ending(answered.said)).toEqual([
				expect.stringMatching(
					/^lent-check-run: nothing here was held against [0-9a-f]{40}, whose own checkout was never run$/,
				),
				"lent-check-run: passed",
			]);
		});

		it.each([
			[
				"a failure the base shares",
				{ head: FAILS, "head-again": FAILS, base: FAILS },
			],
			[
				"a failure the base doesn't share, which fails alone here only once",
				{ head: FAILS, "head-again": FAILS, "head-alone": FAILS },
			],
			[
				"errors outside any test the base raises as well",
				{
					"head.errors": "1\n",
					"head.from": "tests/b.test.ts\n",
					"head-errors.errors": "1\n",
					"base-errors.errors": "3\n",
				},
			],
		])("that it was, for %s", async (_what, stages) => {
			const answered = await judged(stages);

			expect(answered.code, answered.said).toBe(0);
			expect(
				answered.ran.filter((stage) => stage.startsWith("base")).length,
				"runs at the base",
			).toBeGreaterThan(0);
			expect(ending(answered.said)).toEqual([
				expect.stringMatching(
					/^lent-check-run: what failed here was held against [0-9a-f]{40}, whose own checkout was run$/,
				),
				"lent-check-run: passed",
			]);
			expect(answered.said).not.toContain("was never run");
		});

		it("neither, where it fails", async () => {
			const answered = await judged({
				head: FAILS,
				"head-again": FAILS,
				"head-alone": FAILS,
				"head-alone-again": FAILS,
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).not.toContain("whose own checkout was");
		});
	});
});
