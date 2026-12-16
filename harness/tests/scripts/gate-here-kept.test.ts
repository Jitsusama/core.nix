/**
 * What a room's merge gates keep under their home, and for how long.
 * Each run of a check on a room leaves all it said in a file named for
 * the commit, and until 16 December 2026 nothing took one away: a room
 * five days old held 233 of them, and a busy one wrote 11 MB in six
 * hours. A refusal names its file as where the rest is, so the gate
 * that writes them takes them away at its own next run, and only once
 * that word is no longer owed: the commit landed on main, no branch of
 * the origin it was run for names it any more, or it has lain a week.
 * A run under way still reads its own, so none goes in its first three
 * hours, and what a gate killed outright left of its lists and copies
 * goes after those.
 */

import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs them from their paths below.
import "../../scripts/gate-here.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a room is the commit's own, which each case
// commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import {
	answer,
	change,
	gateHome,
	type Machine,
	program,
	machine as room,
} from "./support/room-gates.ts";

const LENT_GATE = join(scriptsAtTop(), "lent-check-gate.sh");

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A cloud room for one case, which goes when the case ends. */
const machine = (): Promise<Machine> => room(made);

const HOUR_MS = 60 * 60_000;
const DAY_MS = 24 * HOUR_MS;

/** Sets `path` as last written `ago` before now. */
function aged(path: string, ago: number): void {
	const then = new Date(Date.now() - ago);
	utimesSync(path, then, then);
}

/** The name the gate keeps what the run of its check at `sha` said by. */
const named = (sha: string): string => `${sha}.lent-check.log`;

/** Where the gate keeps what the run of its check at `sha` said. */
function logOf(on: Machine, sha: string): string {
	return join(gateHome(on), "here", named(sha));
}

/** The logs the gate holds, by name. */
function logs(on: Machine): string[] {
	return readdirSync(join(gateHome(on), "here")).sort();
}

/** Pushes the commit checked out to origin as `branch`, over what it held. */
function pushed(on: Machine, branch: string): Promise<string> {
	const to = `HEAD:refs/heads/${branch}`;
	return git(on.checkout, "push", "-q", "--force", "origin", to);
}

/**
 * A change of its own the gate refuses, whose refusal names its log,
 * last written `ago` before now and pushed as `branch` where one is
 * named.
 */
async function refused(
	on: Machine,
	ago: number,
	branch?: string,
): Promise<string> {
	const own = `lib/${ago}-${branch ?? "unpushed"}.ts`;
	const sha = await change(on, "lib/broken.ts", own);
	if (branch !== undefined) await pushed(on, branch);
	const answered = await answer(on, LENT_GATE, sha);
	expect(answered.code, answered.said).toBe(1);
	expect(answered.said).toContain(`All it said is in ${logOf(on, sha)}.`);
	aged(logOf(on, sha), ago);
	return sha;
}

/** Runs the gate once more, on a change of its own that passes. */
async function nextRun(on: Machine): Promise<string> {
	const sha = await change(on, "lib/tidy.ts");
	const answered = await answer(on, LENT_GATE, sha);
	expect(answered.code, answered.said).toBe(0);
	return sha;
}

describe("what a room's gate keeps of what its runs said", () => {
	it("keeps a log hours old whose head stands on a branch, and takes one landed or moved", async () => {
		const on = await machine();
		const standing = await refused(on, 4 * HOUR_MS, "mend/standing");
		await refused(on, 4 * HOUR_MS, "moved");
		await change(on, "lib/mended.ts");
		await pushed(on, "moved");
		// Landed by a merge that keeps the commit, on a branch never taken away.
		const landed = await change(on, "lib/landed.ts");
		await pushed(on, "kept");
		expect((await answer(on, LENT_GATE, landed)).code).toBe(0);
		aged(logOf(on, landed), 4 * HOUR_MS);
		await pushed(on, "main");

		const next = await nextRun(on);

		expect(logs(on)).toEqual([named(standing), named(next)].sort());
	});

	it("takes none under three hours old, and a standing head's only past a week", async () => {
		const on = await machine();
		const young = await refused(on, 2 * HOUR_MS);
		const sixDays = await refused(on, 6 * DAY_MS, "left/six");
		await refused(on, 8 * DAY_MS, "left/eight");

		const next = await nextRun(on);

		expect(logs(on)).toEqual(
			[named(young), named(sixDays), named(next)].sort(),
		);
	});

	it.each([
		["fails", "exit 128"],
		["names no branch", "exit 0"],
	])(
		"takes none as moved where origin, asked for its branches, %s",
		async (_, ends) => {
			const on = await machine();
			const sha = await refused(on, 4 * HOUR_MS);
			const real = execFileSync("bash", ["-c", "command -v git"], {
				encoding: "utf8",
			}).trim();
			// A git that answers so only when asked for every branch, as the sweep asks.
			program(
				on.bin,
				"git",
				`for word; do [[ $word != --heads ]] || ${ends}; done\nexec "${real}" "$@"`,
			);

			await nextRun(on);

			expect(logs(on)).toContain(named(sha));
		},
	);

	// A net's kept run names a stand-in of two branches as its origin,
	// and the gates of every checkout of an account share one home.
	it("judges a log by the branches of the origin it was run for alone, and leaves a file no gate wrote", async () => {
		const on = await machine();
		const here = join(gateHome(on), "here");
		mkdirSync(here, { recursive: true });
		const elsewhere = "gate-here: a run for origin /elsewhere/origin.git\n";
		const others = ["a", "b", "c"].map((letter) => named(letter.repeat(40)));
		const ages = [4 * HOUR_MS, 4 * HOUR_MS, 8 * DAY_MS];
		const texts = [
			elsewhere,
			"a run of before origins were named\n",
			elsewhere,
		];
		for (const [at, name] of [...others, "notes.log"].entries()) {
			writeFileSync(join(here, name), texts[at] ?? "a person's own\n");
			aged(join(here, name), ages[at] ?? 8 * DAY_MS);
		}

		const next = await nextRun(on);

		expect(logs(on)).toEqual(
			[others[0], others[1], "notes.log", named(next)].sort(),
		);
	});
});

describe("what a gate killed outright left under the gate's home", () => {
	it("takes a list and a copy hours old, and neither a young one", async () => {
		const on = await machine();
		await nextRun(on);
		const home = gateHome(on);
		/** A list and a copy as a gate leaves them, named for `how` it ended. */
		const left = (how: string): string[] => {
			const list = join(home, `listed.${how}`);
			const copy = join(home, "scratch", `merge-gate.${how}`);
			writeFileSync(list, "lib/a.ts\0");
			mkdirSync(join(copy, "judging"), { recursive: true });
			return [list, copy];
		};
		const old = left("killed");
		const young = left("running");
		for (const each of old) aged(each, 4 * HOUR_MS);

		await nextRun(on);

		expect(old.filter((each) => existsSync(each))).toEqual([]);
		expect(young.filter((each) => existsSync(each))).toEqual(young);
	});
});
