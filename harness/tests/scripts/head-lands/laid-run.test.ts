/**
 * scripts/head-lands/laid-run.sh, the one run a writer lays for its head:
 * the gate at what git makes of main and the head beside the checks
 * the change moved, a merged run only where main moved the folder
 * meanwhile, the gate again where that can't weigh the move, and the
 * repository's own gate asked last, with what each left named to it.
 * Run in a run folder of the test's own against an origin whose main
 * holds a stand-in for the gate, with stand-ins on the path for the
 * checks and the repository's gate, each of which writes down what it
 * was told and ends as the case says.
 */

import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../../scripts/head-lands/laid-run.sh";
// The gate's stand-in, read as text for the main a machine holds.
import "./gate-stand-in.sh";
// merge-net's stand-in, read as text for a machine's path.
import "./net-stand-in.sh";
import { program } from "../support/gate-there.ts";
import { keptGone, pushed, read, SLOW } from "../support/hgate-run.ts";
import {
	JOIN,
	LISTS,
	LISTS_ON_MAIN,
	listed,
	says,
	scriptOf,
	WAITS_RED,
	WAITS_SAID,
	withRipgrep,
} from "./support/listed.ts";
import { bash, PACKAGE, type Road, RUN, withRoad } from "./support/road.ts";

afterEach(keptGone);

/** The gate's stand-in, as a machine's main holds it. */
const GATE = readFileSync(
	join(import.meta.dirname, "gate-stand-in.sh"),
	"utf8",
);
/**
 * A stand-in that writes its words and the two folders it was named,
 * and beside them the cores it was told to evaluate checks on, or
 * `untold`, and what nix was told for it, on one line; says what the
 * case has it say, stays as long as the case has it stay, and ends
 * as told.
 */
const tool = (name: string): string =>
	`#!/usr/bin/env bash\necho "$* gate=\${HARNESS_GATE_OUT:-} merged=\${HARNESS_MERGED_OUT:-}" >> "$FAKE_SAID/${name}"\necho "\${CHANGED_CHECKS_CORES:-untold}" >> "$FAKE_SAID/${name}-cores"\necho "\${NIX_CONFIG:-untold}" | paste -s -d ';' >> "$FAKE_SAID/${name}-nix"\n[ "$1" = needs ] && exit 0\necho "\${FAKE_SAYS:-}"\nsleep "\${FAKE_STAYS:-0}"\nexit "\${FAKE_${name.toUpperCase().replace("-", "_")}:-0}"\n`;
/**
 * nproc's stand-in: the cores the case says the run is held to, and
 * nothing where it says none, as on a machine that can't say.
 */
const NPROC = `#!/usr/bin/env bash\necho "\${FAKE_CORES:-}"\n`;
/** merge-net's stand-in, whose ready says and ends as the case has each ask. */
const NET = readFileSync(join(import.meta.dirname, "net-stand-in.sh"), "utf8");
/** ready's no of a head no his-side reader has read yet, in merge-net's words. */
const UNREAD =
	"merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read it: it moves 1 file of tools/merge-net/his-side.txt, where a change can reach the person (a.ts), and GitHub holds no status named his-side/read on it; ask a his-side reader";
/** What ready opens a refusal with where a check failed at the merge, in merge-net's words. */
const UNBUILT =
	"merge-net: the checks that judge the whole tree weren't built at what 0123456789ab merged into origin's main, ba9876543210, lands as: exit status: 1, saying:";
/** What ready closes such a refusal with, before any rise of the head's own. */
const AS_IT_STANDS =
	"0123456789ab can't merge as it stands: where one of the checks failed, take origin/main in, mend it there and ask again";
/** What ready says of the room a rise is weighed against, between a count's room and its cure. */
const WEIGHED =
	"the rise is weighed against that room alone, not the room at the main the head's gate ran on";
/** ready's no of a head that fails a check of its own at the merge, as nix names the check. */
const FAILED = `${UNBUILT}\nerror: Cannot build '/nix/store/0m0bvxnffm5m33wm319ajk2hkxbiwrhn-every-folder-says.drv'.\n${AS_IT_STANDS}`;
/**
 * ready's no of a head that raises a held count past main's room, in
 * merge-net's words, as on 18 December: 32 repeated lines against a
 * room of 16.
 */
const RAISED = `${UNBUILT}\nerror: Cannot build '/nix/store/0m0bvxnffm5m33wm319ajk2hkxbiwrhn-no-change-raises-a-held-count.drv'.\n       Reason: builder failed with exit code 77.\n       > duplicated-lines: 36959 now, held at 36943. Fold what this change adds to it.\n${AS_IT_STANDS}; duplicated-lines rises by 32 with this head, from 36927 at origin's main to 36959 at the merge, and that main's room is 16, the figure 36943 less its count: ${WEIGHED}, so fold 16 of what it adds, or more, and ask again, or ask again once a fold on main leaves room for 32`;
/** The same no over a main that stands over its figure, with a second count the head raises. */
const RAISED_TWO = `${UNBUILT}\n${AS_IT_STANDS}; duplicated-lines rises by 7 with this head, from 36950 at origin's main to 36957 at the merge, and that main has no room, its count being at the figure 36943 or over it: ${WEIGHED}, so fold all 7 of what it adds and ask again, or ask again once a fold on main leaves room for 7; vm-test-lines rises by 100 with this head, from 51400 at origin's main to 51500 at the merge, and that main's room is 14, the figure 51414 less its count: ${WEIGHED}, so fold 86 of what it adds, or more, and ask again, or ask again once a fold on main leaves room for 100`;
/** nix's stand-in, which builds nothing, so the machine's own tools run. */
const NIX = "#!/usr/bin/env bash\nexit 1\n";
/** What a landing under the package does on a clone of its own, as a gate's run that main moves under. */
const lands = (on: Road, name: string): string =>
	`git clone -q file://${on.bare} "$FAKE_SAID/landing-${name}" && cd "$FAKE_SAID/landing-${name}" && echo moved > ${PACKAGE}/${name} && git add . && git -c user.name=t -c user.email=t@t commit -q -m landing && git push -q origin HEAD:main`;

const MINE = { [`${PACKAGE}/mine.txt`]: "a change\n" };

/** A machine whose main holds the gate's stand-in and `more`, and the tools' on its path. */
async function machine(more: Record<string, string> = {}) {
	const on = await withRoad({
		[`${PACKAGE}/scripts/hgate-run.sh`]: GATE,
		...more,
	});
	program(on.bin, "nix", NIX);
	program(on.bin, "nproc", NPROC);
	program(on.bin, "nix-offload", tool("nix-offload"));
	program(on.bin, "merge-net", NET);
	return on;
}

/** Runs the run for `head` on `on`, and says how it ended and what it left. */
async function ran(on: Road, head: string, given: NodeJS.ProcessEnv = {}) {
	const said = join(on.state, "said");
	mkdirSync(said, { recursive: true });
	const ended = await bash([RUN], on.run, {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		HOME: on.state,
		GIT_CONFIG_GLOBAL: "/dev/null",
		HEAD_SHA: head,
		BRANCH: "work",
		HEAD_LANDS_ORIGIN: `file://${on.bare}`,
		FAKE_SAID: said,
		...given,
	});
	const lines = (name: string): string[] =>
		read(join(said, name)).trimEnd().split("\n").filter(Boolean);
	const result = read(join(on.run, "out", "result.txt"));
	return {
		code: ended.code,
		result,
		first: result.split("\n")[0] ?? "",
		gates: lines("gate"),
		steps: read(join(on.run, "out", "steps.txt")),
		said: read(join(on.run, "out", "said.txt")),
		checks: lines("nix-offload"),
		gateCores: lines("gate-cores"),
		checksCores: lines("nix-offload-cores"),
		gateNix: lines("gate-nix"),
		checksNix: lines("nix-offload-nix"),
		asked: lines("merge-net").filter((line) => line.startsWith("ready ")),
	};
}

describe("a head's one run", SLOW, () => {
	it("gates at what git makes of main and the head beside the checks, then asks ready with the gate's out", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head);
		expect(done.first).toMatch(/^GREEN: ready's yes is written on /);
		expect(done.code).toBe(0);
		expect(done.gates).toEqual([`main ${main} merged no`]);
		expect(done.checks).toEqual(["there --changed --here gate= merged="]);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g1/out merged=`]);
		expect(readFileSync(join(on.run, "out", "rc.txt"), "utf8")).toBe("rc=0\n");
		// The gate's own out comes back beside the rest.
		expect(read(join(on.run, "out", "gate1", "result.txt"))).toContain(
			"the stand-in's run 1",
		);
	});

	it("ends RED on the checks, having waited for the gate, and asks ready nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_NIX_OFFLOAD: "1",
			FAKE_SAYS:
				"error: Cannot build '/nix/store/0m0bvxnffm5m33wm319ajk2hkxbiwrhn-every-folder-says.drv'.",
		});
		expect(done.first).toBe(
			"RED: the checks the change moved failed (two rc=1: every-folder-says ); the harness's gate passed",
		);
		expect(done.code).toBe(1);
		expect(done.gates).toHaveLength(1);
		expect(done.asked).toEqual([]);
	});

	it("ends RED on a gate that failed, with what its result ends on", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_GATE_ENDS_1: "1" });
		expect(done.first).toMatch(/^RED: the harness's gate ended 1 /);
		expect(done.result).toContain("-- the end of out/gate1/result.txt");
		expect(done.asked).toEqual([]);
	});

	it("stops the checks still building once the gate refuses the head", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const began = Date.now();
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "1",
			FAKE_STAYS: "600",
		});
		expect(done.first).toMatch(
			/^RED: the harness's gate ended 1 .* and the head; the checks the change moved were stopped unwaited$/,
		);
		expect(read(join(on.run, "out", "steps.txt"))).toContain(
			"two stopped unwaited, the gate having refused the head",
		);
		expect(Date.now() - began).toBeLessThan(60_000);
	});

	it("sends a head git can't join back to its writer", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_GATE_ENDS_1: "94" });
		expect(done.first).toMatch(/^RED: git makes no one tree of origin's main /);
		expect(done.first).toContain("take main in by one merge");
		expect(done.gates).toHaveLength(1);
	});

	it("says NOT RUN of a head no step could read", async () => {
		const on = await machine();
		const done = await ran(on, "abc");
		expect(done.first).toMatch(/^NOT RUN: HEAD_SHA is 'abc'/);
		expect(done.code).toBe(1);
		expect(done.gates).toEqual([]);
	});
});

describe("a run reading the waiting lists before a lane begins", SLOW, () => {
	/** A machine whose main holds the program that reads the lists, the rules and their lists. */
	async function listing(more: Record<string, string> = {}) {
		const on = await machine({
			[LISTS_ON_MAIN]: readFileSync(LISTS, "utf8"),
			...listed(),
			...more,
		});
		withRipgrep(on.bin);
		return on;
	}

	it("ends RED before a gate, a check or an ask where the head leaves a list off, each count in its first line", async () => {
		const on = await listing();
		const head = await pushed(on, {
			...MINE,
			...says("stands-alone-waits", WAITS_SAID),
		});
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head);
		const counts = WAITS_RED.map(
			(line, at) => `(${at + 1}) ${line.replace("lists: red: ", "")}`,
		).join("; ");
		expect(done.first).toBe(
			`RED: the head leaves 4 count(s) of the repository's waiting lists other than what git makes of origin's main ${main} and the head counts, read before a lane began: ${counts}. Write each as its line says, push and lay a run at that head`,
		);
		expect(done.code).toBe(1);
		expect(done.gates).toEqual([]);
		expect(done.checks).toEqual([]);
		expect(done.asked).toEqual([]);
		expect(done.said).toMatch(
			/^lists rc=1 in \d+ s, said \S+\nlists refused the head before a lane began: \(1\) /m,
		);
		// The rule's own words and each line come back with the result.
		expect(done.result).toContain("-- the end of out/lists.log\n");
		expect(done.result).toContain(`${WAITS_RED[3]}\n`);
		expect(
			existsSync(join(on.run, "lists")),
			"the trees it laid are gone",
		).toBe(false);
	});

	it("goes on to its lanes where the lists hold, the program being main's own", async () => {
		const on = await listing();
		const head = await pushed(on, {
			...MINE,
			[LISTS_ON_MAIN]:
				"#!/bin/sh\necho 'lists: red: the head says so'\nexit 1\n",
		});
		const done = await ran(on, head);
		expect(done.first).toMatch(/^GREEN/);
		expect(done.steps).toMatch(/^lists rc=0 in \d+ s, said /m);
		expect(done.steps).not.toContain("lists unread");
		expect(read(join(on.run, "out", "lists.log"))).toContain(
			`lists: stands-alone-waits holds at ${JOIN}\n`,
		);
		expect(done.gates).toHaveLength(1);
	});

	it("says a list it couldn't read in its steps, and goes on to its lanes", async () => {
		const moved = scriptOf("stands-alone-holds");
		const on = await listing();
		const head = await pushed(on, {
			...MINE,
			[moved]: "#!/bin/sh\nexit 1\n",
		});
		const done = await ran(on, head);
		expect(done.first).toMatch(/^GREEN/);
		expect(done.said).toContain(
			`\nlists unread: stands-alone-holds wasn't read at ${JOIN}, since the head moves ${moved}, and only main's own copy of a rule is run here; the run's end judges it as it did, said `,
		);
		expect(done.gates).toHaveLength(1);
	});

	it("goes on where main holds no program to read them by, saying so", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head);
		expect(done.first).toMatch(/^GREEN/);
		expect(done.steps).toContain(
			`lists unread: origin's main ${main} holds no ${LISTS_ON_MAIN}, so the run's end judges the waiting lists as it did, said `,
		);
	});

	it.each([
		["ends 1 and names no count", "echo 'it broke'\nexit 1\n", 1],
		["ends as no reading of a list does", "exit 64\n", 64],
	])(
		"goes on where the program %s, which is no word on the head",
		async (_how, text, code) => {
			const on = await machine({ [LISTS_ON_MAIN]: `#!/bin/sh\n${text}` });
			const head = await pushed(on, MINE);
			const done = await ran(on, head);
			expect(done.first).toMatch(/^GREEN/);
			expect(done.steps).toContain(
				`lists unread: main's waiting-lists.sh ended ${code} with no count named, which is no word on the head, so the run's end judges the waiting lists as it did, said `,
			);
			expect(done.gates).toHaveLength(1);
		},
	);

	it("reads no list of a head origin's branch isn't at, which is refused in its own words", async () => {
		const on = await listing();
		await pushed(on, MINE);
		const done = await ran(on, "0".repeat(40));
		expect(done.first).toMatch(/^RED: origin's work isn't at 0{40}/);
		expect(done.steps).not.toContain("lists ");
	});
});

// A door holds a run to the cores it asked, and the kernel stalls all
// of it once its processes take more. On 18 December 2026 the gate's
// lanes and the checks' evaluations each sized themselves to the
// whole of a run's 32: about seventy threads stood ready to run, and
// one host case timed out on gate after gate.
describe(
	"a run's cores, between the gate and the checks beside it",
	SLOW,
	() => {
		it.each([
			["32", "24", "8"],
			["48", "36", "12"],
			["64", "48", "16"],
			["3", "untold", "untold"],
			[undefined, "untold", "untold"],
		])(
			"held to %s, tells the gate %s of them and the checks %s",
			async (cores, gate, checks) => {
				const on = await machine();
				const head = await pushed(on, MINE);
				const done = await ran(on, head, {
					...(cores === undefined ? {} : { FAKE_CORES: cores }),
				});
				expect(done.first).toMatch(/^GREEN/);
				expect(done.gateCores).toEqual([gate]);
				expect(done.checksCores).toEqual([checks]);
			},
		);

		// A gate run again begins once the checks have ended.
		it("tells a gate run again nothing, the cores being all its own by then", async () => {
			const on = await machine();
			const head = await pushed(on, MINE);
			const done = await ran(on, head, {
				FAKE_CORES: "48",
				FAKE_GATE_ENDS_1: "96",
				FAKE_GATE_DOES_1: lands(on, "a.txt"),
			});
			expect(done.first).toMatch(/^GREEN/);
			expect(done.gateCores).toEqual(["36", "untold"]);
			expect(done.checksCores).toEqual(["12"]);
		});
	},
);

// A room tells a held run's nix how much it may build at once, from
// what the runs before it left of the machine: a run let in to a full
// one is told cores 4 and max-jobs 2 whatever it asked. On 18
// December 2026 the checks of two such runs took 1,281 and 1,438 s
// beside a gate of about 700 s, main moved under both, and each paid
// a whole run again; a run told sixteen cores of builds took 820 s.
describe("the width of the checks' builds", SLOW, () => {
	it.each([
		[
			"cores = 4\nmax-jobs = 2",
			"cores = 4;max-jobs = 2;cores = 4;max-jobs = 4",
			"builds: the room told nix cores 4 max-jobs 2, so the checks' builds are named cores 4 max-jobs 4",
		],
		[
			"cores = 2\nmax-jobs = 4\nsandbox = true",
			"cores = 2;max-jobs = 4;sandbox = true;cores = 4;max-jobs = 4",
			"builds: the room told nix cores 2 max-jobs 4, so the checks' builds are named cores 4 max-jobs 4",
		],
		[
			"cores = 4\nmax-jobs = 4",
			"cores = 4;max-jobs = 4",
			"builds: the room told nix cores 4 max-jobs 4, which the checks' builds keep",
		],
		[
			"cores = 4\nmax-jobs = 2\ncores = 8\nmax-jobs = 6",
			"cores = 4;max-jobs = 2;cores = 8;max-jobs = 6",
			"builds: the room told nix cores 8 max-jobs 6, which the checks' builds keep",
		],
		[
			undefined,
			"untold",
			"builds: the room told nix no width, so the checks' builds are named none",
		],
		[
			"cores = 4",
			"cores = 4",
			"builds: the room told nix no width, so the checks' builds are named none",
		],
	])(
		"told %j by the room, has the checks build under %j and leaves the gate's as it was",
		async (room, checks, line) => {
			const on = await machine();
			const head = await pushed(on, MINE);
			const done = await ran(on, head, {
				...(room === undefined ? {} : { NIX_CONFIG: room }),
			});
			expect(done.first).toMatch(/^GREEN/);
			expect(done.checksNix).toEqual([checks]);
			expect(done.gateNix).toEqual([(room ?? "untold").replaceAll("\n", ";")]);
			expect(done.steps).toContain(`${line}, said `);
		},
	);
});

describe("a run main moves under", SLOW, () => {
	it("gates again on main as it then is where a gate judged nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "96",
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toHaveLength(2);
		expect(done.gates[0]).toBe(`main ${main} merged no`);
		expect(done.gates[1]).not.toBe(done.gates[0]);
		expect(done.gates[1]).toMatch(/^main [0-9a-f]{40} merged no$/);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g2/out merged=`]);
	});

	it("gives up as NOT RUN after three gates that judged nothing", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_ENDS_1: "96",
			FAKE_GATE_ENDS_2: "96",
			FAKE_GATE_ENDS_3: "96",
		});
		expect(done.first).toMatch(
			/^NOT RUN: the gate judged nothing of the head in 3 run\(s\): stopped: the stand-in's run 3/,
		);
		expect(done.gates).toHaveLength(3);
		expect(done.asked).toEqual([]);
	});

	it("weighs the merged folder where main moved it since the gate's main, and names that run to ready", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toEqual([
			`main ${main} merged no`,
			`main ${main} merged 1`,
		]);
		expect(done.asked).toEqual([
			`ready ${head} gate=${on.run}/g1/out merged=${on.run}/m1/out`,
		]);
	});

	it("gates again at the main that moved where no merged run can weigh the move", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
			FAKE_GATE_ENDS_2: "96",
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.gates).toHaveLength(3);
		expect(done.gates[1]).toBe(`main ${main} merged 1`);
		expect(done.gates[2]).toMatch(/^main [0-9a-f]{40} merged no$/);
		expect(done.gates[2]).not.toBe(done.gates[0]);
		expect(done.asked).toEqual([`ready ${head} gate=${on.run}/g2/out merged=`]);
	});

	it("says the merged run that judged nothing is no red, and that the gate judges again", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
			FAKE_GATE_ENDS_2: "96",
		});
		expect(done.steps).toMatch(
			/^merged1 rc=96, which is no red: main's rules couldn't weigh what main [0-9a-f]{40} moved in harness\/ since the gate's main [0-9a-f]{40}, so the gate judges the head again at that main, said /m,
		);
	});

	it("ends NOT RUN, asking ready nothing, where main holds the head already", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: `git -C ${on.checkout} push -q origin ${head}:main`,
		});
		expect(done.first).toMatch(
			/^NOT RUN: origin's main [0-9a-f]{40} holds the head already, merged by another road as this run went/,
		);
		expect(done.gates).toHaveLength(1);
		expect(done.asked).toEqual([]);
	});

	it("ends RED where ready refuses and main moved nothing more", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, { FAKE_MERGE_NET: "1" });
		expect(done.first).toBe(
			"RED: merge-net ready refused the head; out/ready1.log says it whole",
		);
		expect(done.asked).toHaveLength(1);
		expect(done.code).toBe(1);
	});

	it("ends RED with ready's reason in the result's first line", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_SAYS: FAILED,
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toBe(
			`RED: merge-net ready refused the head: ${REASON}; out/ready1.log says it whole`,
		);
		expect(done.steps).toMatch(
			new RegExp(`^ready1 refused: ${escaped(REASON)}, said `, "m"),
		);
	});
});

/** What a run says of {@link FAILED}: how ready's refusal opens, and the check nix named. */
const REASON = `${UNBUILT.slice("merge-net: ".length)} (nix couldn't build every-folder-says)`;
/** What a run says of the count {@link RAISED} names. */
const OWED =
	"duplicated-lines counts 36959 at the merge against the held 36943: the head adds 32, main alone counts 36927, room 16, so fold 16 of them or lay again once main counts 36911 or under";
/** `text` as a pattern that matches it and nothing else. */
const escaped = (text: string): string =>
	text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

describe("a run ready refuses, as it says each refusal", SLOW, () => {
	it("says why ready refused as it weighs again, where main moved the folder under the ask", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_READY_SAYS_1: FAILED,
			FAKE_READY_ENDS_1: "1",
			FAKE_READY_DOES_1: lands(on, "b.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.asked).toHaveLength(2);
		expect(done.steps).toMatch(
			new RegExp(
				`^ready1 refused: ${escaped(REASON)}; main moved harness/ again meanwhile, from [0-9a-f]{40} to [0-9a-f]{40}, so it is weighed and asked again, said `,
				"m",
			),
		);
	});

	it("ends at the first refusal for a count the head itself raises, though main moved the folder under the ask", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_SAYS: RAISED,
			FAKE_MERGE_NET: "1",
			FAKE_READY_DOES_1: lands(on, "b.txt"),
		});
		expect(done.first).toBe(
			`RED: the gate and the checks passed, and ready's no is a count the head itself raises, which the run weighs no more as main moves: ${OWED}. Fold the lines in the head, push and lay a run at that head; or, once main's own count has fallen that far, lay a run at the same head with a fourth word, as 2`,
		);
		expect(done.code).toBe(1);
		expect(done.asked).toHaveLength(1);
		expect(done.gates).toHaveLength(1);
		expect(done.steps).toMatch(
			new RegExp(
				`^ready1 refused for a count the head itself raises, so the run ends here: ${escaped(OWED)}, said `,
				"m",
			),
		);
	});

	it("says each count the head raises, and no room where main stands at its figure or over", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_SAYS: RAISED_TWO,
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toContain(
			": duplicated-lines counts 36957 at the merge against the held 36943: the head adds 7, main alone counts 36950, room 0, so fold 7 of them or lay again once main counts 36936 or under; vm-test-lines counts 51500 at the merge against the held 51414: the head adds 100, main alone counts 51400, room 14, so fold 86 of them or lay again once main counts 51314 or under. Fold the lines",
		);
		expect(done.asked).toHaveLength(1);
	});
});

describe("what a run says for the road to carry", SLOW, () => {
	it("says each step in out/said.txt as in its steps, a whole line each", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_GATE_DOES_1: lands(on, "a.txt"),
		});
		expect(done.first).toMatch(/^GREEN/);
		expect(done.said).toBe(done.steps);
		expect(done.said).toMatch(/^gate1 rc=0 at what git makes of main /m);
		expect(done.said).toMatch(
			/^merged1 rc=0, main [0-9a-f]{40} having moved /m,
		);
		expect(done.said).toMatch(/^ready1 rc=0 in [0-9]+ s, said /m);
		expect(done.said).toMatch(/\n$/);
	});

	it("says no line of a thousand bytes, and no byte the road can't print, whatever ready said", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_SAYS: `merge-net: no \u2715 yes\ta\u001b[31mred\r ${"long ".repeat(400)}`,
			FAKE_MERGE_NET: "1",
		});
		expect(done.said).toContain("ready1 refused: no  yesa[31mred long long");
		const lines = done.said.trimEnd().split("\n");
		for (const line of lines) {
			expect(Buffer.byteLength(line)).toBeLessThan(1000);
			expect(line).toMatch(/^[\x20-\x7e]+$/);
		}
	});
});

describe("a run whose head his side must read", SLOW, () => {
	it("asks ready again where its one no is a read nobody wrote yet, and ends GREEN once one is written", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			HEAD_LANDS_OWED: "30",
			FAKE_READY_SAYS_1: UNREAD,
			FAKE_READY_ENDS_1: "1",
			FAKE_READY_SAYS_2: UNREAD,
			FAKE_READY_ENDS_2: "1",
		});
		expect(done.first).toMatch(/^GREEN: ready's yes is written on /);
		expect(done.asked).toHaveLength(3);
		expect(done.steps).toContain(
			"ready1 said no yes only for want of a his-side reader's read, so ready is asked again each 2 s for 30 s, for one written meanwhile",
		);
		// Said once, however many asks the read took.
		expect(
			done.steps.match(/for want of a his-side reader's read/g),
		).toHaveLength(1);
	});

	it("ends RED naming the read where nobody wrote one in the time it asks again", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			HEAD_LANDS_OWED: "1",
			FAKE_SAYS: UNREAD,
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toMatch(
			/^RED: the gate and the checks passed, and ready's one no is that no his-side reader has read the head, in the 1 s this run asked again too: ask one to read [0-9a-f]{40}, .* lay a run at the same head with a fourth word, as 2$/,
		);
		expect(done.code).toBe(1);
		expect(done.asked.length).toBeGreaterThan(1);
	});

	it("ends RED at once, weighing nothing again, on a no of his side that no read mends", async () => {
		const on = await machine();
		const head = await pushed(on, MINE);
		const done = await ran(on, head, {
			FAKE_READY_SAYS_1:
				"merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read what it and origin's main make together: it moves 1 file",
			FAKE_MERGE_NET: "1",
		});
		expect(done.first).toBe(
			"RED: the gate and the checks passed, and ready's no is his side's, which no run laid again mends: merge-net: merge-net says no yes of 0123456789ab until a his-side reader has read what it and origin's main make together: it moves 1 file",
		);
		expect(done.asked).toHaveLength(1);
	});
});
