/**
 * A head's lanes run beside each other on a cloud room: the unit
 * tests the change reaches, the rest of the check and test:host, each
 * in a checkout, a home, a temporary folder and a runtime folder of
 * its own (scripts/gate-lanes.sh). Until 18 December 2026 a room's
 * gate ran them in turn, 2416 s for one head on 16 cores, while main
 * took a merge a minute. bash runs lent-check-gate.sh and
 * host-gate.sh as they stand, in a clone of a bare origin, with
 * stand-ins on the PATH: a room's name, its cores, and a pnpm and a
 * check that say what each lane was given and wait for the lanes
 * beside them, so a gate that ran them in turn fails here.
 */

import { spawn } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
import { until } from "../support/until.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs them from their paths below.
import "../../scripts/gate-here.sh";
import "../../scripts/gate-lanes.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a room is the commit's own, which each case
// commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import {
	onCores as judged,
	LANED_CHECK,
	lanedRoom,
	scriptsNamingUnit,
} from "./support/lane-rooms.ts";
import {
	change,
	commit,
	gateEnv,
	gateHome,
	kept,
	type Machine,
	ROOM,
} from "./support/room-gates.ts";

const SCRIPTS = scriptsAtTop();
const LENT_GATE = join(SCRIPTS, "lent-check-gate.sh");
const HOST_GATE = join(SCRIPTS, "host-gate.sh");
/**
 * The gate whose word lets it name the unit lane a count of its own,
 * and the gate whose word keeps that lane at four: one of them is the
 * scripts as they stand, whichever way the word is.
 */
const WIDER_GATE = join(
	scriptsNamingUnit("wider", SCRIPTS),
	"lent-check-gate.sh",
);
const FOUR_GATE = join(
	scriptsNamingUnit("four", SCRIPTS),
	"lent-check-gate.sh",
);
/** A file a host runs, so a change that holds it owes test:host. */
const HOSTED = "host/engine/engine.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A cloud room for one case, which goes when the case ends. */
const machine = (): Promise<Machine> => lanedRoom(made);

/** vitest's config, and the text of one that reads a gate's count of unit files. */
const CONFIG = "vitest.config.ts";
const READS_COUNT = "const UNIT_WORKERS = process.env.PI_UNIT_WORKERS;\n";

/**
 * Commits `files`, and a check that knows its lanes, on a branch of
 * its own. Each file holds its own name, but the check and a config
 * among them, which reads the count.
 */
function laned(on: Machine, ...files: string[]): Promise<string> {
	return commit(on, files, LANED_CHECK, { [CONFIG]: READS_COUNT });
}

/** The lanes that ran on `on`, in the order of their names. */
function lanes(on: Machine): string[] {
	return readFileSync(on.runs, "utf8").split("\n").filter(Boolean).sort();
}

/** What the gate's home holds of a run under way: checkouts and lanes' folders. */
function left(on: Machine): string[] {
	return readdirSync(gateHome(on)).filter(
		(name) => name.startsWith("tree.") || name.startsWith("lanes."),
	);
}

/**
 * The cores the lanes ask together, running so many files at once: a
 * file of test:host starts hosts of its own and is weighed at two, a
 * file of either other lane at one.
 */
const asked = (unit: number, rest: number, host: number): number =>
	unit + rest + 2 * host;

/** What a lane said it was given under `name`, in what a run kept as `said`. */
function given(said: string, opens: string, name: string): string {
	const line = said.split("\n").find((each) => each.startsWith(opens));
	const found = new RegExp(`\\b${name} ([^, ]+)`).exec(line ?? "");
	if (found?.[1] === undefined)
		throw new Error(`${opens} named no ${name}: ${said}`);
	return found[1];
}

describe("lent-check-gate.sh on a cloud room with the cores for its lanes", () => {
	it("runs the unit tests, the rest of the check and test:host beside each other, and hands on", async () => {
		const on = await machine();
		const base = await git(on.checkout, "rev-parse", "origin/main");
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"lent-check-gate: its lanes run beside each other on 16 cores: the unit tests it reaches 4 files at once, the rest of the check 4, and test:host 4 where it is owed",
		);
		expect(lanes(on), "each lane ran once").toEqual(["host", "rest", "unit"]);
		expect(answered.said).toContain(
			`lent-check-gate: the check passed here at ${sha} against ${base}`,
		);
		expect(
			answered.said,
			"the gate after it runs no test:host again",
		).toContain(
			`host-gate: this room runs no keeper, so test:host ran here at ${sha} on ${on.runtime}, beside the check`,
		);
		expect(answered.said).toContain(
			`host-gate: test:host passed here at ${sha} on ${on.runtime}`,
		);
		const check = kept(on, sha, "lent-check");
		expect(check).toContain(`lane unit at ${sha} against ${base} in `);
		expect(check, "the rest's words follow the unit lane's").toMatch(
			/lane unit at [\s\S]*lent-check-gate: the rest of the check, run beside the unit tests, said:\n[\s\S]*lane rest at /,
		);
		expect(kept(on, sha, "test-host")).toContain(
			`test:host at ${sha} on ${on.runtime}`,
		);
		expect(left(on), "no checkout or lanes' folder stays").toEqual([]);
	});

	it("says each lane's own seconds, its files at once and the load as it ended", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		// The rest's line says too what it left to a test:host that
		// started beside it (gate-lanes-left.test.ts).
		for (const [lane, count, more] of [
			["unit", 4, ""],
			["rest", 4, ", \\d+ files left to test:host: .+"],
			["host", 4, ""],
		])
			expect(answered.said).toMatch(
				new RegExp(
					`^lent-check-gate: lane ${lane}, ${count} at once: ended 0 in \\d+ s, load [^\\s,]+${more}$`,
					"m",
				),
			);
		expect(answered.said).toMatch(
			/^lent-check-gate: the lanes took \d+ s beside each other$/m,
		);
	});

	it("gives each lane a checkout, a home, a temporary folder and a runtime folder of its own", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		const check = kept(on, sha, "lent-check");
		const host = kept(on, sha, "test-host");
		const each = [
			[check, "lane unit at"],
			[check, "lane rest at"],
			[host, "test:host at"],
		] as const;
		const of = (name: string) =>
			each.map(([said, opens]) => given(said, opens, name));
		const scratch = of("TMPDIR");
		expect(new Set(scratch).size, scratch.join(" ")).toBe(3);
		for (const folder of scratch)
			expect(folder).toMatch(/^\/tmp\/gate\.[A-Za-z0-9]+$/);
		expect(of("HOME")).toEqual(scratch.map((folder) => `${folder}/home`));
		expect(of("XDG_RUNTIME_DIR")).toEqual(
			scratch.map((folder) => `${folder}/run`),
		);
		expect(
			of("XDG_STATE_HOME"),
			"the gate's own state folder reaches no lane",
		).toEqual(["unset", "unset", "unset"]);
		const checkouts = of("in");
		expect(new Set(checkouts).size, checkouts.join(" ")).toBe(3);
	});

	it("tells no lane's run that it is a lane's, or that test:host passed", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		const said = kept(on, sha, "lent-check") + kept(on, sha, "test-host");
		expect(said.match(/a lane's word none, a host's word none/g)).toHaveLength(
			3,
		);
	});

	it("keeps pnpm's store where it was, under a lane's own home", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);
		const store = folder(made, "store");

		const answered = await judged(on, LENT_GATE, sha, 16, {
			FAKE_STORE: store,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(given(kept(on, sha, "test-host"), "test:host at", "store")).toBe(
			store,
		);
	});

	// A file of test:host starts hosts of its own, so it is weighed
	// at two cores where the lanes' asks are summed.
	it.each([
		[16, undefined, [4, 4, 4]],
		[20, undefined, [4, 4, 6]],
		[48, undefined, [4, 4, 8]],
		[64, undefined, [4, 4, 16]],
		[192, undefined, [4, 4, 16]],
		[32, "3", [4, 3, 3]],
		[32, "many", [4, 4, 8]],
	])(
		"holds what the lanes ask together to the room's cores: on %i, its shell naming %s",
		async (cores, named, [unit = 0, rest = 0, host = 0]) => {
			const on = await machine();
			const sha = await laned(on, HOSTED);

			const answered = await judged(on, LENT_GATE, sha, cores, {
				...(named === undefined ? {} : { PI_HOST_WORKERS: named }),
			});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(
				`on ${cores} cores: the unit tests it reaches ${unit} files at once, the rest of the check ${rest}, and test:host ${host} where it is owed`,
			);
			expect(asked(unit, rest, host)).toBeLessThanOrEqual(cores);
			expect(
				given(kept(on, sha, "lent-check"), "lane rest at", "PI_HOST_WORKERS"),
			).toBe(String(rest));
			expect(kept(on, sha, "test-host")).toContain(`, ${host} at once,`);
		},
	);

	// The unit tests are the gate's longest lane at four files, 1,156
	// and 1,182 s on 18 December 2026 beside a test:host of 709 s, so
	// the lane claims a quarter of the cores before test:host takes a
	// file for each two of the rest, and what test:host can't use too.
	it.each([
		[16, undefined, [4, 4, 4]],
		[24, undefined, [6, 4, 7]],
		[32, undefined, [12, 4, 8]],
		[48, undefined, [24, 4, 8]],
		[64, undefined, [28, 4, 16]],
		[192, undefined, [32, 4, 16]],
		[32, "3", [16, 3, 3]],
	])(
		"names the unit lane a quarter of the cores and what test:host leaves, where its word is wider and the head's config reads it: on %i, its shell naming %s",
		async (cores, named, [unit = 0, rest = 0, host = 0]) => {
			const on = await machine();
			const sha = await laned(on, HOSTED, CONFIG);

			const answered = await judged(on, WIDER_GATE, sha, cores, {
				PI_UNIT_WORKERS: "64",
				...(named === undefined ? {} : { PI_HOST_WORKERS: named }),
			});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(
				`on ${cores} cores: the unit tests it reaches ${unit} files at once, the rest of the check ${rest}, and test:host ${host} where it is owed`,
			);
			expect(asked(unit, rest, host)).toBeLessThanOrEqual(cores);
			expect(answered.said).toMatch(
				new RegExp(
					`^lent-check-gate: lane unit, ${unit} at once: ended 0 `,
					"m",
				),
			);
			const check = kept(on, sha, "lent-check");
			expect(given(check, "lane unit at", "PI_UNIT_WORKERS")).toBe(
				String(unit),
			);
			expect(
				given(check, "lane rest at", "PI_UNIT_WORKERS"),
				"the rules' unit files keep the config's own count",
			).toBe("unset");
		},
	);

	// One line of gate-lanes.sh puts the lane back: twelve at once
	// reached main on 18 December 2026, and within the hour one host
	// case had timed out in test:host on four heads' gates.
	it("keeps the unit lane at four where its word isn't wider, whatever the room and the head's config", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED, CONFIG);

		const answered = await judged(on, FOUR_GATE, sha, 32, {
			FAKE_MACHINE_CORES: "96",
			PI_UNIT_WORKERS: "64",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"on 32 cores: the unit tests it reaches 4 files at once, the rest of the check 4, and test:host 12 where it is owed",
		);
		expect(
			given(kept(on, sha, "lent-check"), "lane unit at", "PI_UNIT_WORKERS"),
			"the unit lane was named a count",
		).toBe("unset");
	});

	// vitest.config.ts counts the machine's cores, so a run given a
	// share of a large machine ran sixteen files of test:host in turn.
	// A room holds such a run to its share: on 18 December 2026 a gate
	// given 32 ran twelve, four and sixteen, which sixteen of test:host
	// ask alone, and was stalled in seven tenths of its time while one
	// host case timed out on gate after gate. The shares are a run's
	// 32, 48 and 64, and what the gate is given of each beside the
	// checks its run evaluates: 24, 36 and 48.
	it.each([
		[16, [4, 4, 4]],
		[20, [6, 4, 5]],
		[24, [6, 4, 7]],
		[32, [8, 4, 10]],
		[36, [10, 4, 11]],
		[48, [12, 4, 16]],
		[64, [28, 4, 16]],
	])(
		"asks no more than its share at the widest its word allows, given %i of a machine's 96 cores",
		async (cores, [unit = 0, rest = 0, host = 0]) => {
			const on = await machine();
			const sha = await laned(on, HOSTED, CONFIG);

			const answered = await judged(on, WIDER_GATE, sha, cores, {
				FAKE_MACHINE_CORES: "96",
			});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(
				`on ${cores} cores: the unit tests it reaches ${unit} files at once, the rest of the check ${rest}, and test:host ${host} where it is owed`,
			);
			expect(asked(unit, rest, host)).toBeLessThanOrEqual(cores);
			expect(kept(on, sha, "test-host")).toContain(`, ${host} at once,`);
		},
	);

	// A door lets other runs in by what a gate asked it for, whatever
	// the room has, and a run that starts other work beside its gate
	// gives the gate a share of its own cores.
	it("holds the lanes to the cores the gate was given, on a room of more", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED, CONFIG);

		const answered = await judged(on, LENT_GATE, sha, 96, {
			HARNESS_GATE_CORES: "16",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"lent-check-gate: this room has 96 cores, and the gate was given 16 of them, which what its lanes ask together is held to",
		);
		expect(answered.said).toContain(
			"on 16 cores: the unit tests it reaches 4 files at once, the rest of the check 4, and test:host 4 where it is owed",
		);
	});

	it("runs them in turn where the gate was given fewer cores than they take", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha, 96, {
			HARNESS_GATE_CORES: "12",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"lent-check-gate: its lanes run in turn: the gate was given 12 of this room's 96 cores, and the lanes beside each other take 16",
		);
		expect(lanes(on)).toEqual(["host", "whole"]);
	});

	// A head cut before the config read the count would run four
	// whatever it was named, under a line that said more.
	it("names no count to a head whose config reads none, whatever its shell names", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha, 48, {
			PI_UNIT_WORKERS: "24",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"the unit tests it reaches 4 files at once",
		);
		expect(
			given(kept(on, sha, "lent-check"), "lane unit at", "PI_UNIT_WORKERS"),
		).toBe("unset");
	});

	it("hands on to a gate that finds no test:host owed, having run none", async () => {
		const on = await machine();
		const sha = await laned(on, "docs/notes.md");

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(lanes(on)).toEqual(["rest", "unit"]);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane host: no test:host was owed, which took \d+ s to tell$/m,
		);
		expect(answered.said).toContain(
			`host-gate: ${sha} touches nothing pi hosts run`,
		);
	});

	it("runs them in turn, as before, on a room of fewer cores", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha, 12);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"lent-check-gate: its lanes run in turn: this room has 12 cores, and the lanes beside each other take 16",
		);
		expect(lanes(on)).toEqual(["host", "whole"]);
		expect(answered.said).toContain(
			`so test:host runs here at ${sha} on ${on.runtime}`,
		);
		expect(kept(on, sha, "test-host"), "with the home the gate has").toContain(
			`HOME ${on.state},`,
		);
	});

	// Every head cut before the lanes ran beside each other carries a
	// check that would run whole in each lane.
	it("runs in turn a head whose own check names no lane", async () => {
		const on = await machine();
		const sha = await change(on, "lib/tidy.ts");

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"lent-check-gate: its lanes run in turn: its own scripts/lent-check-run.sh names no lane",
		);
		expect(lanes(on), "the check ran once, whole").toEqual(["ran"]);
	});

	it("stops the other lanes when one fails, and refuses with what that lane said", async () => {
		const on = await machine();
		const base = await git(on.checkout, "rev-parse", "origin/main");
		const sha = await laned(
			on,
			HOSTED,
			"host/slow.ts",
			"lib/slow-unit.ts",
			"lib/broken-rest.ts",
		);
		const began = Date.now();

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(
			Date.now() - began,
			"the slow lanes, a minute each, were stopped",
		).toBeLessThan(40_000);
		expect(answered.said).toContain("tsc: lib/broken-rest.ts is wrong");
		expect(answered.said).toMatch(
			/^lent-check-gate: lane rest, 4 at once: ended 3 in \d+ s, load [^\s,]+, \d+ files left to test:host: .+$/m,
		);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane unit, 4 at once: stopped after \d+ s, since lane rest had failed$/m,
		);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane host, 4 at once: stopped after \d+ s, since lane rest had failed$/m,
		);
		expect(answered.said).toContain(
			`lent-check-gate: the check's rest, past its unit tests, run here at ${sha} against ${base} ended 3, so it doesn't merge.`,
		);
		expect(answered.said).toContain(
			`All it said is in ${gateHome(on)}/here/${sha}.lent-check.log.`,
		);
		expect(kept(on, sha, "lent-check")).toContain(
			"tsc: lib/broken-rest.ts is wrong",
		);
		expect(answered.said).not.toContain("host-gate: test:host passed");
		expect(left(on), "no checkout or lanes' folder stays").toEqual([]);
	}, 60_000);

	it("refuses a change whose unit tests fail, in that lane's words", async () => {
		const on = await machine();
		const base = await git(on.checkout, "rev-parse", "origin/main");
		const sha = await laned(on, "lib/broken-unit.ts");

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain("tsc: lib/broken-unit.ts is wrong");
		expect(answered.said).toContain(
			`lent-check-gate: the check's unit tests run here at ${sha} against ${base} ended 3, so it doesn't merge.`,
		);
		expect(answered.said).not.toContain("host-gate:");
	});

	it("refuses a change whose test:host fails beside the check, with what it said", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED, "host/broken.ts");

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain("E7: a case failed");
		expect(answered.said).toContain(
			`lent-check-gate: test:host, run here beside the check at ${sha} on ${on.runtime}, ended 1, so it doesn't merge.`,
		);
		expect(answered.said).toContain(
			`All it said is in ${gateHome(on)}/here/${sha}.test-host.log.`,
		);
		expect(answered.said).not.toContain("the check passed here");
	});

	it("refuses what host-gate refuses before any test:host, in its words", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, LENT_GATE, sha, 16, {
			PI_HOST_RUNTIME: join(on.runtime, "none"),
		});

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain("names nothing");
		expect(answered.said).toMatch(
			/^lent-check-gate: lane host: host-gate ended 1 in \d+ s before any test:host ran$/m,
		);
		expect(answered.said).toContain(
			`lent-check-gate: host-gate, started beside the check, refused ${sha} before any test:host ran, so it doesn't merge; above says why.`,
		);
		expect(lanes(on)).not.toContain("host");
	});

	// A lane stays in the gate's own process group, so what stops the
	// gate by its group stops its lanes; a stop of the gate's process
	// alone has the gate stop them itself.
	it.each([
		["its process group", true],
		["its own process alone", false],
	])(
		"leaves no lane running and no checkout where it is stopped by %s",
		async (_, group) => {
			const on = await machine();
			const sha = await laned(
				on,
				HOSTED,
				"host/slow.ts",
				"lib/slow-unit.ts",
				"lib/slow-rest.ts",
			);
			const gate = spawn("bash", [LENT_GATE, sha], {
				cwd: on.checkout,
				detached: true,
				stdio: "ignore",
				env: gateEnv(on, ROOM, { FAKE_CORES: "16" }),
			});
			const ended = new Promise<void>((settle) =>
				gate.on("exit", () => settle()),
			);
			await until(
				"every lane's start",
				() => existsSync(on.runs) && lanes(on).length === 3,
				20_000,
			);
			expect(
				left(on).filter((name) => name.startsWith("tree.")),
				"each lane's checkout is there while it runs",
			).toHaveLength(3);

			if (gate.pid === undefined) throw new Error("the gate never started");
			process.kill(group ? -gate.pid : gate.pid, "SIGTERM");
			await ended;

			expect(left(on)).toEqual([]);
		},
		60_000,
	);
});

describe("host-gate.sh, handed the word that test:host passed beside the check", () => {
	it("runs none, and passes, where the word names this commit and this runtime", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_HOSTED: `${sha} ${on.runtime}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			`so test:host ran here at ${sha} on ${on.runtime}, beside the check`,
		);
		expect(answered.said).toContain(
			`host-gate: test:host passed here at ${sha} on ${on.runtime}`,
		);
		expect(existsSync(on.runs) ? lanes(on) : []).toEqual([]);
	});

	it.each([
		[
			"another commit",
			(_: string, on: Machine) => `${"0".repeat(40)} ${on.runtime}`,
		],
		["another runtime", (sha: string) => `${sha} /nix/store/another-runtime`],
		["no runtime", (sha: string) => sha],
	])("runs test:host itself where the word names %s", async (_, word) => {
		const on = await machine();
		const sha = await laned(on, HOSTED);

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_HOSTED: word(sha, on),
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			`so test:host runs here at ${sha} on ${on.runtime}`,
		);
		expect(lanes(on)).toEqual(["host"]);
	});

	it("still finds none owed for a change hosts don't run, whatever the word", async () => {
		const on = await machine();
		const sha = await laned(on, "docs/notes.md");

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_HOSTED: `${sha} ${on.runtime}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(`${sha} touches nothing pi hosts run`);
	});
});

describe("host-gate.sh, started as the lane that runs test:host", () => {
	/** Where a lane is told to say what it did. */
	const says = (): string => join(folder(made, "lane"), "host.said");

	it("says that it ran, how it ended and on which runtime, and no more", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
			PI_HOST_WORKERS: "8",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(readFileSync(said, "utf8")).toBe(`ran 0 ${on.runtime}\n`);
		expect(answered.said, "the gate after the check says it").not.toContain(
			"test:host passed here",
		);
		expect(kept(on, sha, "test-host")).toContain(", 8 at once,");
	});

	it("says how a failed run ended, and ends as it did", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED, "host/broken.ts");
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
		});

		expect(answered.code, answered.said).toBe(1);
		expect(readFileSync(said, "utf8")).toBe(`ran 1 ${on.runtime}\n`);
	});

	it("says that none was owed, for a change hosts don't run", async () => {
		const on = await machine();
		const sha = await laned(on, "docs/notes.md");
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(readFileSync(said, "utf8")).toBe("unowed\n");
	});

	it("says nothing where it refuses before any run", async () => {
		const on = await machine();
		const sha = await laned(on, HOSTED);
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
			PI_HOST_RUNTIME: join(on.runtime, "none"),
		});

		expect(answered.code, answered.said).toBe(1);
		expect(
			existsSync(said),
			"a lane that refused before test:host was decided said how it ended",
		).toBe(false);
	});
});
