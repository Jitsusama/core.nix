/**
 * pi-sweep as its timer runs it: node running the script as it stands,
 * in a sealed environment of its own, sweeping once and saying so, or
 * listing the folders under the trees where it is asked to.
 */

import { execFile } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, it as everywhere, expect } from "vitest";
import {
	listsFirstProcess,
	seesEveryProcess,
} from "../../lib/core/work/busy-among.ts";
import { namesUnder } from "../support/firings-scratch.ts";

const run = promisify(execFile);
// The script fails before sweeping where it can't see every process, as
// in the agents' fence, on a Mac or under a /proc that hides others'
// processes, so its cases run only where it can.
const it = everywhere.skipIf(
	!(await seesEveryProcess()) || !(await listsFirstProcess()),
);
const SCRIPT = join(import.meta.dirname, "..", "..", "scripts", "pi-sweep.ts");
// Each case starts node afresh, which a loaded machine can keep past
// vitest's few seconds; the run's own clock is 20 s.
const CASE_MS = 30_000;

const made: string[] = [];
/** What the last run said in its unit's journal, which is its stderr. */
let journal = "";
afterEach(() => {
	for (const dir of made.splice(0))
		rmSync(dir, { recursive: true, force: true });
});

/** A home of its own, and the sweep's state folder in it, not yet made. */
function freshHome(): { home: string; work: string } {
	const home = mkdtempSync(join(tmpdir(), "pi-sweep-"));
	made.push(home);
	// Where the quests are by default, which a machine that runs pi has.
	mkdirSync(
		join(home, "data", "pi", "agentic-harness.pi", "quest-workflow", "quests"),
		{ recursive: true },
	);
	return {
		home,
		work: join(home, "state", "pi", "agentic-harness.pi", "work"),
	};
}

/**
 * Run the script once, as its timer would, in `home` alone, and give the
 * code it exited with. `providers` is its PI_SWEEP_PROVIDERS, when given,
 * and `more` what else its environment holds.
 */
async function sweepIn(
	home: string,
	timeout = 20_000,
	providers?: string,
	more: Record<string, string> = {},
): Promise<number> {
	try {
		const { stderr } = await run(
			process.execPath,
			["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", SCRIPT],
			{
				env: {
					PATH: process.env.PATH,
					HOME: home,
					TMPDIR: home,
					XDG_STATE_HOME: join(home, "state"),
					XDG_DATA_HOME: join(home, "data"),
					XDG_CONFIG_HOME: join(home, "config"),
					...(providers === undefined ? {} : { PI_SWEEP_PROVIDERS: providers }),
					...more,
				},
				timeout,
			},
		);
		journal = stderr;
		return 0;
	} catch (error) {
		journal = String((error as { stderr?: unknown }).stderr ?? "");
		const code = (error as { code?: unknown }).code;
		if (typeof code === "number") return code;
		throw error;
	}
}

/** The sweep log's lines, each as the object it was written from. */
function logLines(work: string): Record<string, unknown>[] {
	return readFileSync(join(work, "sweep.log"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line) as Record<string, unknown>);
}

it(
	"sweeps once on a machine that has never swept, standing the hosts' sweeps down",
	async () => {
		const { home, work } = freshHome();

		expect(await sweepIn(home), "the code it exited with").toBe(0);

		expect(
			JSON.parse(readFileSync(join(work, "sweep.lock.outside"), "utf8")),
			"the stamp that stands the hosts' sweeps down",
		).toEqual({ judged: ["git-worktree"] });
		expect(
			JSON.parse(readFileSync(join(work, "sweep.lock.sweeper"), "utf8")),
			"what it said of its start, which stands them down for a week",
		).toEqual({ loads: ["git-worktree"] });
		expect(logLines(work), "one line for its one sweep").toHaveLength(1);
		expect(
			existsSync(join(work, "sweep.lock")),
			"a lock left behind once it was done",
		).toBe(false);
	},
	CASE_MS,
);

it(
	"rests where a sweep has only just ended, as a host's does, and sweeps there when run by hand or when none of its own ended in two hours",
	async () => {
		const { home, work } = freshHome();
		mkdirSync(work, { recursive: true });
		writeFileSync(join(work, "sweep.lock.ended"), "");
		// A sweep of its own reached its end a moment ago.
		const own = join(work, "sweep.lock.outside");
		writeFileSync(own, JSON.stringify({ judged: ["git-worktree"] }));

		expect(await sweepIn(home), "the code a rested run exits with").toBe(0);
		expect(
			existsSync(join(work, "sweep.log")),
			"a line in the log for a sweep that rested",
		).toBe(false);

		await sweepIn(home, 20_000, undefined, { PI_SWEEP_BY_HAND: "1" });

		const lines = logLines(work);
		expect(lines, "one line for the sweep a person asked for").toHaveLength(1);

		// Another sweep's mark, fresh, and its own last sweep long ago:
		// a session that still sweeps must not keep it from sweeping.
		writeFileSync(join(work, "sweep.lock.ended"), "");
		const longAgo = Date.now() / 1000 - 2 * 60 * 60 - 1;
		utimesSync(own, longAgo, longAgo);
		await sweepIn(home);

		expect(
			logLines(work),
			"a second line, for the sweep it was owed",
		).toHaveLength(2);
		expect(lines[0], "a sweep that ran, rather than failed or rested").toEqual(
			expect.objectContaining({ taken: [], refused: [] }),
		);
	},
	CASE_MS,
);

// Run everywhere: the modules load before the script looks at the machine.
everywhere(
	"loads a provider module on this install, though its package installed a copy of its own",
	async () => {
		const { home, work } = freshHome();
		// A package as pnpm installs it: its module, and the copy of this
		// package it depends on, in TypeScript under node_modules, where node
		// strips no types. The module writes down what the import gave it.
		const installed = join(home, "package");
		const copy = join(installed, "node_modules", "agentic-harness.pi");
		mkdirSync(join(copy, "lib", "core", "exec"), { recursive: true });
		writeFileSync(
			join(copy, "package.json"),
			JSON.stringify({
				name: "agentic-harness.pi",
				exports: { "./core/exec": "./lib/core/exec/index.ts" },
			}),
		);
		writeFileSync(
			join(copy, "lib", "core", "exec", "index.ts"),
			'export const EXIT_TIMED_OUT: string = "the copy";\n',
		);
		const providers = join(installed, "providers.ts");
		writeFileSync(
			providers,
			'import { writeFileSync } from "node:fs";\n' +
				'import { EXIT_TIMED_OUT } from "agentic-harness.pi/core/exec";\n' +
				"writeFileSync(`${import.meta.dirname}/given`, typeof EXIT_TIMED_OUT);\n" +
				"export default () => [{\n" +
				'\tid: "world-dev-tree",\n' +
				"\tspecificity: 10,\n" +
				"\tappliesTo: () => false,\n" +
				'\tensure: async () => ({ path: "" }),\n' +
				"\trelease: async () => {},\n" +
				"\twhyKept: async () => undefined,\n" +
				"}];\n",
		);

		await sweepIn(home, undefined, providers);

		expect(
			logLines(work).filter((line) => "passedOver" in line),
			"the modules it passed over",
		).toEqual([]);
		expect(
			readFileSync(join(installed, "given"), "utf8"),
			"what the import gave: this install's exit code, a number",
		).toBe("number");
	},
	CASE_MS,
);

it(
	"leaves no stamp when its sweep fails, having said it starts here",
	async () => {
		const { home, work } = freshHome();
		mkdirSync(work, { recursive: true });
		// Where the trees' records go, as a file: the sweep can't list them.
		writeFileSync(join(work, "cut"), "");

		expect(await sweepIn(home), "the code it exited with").toBe(1);

		expect(logLines(work)[0]?.failed, "the line it logged").toContain(
			"ENOTDIR",
		);
		expect(
			existsSync(join(work, "sweep.lock.outside")),
			"a stamp of a whole run after a sweep that failed",
		).toBe(false);
		expect(
			existsSync(join(work, "sweep.lock.sweeper")),
			"what it said of its start",
		).toBe(true);
	},
	CASE_MS,
);

// Run wherever the processes can be seen or not, since it won't sweep
// anywhere: its git won't run. Not as root, which says no pain, since
// root's files in the count are ones the sessions couldn't use.
everywhere.skipIf(process.getuid?.() === 0)(
	"says its own pain when it won't sweep, with no program on its PATH",
	async () => {
		// Thinner than a system unit starts it: no XDG folder named, no
		// realm, nothing of a session's, and a PATH that holds nothing, so
		// a mark that came to need node, a script or a shell found by PATH
		// would say none.
		const home = mkdtempSync(join(tmpdir(), "pi-sweep-"));
		made.push(home);
		mkdirSync(join(home, "bin"));
		const thin = { PATH: join(home, "bin"), HOME: home };
		const pi = join(home, ".local", "state", "pi", "agentic-harness.pi");

		const ran = await run(
			process.execPath,
			["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", SCRIPT],
			{ env: thin, timeout: 20_000 },
		).catch((error: { code?: unknown }) => error);

		expect(ran, "how the run ended").toMatchObject({ code: 1 });
		expect(
			logLines(join(pi, "work")).map((line) => String(line.failed)),
			"its log, one line saying why it didn't sweep",
		).toEqual([expect.stringContaining("git won't run")]);
		const pains = join(pi, "own-pain", "pains.jsonl");
		expect(
			(existsSync(pains) ? readFileSync(pains, "utf8") : "")
				.split("\n")
				.filter((line) => line !== "")
				.map((line) => JSON.parse(line) as Record<string, unknown>),
			"the machine's count of its own pains",
		).toEqual([
			expect.objectContaining({
				kind: "failed",
				tool: "program:tree-sweep",
				words: "A sweep failed before its end",
				session: "program",
			}),
		]);
	},
	CASE_MS,
);

it("waits its turn behind another sweep rather than standing down", async () => {
	const { home, work } = freshHome();
	// A lock it can't take or read, as one another sweep is making, let
	// go a second in: the run looks again ten seconds after its first
	// try, as it would behind a host's sweep.
	const lock = join(work, "sweep.lock");
	mkdirSync(lock, { recursive: true });
	const letGo = setTimeout(
		() => rmSync(lock, { recursive: true, force: true }),
		1000,
	);

	try {
		expect(await sweepIn(home, 45_000), "the code it exited with").toBe(0);
	} finally {
		clearTimeout(letGo);
	}

	expect(
		logLines(work).map((line) => line.skipped),
		"what it logged as skipped",
	).not.toContain("another sweep is starting");
}, 60_000);

it(
	"says what the host engine's folders hold, and marks one it first sees unheld, removing none",
	async () => {
		const { home } = freshHome();
		const state = join(home, "state", "pi", "agentic-harness.pi");
		const folder = join(
			state,
			"host-engine",
			"work-attended",
			"a0000000-0000-4000-8000-000000000001",
		);
		mkdirSync(folder, { recursive: true });
		// Its key was sighted before, so this is no first sighting, whose
		// mark would be dated at the folder's last write.
		mkdirSync(join(state, "host-engine", "work-attended", ".unheld"));
		writeFileSync(join(folder, "durable.sqlite"), "x".repeat(2 * 1024 * 1024));
		const long = new Date(Date.now() - 90 * 24 * 60 * 60 * 1000);
		utimesSync(join(folder, "durable.sqlite"), long, long);
		utimesSync(folder, long, long);
		// The folder pi's logs lie under, with no log for it: its log is
		// gone, where no such folder would say only that none was read.
		mkdirSync(join(home, ".pi", "agent", "sessions"), { recursive: true });
		// A roster that holds nothing: the conversation reads unheld.
		mkdirSync(join(state, "host-rosters"), { recursive: true });
		writeFileSync(
			join(state, "host-rosters", "work-attended.json"),
			JSON.stringify({ v: 1, key: "work-attended", sessions: [] }),
		);

		expect(await sweepIn(home), "the code it exited with").toBe(0);

		expect(journal).toContain(
			"pi-sweep: host engine folders, counted: 1 (2 MiB); " +
				"held by a roster 0 (0 MiB); rosters unread 0 (0 MiB); " +
				"unheld and written within a day 0 (0 MiB); " +
				"unheld, a day quiet, log gone 1 (2 MiB); " +
				"unheld, a day quiet, log stands 0 (0 MiB); " +
				"of the unheld and a day quiet, 1 (2 MiB) are over seven days " +
				"quiet and 1 (2 MiB) of those over thirty; unread 0",
		);
		// Whatever the hour it runs at: a folder goes only once it was
		// seen unheld seven days, and it is first seen so now.
		expect(journal).toContain("pi-sweep: engine folders: ");
		// The pass over the strict sandbox's folders says its line too.
		expect(journal).toContain("pi-sweep: sandbox folders: ");
		expect(journal, "a pass that failed").not.toContain("the pass failed");
		expect(existsSync(folder), `${folder} still stands`).toBe(true);
		expect(
			existsSync(
				join(
					state,
					"host-engine",
					"work-attended",
					".unheld",
					"a0000000-0000-4000-8000-000000000001",
				),
			),
			"its mark",
		).toBe(true);
	},
	CASE_MS,
);

it(
	"says what each bounded pass last took, from its stamp",
	async () => {
		const { home } = freshHome();
		const state = join(home, "state", "pi", "agentic-harness.pi");
		const rounds = join(state, "review", "transcripts");
		mkdirSync(rounds, { recursive: true });
		const began = Date.UTC(2026, 11, 10, 13, 48, 40);
		const said = JSON.stringify({
			began,
			ended: began + 13_400,
			removed: 17,
			bytes: 3 * 1024 * 1024,
			full: true,
		});
		writeFileSync(join(rounds, ".runs-swept.json"), said);

		expect(await sweepIn(home), "the code it exited with").toBe(0);

		expect(journal).toContain(
			"pi-sweep: last bounded passes, as their stamps say: " +
				"review rounds: began 2026-12-10T13:48:40Z, ended 13 s on, " +
				"rounds removed 17, 3.0 MiB, stopped full; fleet runs: no stamp; " +
				"tool results: no stamp; page captures: no stamp; " +
				"compiled code: no stamp; " +
				"engine folders: no stamp",
		);
		expect(
			readFileSync(join(rounds, ".runs-swept.json"), "utf8"),
			"the stamp stands as it was",
		).toBe(said);
	},
	CASE_MS,
);

it(
	"counts no folder on a run that stood down for a quiet disk",
	async () => {
		const { home } = freshHome();
		const run = join(home, "run");
		mkdirSync(join(run, "integration"), { recursive: true });
		writeFileSync(join(run, "integration", "armed"), "switch 1 a case\n");

		const code = await sweepIn(home, 20_000, undefined, {
			XDG_RUNTIME_DIR: run,
		});

		expect(code, "the code it exited with").toBe(0);
		expect(journal).toContain("stood down for an armed switch");
		expect(journal).not.toContain("engine folders");
		expect(journal).not.toContain("last bounded passes");
		expect(journal).not.toContain("scratch folders");
	},
	CASE_MS,
);

it(
	"counts hyphae's scratch folders by the hyphae it read, removing none",
	async () => {
		const { home } = freshHome();
		const quests = join(
			home,
			"data",
			"pi",
			"agentic-harness.pi",
			"quest-workflow",
			"quests",
		);
		const done = "QEST-20261201-AAAAAA";
		mkdirSync(join(quests, done));
		writeFileSync(
			join(quests, done, "README.md"),
			[
				"---",
				`id: ${done}`,
				"kind: quest",
				"parent: null",
				"status: concluded",
				"priority: active",
				"rank: 1",
				"started: 2026-12-01",
				"updated: 2026-12-01",
				"aliases: []",
				"sessions: []",
				"---",
				"",
				"# A Quest",
				"",
			].join("\n"),
		);
		const scratch = join(home, "scratch");
		mkdirSync(join(scratch, done, "clone", ".git"), { recursive: true });
		mkdirSync(join(scratch, "QEST-20261201-BBBBBB"));
		mkdirSync(join(scratch, ".carrying"));

		const code = await sweepIn(home, 20_000, undefined, {
			PI_QUEST_WORKSPACES: scratch,
		});

		expect(code, "the code it exited with").toBe(0);
		expect(journal).toContain(
			`pi-sweep: hyphae's scratch folders under ${scratch}, counted and not weighed: 2 of 2; ` +
				"of a hypha autolysed or regressed 1 (0 top a week quiet, 1 a checkout within three folders); " +
				"of a hypha under way 0 (0 top a week quiet, 0 a checkout within three folders); " +
				"of no hypha read 1 (0 top a week quiet, 0 a checkout within three folders); " +
				"hyphae not read whole 0 (0 top a week quiet, 0 a checkout within three folders); " +
				"not a hypha's folder 0; would not list 0; not reached in time 0",
		);
		expect(
			existsSync(join(scratch, done, "clone", ".git")),
			"the finished hypha's scratch still stands",
		).toBe(true);
		expect(
			journal,
			"a sweep makes the pass over sealed hyphae's temporary folders",
		).toContain(
			"pi-sweep: temporary folders: this machine keeps none apart from its hyphae's scratch folders",
		);
	},
	CASE_MS,
);

/**
 * Run the script in `home` alone with `args`, and give the code it
 * exited with beside what it wrote to stdout and to its journal.
 */
async function askedIn(
	home: string,
	args: readonly string[],
): Promise<{ code: number; stdout: string; journal: string }> {
	const env = {
		PATH: process.env.PATH,
		HOME: home,
		TMPDIR: home,
		XDG_STATE_HOME: join(home, "state"),
		XDG_DATA_HOME: join(home, "data"),
		XDG_CONFIG_HOME: join(home, "config"),
	};
	try {
		const { stdout, stderr } = await run(
			process.execPath,
			["--disable-warning=MODULE_TYPELESS_PACKAGE_JSON", SCRIPT, ...args],
			{ env, timeout: 20_000 },
		);
		return { code: 0, stdout, journal: stderr };
	} catch (error) {
		const failed = error as {
			code?: unknown;
			stdout?: unknown;
			stderr?: unknown;
		};
		if (typeof failed.code !== "number") throw error;
		return {
			code: failed.code,
			stdout: String(failed.stdout ?? ""),
			journal: String(failed.stderr ?? ""),
		};
	}
}

everywhere(
	"given --temp-folders=list, makes the pass over temporary folders alone and takes none",
	async () => {
		const { home } = freshHome();
		const folder = join(
			home,
			".cache",
			"pi",
			"agentic-harness.pi",
			"quest-temp",
			"QEST-20261201-AAAAAA",
		);
		mkdirSync(folder, { recursive: true });

		const { code, journal } = await askedIn(home, ["--temp-folders=list"]);

		expect(code, "the code it exited with").toBe(0);
		expect(journal, "the pass's line and no sweep's").toBe(
			"pi-sweep: temporary folders: this machine took none, since this run is told no store its hyphae's scratch folders lie in, so no record of a carry from this machine can be read; a pass once its run is told that store judges them.\n",
		);
		expect(existsSync(folder), "the folder still stands").toBe(true);
	},
	CASE_MS,
);

// The listing asks nothing of the machine's processes but who holds a
// record, so it runs where a sweeper can't.
everywhere(
	"given --folders, lists every folder under the trees on stdout, sweeps nothing and leaves no word of a sweeper",
	async () => {
		const { home, work } = freshHome();
		const kept = join(work, "trees", "worktree-kept");
		const loose = join(work, "trees", "laid-by-hand");
		mkdirSync(kept, { recursive: true });
		mkdirSync(loose);
		writeFileSync(join(loose, "a-file"), "work\n");
		writeFileSync(
			join(work, "sweep-kept.json"),
			JSON.stringify({
				at: "2026-12-16T16:42:30.806Z",
				end: "ran",
				kept: [{ path: kept, why: "it has uncommitted changes" }],
			}),
		);
		const before = namesUnder(work);

		const { code, stdout } = await askedIn(home, ["--folders"]);

		expect(code, "the code it exited with").toBe(0);
		const lines = stdout.trimEnd().split("\n");
		expect(
			lines.slice(0, -1).map((line) => line.split("\t").slice(0, 3)),
			"a line a folder: its path, its holder and a sweep's word",
		).toEqual([
			[loose, "nothing", "unjudged"],
			[kept, "nothing", "stays: it has uncommitted changes"],
		]);
		const counted = /by holder: no holder, 2 folders, \d+ bytes\. /.exec(
			lines.at(-1) ?? "",
		)?.[0];
		expect(lines.at(-1), "the line it ends on").toBe(
			`Listed 2 folders under ${join(work, "trees")} and took nothing: 2 sized whole. The bytes counted, ${counted}Why a folder stays is the word of the sweep that began 2026-12-16T16:42:30.806Z, whose end was "ran". 1 folder reads unjudged: the last sweep named it among no tree it kept. It reached everything it reads.`,
		);
		expect(
			namesUnder(work),
			"the work folder after: no lock, no log, no word of a sweeper",
		).toEqual(before);
	},
	CASE_MS,
);

everywhere(
	"refuses --folders with a time that is none, listing nothing",
	async () => {
		const { home } = freshHome();

		const { code, stdout, journal } = await askedIn(home, [
			"--folders",
			"--within=soon",
		]);

		expect(code, "the code it exited with").toBe(2);
		expect(stdout, "what it listed").toBe("");
		expect(journal).toContain(
			"pi-sweep: --within=soon names no time: give the seconds its sizes may take, as --within=300",
		);
	},
	CASE_MS,
);
