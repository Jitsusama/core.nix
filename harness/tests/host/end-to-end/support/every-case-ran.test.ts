/**
 * The host gate's reporter, on the cases a run ended with: it names each
 * that skipped, with its note, and nothing that passed or failed, letting
 * by only a case whose meta names Linux as its own, on a Mac.
 */

import {
	afterEach,
	describe,
	expect,
	it,
	onTestFinished,
	type TestContext,
	vi,
} from "vitest";
import type { TestModule } from "vitest/node";
import { runEnded, saidTwice, skipsIn, twiceIn } from "./every-case-ran.mts";
import { leftAfter, leftBy, type Running, runFolders } from "./left-behind.ts";
import { onlyOnBody, onlyOnNote } from "./only-on.mts";

/** A case as a file ended it: its name, its state, and its note and meta if any. */
interface Case {
	readonly name: string;
	readonly state: string;
	readonly note?: string;
	readonly onlyOn?: string;
	/** Whether it failed once and passed when asked again. */
	readonly twice?: boolean;
	/** What each failed asking of it threw, as vitest keeps them. */
	readonly errors?: readonly { readonly message?: string }[];
}

/** A file whose cases ended as given. */
function file(moduleId: string, cases: readonly Case[]) {
	return {
		moduleId,
		children: {
			*allTests() {
				for (const { name, state, note, onlyOn, twice, errors } of cases)
					yield {
						fullName: name,
						result: () => ({
							state,
							...(note === undefined ? {} : { note }),
							...(errors === undefined ? {} : { errors }),
						}),
						meta: () => (onlyOn === undefined ? {} : { onlyOn }),
						// vitest says nothing of a case that never ran.
						diagnostic: () =>
							state === "skipped" ? undefined : { flaky: twice === true },
					};
			},
		},
	};
}

/** A case only `platform` runs, as it ended skipped on another. */
function onlyOn(name: string, platform: NodeJS.Platform): Case {
	return {
		name,
		state: "skipped",
		note: onlyOnNote(platform, "it reads /proc"),
		onlyOn: platform,
	};
}

describe("skipsIn", () => {
	it("names each skipped case with its file and its note", () => {
		expect(
			skipsIn([
				file("engine.test.ts", [
					{ name: "opens", state: "passed" },
					{ name: "resumes", state: "skipped", note: "No pi built" },
				]),
				file("screens.test.ts", [{ name: "hands off", state: "skipped" }]),
			]).refused,
		).toEqual([
			"engine.test.ts: resumes: No pi built",
			"screens.test.ts: hands off: skipped, saying nothing of why",
		]);
	});

	it("names a file from the root it is given", () => {
		expect(
			skipsIn(
				[
					file("/repo/tests/host/parity/parity.test.ts", [
						{ name: "tool", state: "skipped", note: "No pi built" },
					]),
				],
				"/repo",
			).refused,
		).toEqual(["tests/host/parity/parity.test.ts: tool: No pi built"]);
	});

	it("finds nothing when every case ran", () => {
		expect(
			skipsIn([
				file("parity.test.ts", [
					{ name: "tool", state: "passed" },
					{ name: "abort", state: "failed" },
				]),
			]),
		).toEqual({ refused: [], elsewhere: [] });
	});

	it("lets by a case only Linux runs on a Mac, and refuses it on Linux itself", () => {
		const ran = [file("engine.test.ts", [onlyOn("holds a log", "linux")])];
		const line = `engine.test.ts: holds a log: ${onlyOnNote("linux", "it reads /proc")}`;
		expect(skipsIn(ran, "", "darwin"), "on the Mac").toEqual({
			refused: [],
			elsewhere: [line],
		});
		expect(skipsIn(ran, "", "linux"), "on Linux itself").toEqual({
			refused: [line],
			elsewhere: [],
		});
	});

	it("refuses on Linux a case only another platform runs, since every case must run there", () => {
		const mac = [file("engine.test.ts", [onlyOn("holds a log", "darwin")])];
		expect(skipsIn(mac, "", "linux"), "a Mac's case").toEqual({
			refused: [
				`engine.test.ts: holds a log: ${onlyOnNote("darwin", "it reads /proc")}`,
			],
			elsewhere: [],
		});
		const windows = [file("engine.test.ts", [onlyOn("holds a log", "win32")])];
		expect(skipsIn(windows, "", "linux").elsewhere, "Windows's").toEqual([]);
	});

	it("lets by on a Mac only a case Linux runs, not another platform's", () => {
		const windows = [file("engine.test.ts", [onlyOn("holds a log", "win32")])];
		expect(skipsIn(windows, "", "darwin")).toEqual({
			refused: [
				`engine.test.ts: holds a log: ${onlyOnNote("win32", "it reads /proc")}`,
			],
			elsewhere: [],
		});
	});

	it("refuses a note naming another platform when the meta names none", () => {
		const note = onlyOnNote("linux", "it reads /proc");
		const ran = [
			file("engine.test.ts", [{ name: "resumes", state: "skipped", note }]),
		];
		expect(skipsIn(ran, "", "darwin")).toEqual({
			refused: [`engine.test.ts: resumes: ${note}`],
			elsewhere: [],
		});
	});

	it("refuses a meta naming a platform Node doesn't know", () => {
		const note = "only on never: it can't run anywhere";
		const ran = [
			file("engine.test.ts", [
				{ name: "resumes", state: "skipped", note, onlyOn: "never" },
			]),
		];
		expect(skipsIn(ran, "", "linux")).toEqual({
			refused: [`engine.test.ts: resumes: ${note}`],
			elsewhere: [],
		});
	});
});

// 12 December 2026: one timing case of 248 failed off its head and the
// whole gate ran again, 25 minutes, with three heads standing behind it.
describe("twiceIn", () => {
	it("names each case that passed only when asked again, from the root", () => {
		expect(
			twiceIn(
				[
					file("/repo/tests/host/end-to-end/early-attach.test.ts", [
						{ name: "answers once the screen exists", state: "passed" },
						{ name: "draws a window", state: "passed", twice: true },
					]),
					file("/repo/tests/host/engine/engine.test.ts", [
						{ name: "opens", state: "passed", twice: true },
					]),
				],
				"/repo",
			),
		).toEqual([
			"tests/host/end-to-end/early-attach.test.ts: draws a window",
			"tests/host/engine/engine.test.ts: opens",
		]);
	});

	// A second asking that passes must not take the first's reason with
	// it: on 12 December nobody could say what the failed asking saw.
	it("says after each name how its first asking failed, on one line", () => {
		expect(
			twiceIn([
				file("early-attach.test.ts", [
					{
						name: "draws a window",
						state: "passed",
						twice: true,
						errors: [
							{
								message:
									"the attach ended while the start was held: expected 'with a window' to be undefined\n- Expected\n+ Received",
							},
							{ message: "a later one" },
						],
					},
				]),
			]),
		).toEqual([
			"early-attach.test.ts: draws a window (first: the attach ended while the start was held: expected 'with a window' to be undefined)",
		]);
	});

	it("cuts a long first failure, and says nothing of one vitest kept no words of", () => {
		const long = "x".repeat(400);
		expect(
			twiceIn([
				file("engine.test.ts", [
					{
						name: "opens",
						state: "passed",
						twice: true,
						errors: [{ message: long }],
					},
					{ name: "aborts", state: "passed", twice: true, errors: [{}] },
					{ name: "resumes", state: "passed", twice: true, errors: [] },
				]),
			]),
		).toEqual([
			`engine.test.ts: opens (first: ${"x".repeat(160)}...)`,
			"engine.test.ts: aborts",
			"engine.test.ts: resumes",
		]);
	});

	it("names none where each case passed at its first asking, failed or skipped", () => {
		expect(
			twiceIn([
				file("engine.test.ts", [
					{ name: "opens", state: "passed" },
					{ name: "aborts", state: "failed" },
					{ name: "resumes", state: "skipped", note: "No pi built" },
				]),
			]),
		).toEqual([]);
	});
});

describe("the reporter", () => {
	const exitCode = process.exitCode;
	afterEach(() => {
		process.exitCode = exitCode;
		vi.restoreAllMocks();
	});

	/**
	 * The exit code and what it said, after a run on `platform` that ended
	 * with `ran` and left `left` running.
	 */
	async function report(
		ran: readonly ReturnType<typeof file>[],
		platform: NodeJS.Platform,
		left: readonly Running[] | Error = [],
	) {
		const said: string[] = [];
		const real = Object.getOwnPropertyDescriptor(process, "platform");
		Object.defineProperty(process, "platform", { value: platform });
		onTestFinished(() => {
			if (real) Object.defineProperty(process, "platform", real);
		});
		vi.spyOn(console, "info").mockImplementation((line: string) =>
			said.push(line),
		);
		vi.spyOn(console, "error").mockImplementation((line: string) =>
			said.push(line),
		);
		process.exitCode = 0;
		await runEnded(ran as unknown as readonly TestModule[], async () => {
			if (left instanceof Error) throw left;
			return left;
		});
		return { exitCode: process.exitCode, said: said.join("\n") };
	}

	it("fails a run it could not look over for what it left, saying why", async () => {
		const { exitCode, said } = await report(
			[file("fleet-carry.test.ts", [{ name: "E22", state: "passed" }])],
			"linux",
			new Error("its setup names no folder of its own here"),
		);
		expect(exitCode).toBe(1);
		expect(said).toBe(
			"pnpm test:host could not look for what it left running: its setup names no folder of its own here",
		);
	});

	it("fails a run that left a process of its own running, naming it", async () => {
		const { exitCode, said } = await report(
			[file("fleet-carry.test.ts", [{ name: "E22", state: "passed" }])],
			"linux",
			[
				{
					pid: 4242,
					parent: 1,
					command:
						"node scripts/host-take-up.ts --session 01a2 --to background",
					environ: ["HOME=/tmp/vs-abc123/e-9zl/h"],
				},
			],
		);
		expect(exitCode).toBe(1);
		expect(said).toBe(
			"pnpm test:host left 1 process(es) of its own running, each still there once every case had ended:\n" +
				"  4242 (parent 1, HOME=/tmp/vs-abc123/e-9zl/h): node scripts/host-take-up.ts --session 01a2 --to background",
		);
	});

	it("fails a run any case skipped in, naming it", async () => {
		const { exitCode, said } = await report(
			[
				file("engine.test.ts", [
					{ name: "resumes", state: "skipped", note: "No pi built" },
				]),
			],
			"linux",
		);
		expect(exitCode).toBe(1);
		expect(said).toContain("engine.test.ts: resumes: No pi built");
	});

	it("passes a run a case was asked twice in, and says which in one block", async () => {
		const { exitCode, said } = await report(
			[
				file("early-attach.test.ts", [
					{ name: "draws a window", state: "passed", twice: true },
					{ name: "answers", state: "passed" },
				]),
			],
			"linux",
		);
		expect(exitCode).toBe(0);
		expect(said).toBe(saidTwice(["early-attach.test.ts: draws a window"]));
		// The gate relays the block by these words (scripts/gate-here.sh).
		expect(said).toBe(
			"pnpm test:host asked 1 case(s) twice, each passing the second time:\n  early-attach.test.ts: draws a window",
		);
	});

	it("says what a first asking failed with whole, in a block before the names", async () => {
		const message =
			"Error: Timed out waiting for the reload onto three.\n\nThe host wrote:\nits open took 61.0 s\n";
		const { exitCode, said } = await report(
			[
				file("reload.test.ts", [
					{
						name: "reloads",
						state: "passed",
						twice: true,
						errors: [{ message }],
					},
					{ name: "opens", state: "failed", errors: [{ message: "no" }] },
				]),
			],
			"linux",
		);
		expect(exitCode).toBe(0);
		// The gate's run cuts the first block out by its first line and the
		// indent under it (scripts/hgate-run.sh), a failure's blank line too.
		expect(said).toBe(
			[
				"pnpm test:host kept what 1 first asking(s) failed with, whole:",
				"  reload.test.ts: reloads:",
				"    Error: Timed out waiting for the reload onto three.",
				"    ",
				"    The host wrote:",
				"    its open took 61.0 s",
				"pnpm test:host asked 1 case(s) twice, each passing the second time:",
				"  reload.test.ts: reloads (first: Error: Timed out waiting for the reload onto three.)",
			].join("\n"),
		);
	});

	it("says nothing of asking twice where no case was", async () => {
		const { said } = await report(
			[file("engine.test.ts", [{ name: "opens", state: "passed" }])],
			"linux",
		);
		expect(said).toBe("");
	});

	it("passes a Mac's run whose only skips are Linux's, naming them", async () => {
		const { exitCode, said } = await report(
			[file("held-logs.test.ts", [onlyOn("holds a log once", "linux")])],
			"darwin",
		);
		expect(exitCode).toBe(0);
		expect(said).toContain("let by 1 only Linux runs");
		expect(said).toContain("held-logs.test.ts: holds a log once");
	});

	it("fails a Linux run whose cases skipped as only a Mac's or a made-up platform's, naming each", async () => {
		const made = "only on never: it can't run anywhere";
		const { exitCode, said } = await report(
			[
				file("held-logs.test.ts", [
					onlyOn("holds a log once", "darwin"),
					{ name: "resumes", state: "skipped", note: made, onlyOn: "never" },
				]),
			],
			"linux",
		);
		expect(exitCode).toBe(1);
		expect(said).not.toContain("let by");
		expect(said).toContain(
			`2 skipped:\n  held-logs.test.ts: holds a log once: ${onlyOnNote("darwin", "it reads /proc")}\n  held-logs.test.ts: resumes: ${made}`,
		);
	});

	it("fails a run that let one skip by and refused another, naming each", async () => {
		const { exitCode, said } = await report(
			[
				file("engine.test.ts", [
					onlyOn("holds a log once", "linux"),
					{ name: "resumes", state: "skipped", note: "No pi built" },
				]),
			],
			"darwin",
		);
		expect(exitCode).toBe(1);
		expect(said).toContain("let by 1 only Linux runs");
		expect(said).toContain(
			"1 skipped:\n  engine.test.ts: resumes: No pi built",
		);
	});
});

describe("what a run left running", () => {
	const folders = ["/tmp/q/vitest-run-Ab12Cd", "/tmp/vs-abc123"];
	const one = (pid: number, parent: number, ...environ: string[]): Running => ({
		pid,
		parent,
		command: `program ${pid}`,
		environ,
	});

	it("refuses to look with no folder of the run's named, where processes show", async () => {
		await expect(
			leftAfter([], 900, () => [one(900, 1, "HOME=/root")]),
		).rejects.toThrow("its setup names no folder of its own here");
		await expect(
			leftAfter([], 900, () => []),
			"no /proc, as on a Mac",
		).resolves.toEqual([]);
	});

	it("names each process whose environment names a folder of the run's, whatever started it", () => {
		const left = leftBy(
			[
				one(1, 0, "HOME=/root"),
				one(50, 1, "PATH=/bin", "HOME=/tmp/vs-abc123/e-9zl/h"),
				one(51, 50, "TMPDIR=/tmp/q/vitest-run-Ab12Cd"),
			],
			folders,
			900,
		);
		expect(left.map((each) => each.pid)).toEqual([50, 51]);
	});

	it("leaves out the runner, what it started that still hangs from it, and strangers", () => {
		const left = leftBy(
			[
				one(900, 1, "TMPDIR=/tmp/q"),
				one(901, 900, "TMPDIR=/tmp/q/vitest-run-Ab12Cd"),
				one(902, 901, "HOME=/tmp/vs-abc123/e-9zl/h"),
				// Another run's folders, one named as this run's begins.
				one(60, 1, "TMPDIR=/tmp/q/vitest-run-Ab12Cd9", "HOME=/tmp/vs-zzz999/h"),
			],
			folders,
			900,
		);
		expect(left).toEqual([]);
	});

	it("takes as the run's only folders named as its setup names them", () => {
		expect(runFolders(["/tmp", undefined, ...folders, "/tmp/vs-"])).toEqual(
			folders,
		);
	});
});

describe("how often the process lane asks a failed case again", () => {
	/** The lane's `retry`, read from the config afresh with the variables as given. */
	async function retries(given: { asksTwice?: string; required?: string }) {
		vi.stubEnv("PI_HOST_ASKS_TWICE", given.asksTwice);
		vi.stubEnv("PI_HOST_REQUIRED", given.required);
		vi.resetModules();
		onTestFinished(() => {
			vi.unstubAllEnvs();
			vi.resetModules();
		});
		const { default: config } = await import("../../../../vitest.config.ts");
		for (const project of config.test?.projects ?? []) {
			if (typeof project !== "object" || !("test" in project)) continue;
			if (project.test?.name === "process") return project.test.retry;
		}
		return undefined;
	}

	it("is once more where a room's gate asks for it", async () => {
		expect(await retries({ asksTwice: "1", required: "1" })).toBe(1);
	});

	// A runtime's proof, a lent builder's run and a keeper's kept pass
	// all set the second variable, and none says which case it asked
	// twice, so none asks twice.
	it("is never where the host's cases must run but nothing asked for it", async () => {
		expect(await retries({ required: "1" })).toBe(0);
	});

	it("is never in an ordinary run", async () => {
		expect(await retries({})).toBe(0);
	});

	it("is never for any word but the gate's", async () => {
		expect(await retries({ asksTwice: "0", required: "1" })).toBe(0);
		expect(await retries({ asksTwice: "yes" })).toBe(0);
	});
});

describe("a case only one platform runs", () => {
	/** What vitest's skip throws to end a case, as the fake's does. */
	class Skipped extends Error {}

	/** What a body did when run: whether `fn` ran, the note it skipped with, and its meta. */
	function ran(body: ReturnType<typeof onlyOnBody>) {
		const meta: Record<string, unknown> = {};
		let skipped: string | undefined;
		const context = {
			task: { meta },
			// vitest's skip throws, so nothing after it in the body runs.
			skip: (note?: string) => {
				skipped = note;
				throw new Skipped(note);
			},
		};
		try {
			body(context as unknown as TestContext);
		} catch (error) {
			if (!(error instanceof Skipped)) throw error;
		}
		return { skipped, meta };
	}

	it("runs its own body on its platform", () => {
		const fn = vi.fn();
		ran(onlyOnBody("linux", "it reads /proc", fn, "linux"));
		expect(fn).toHaveBeenCalledOnce();
	});

	it("skips elsewhere, naming its platform in its note and its meta", () => {
		const fn = vi.fn();
		const { skipped, meta } = ran(
			onlyOnBody("linux", "it reads /proc", fn, "darwin"),
		);
		expect(fn).not.toHaveBeenCalled();
		expect(skipped).toBe("only on linux: it reads /proc");
		expect(meta).toEqual({ onlyOn: "linux", skippedOn: "darwin" });
	});
});
