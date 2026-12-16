/**
 * What a room's merge gates keep under their home, and for how long.
 * Each run of a check on a room leaves all it said in a file named for
 * the commit, and until 16 December 2026 nothing took one away: a room
 * five days old held 233 of them, and a busy one wrote 11 MB in six
 * hours. A refusal names its file as where the rest is, so the gate
 * that writes them takes them away at its own next run, and only once
 * that word is no longer owed: the commit landed on main, no branch of
 * origin's names it any more, or it has lain a week. A run under way
 * still reads its own, so none goes in its first three hours, and what
 * a gate killed outright left of its lists and copies goes after
 * those.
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
/** Past the three hours a run's own files are left alone. */
const HOURS_AGO = 4 * HOUR_MS;
/** Past the week a log lies at the longest. */
const DAYS_AGO = 8 * 24 * HOUR_MS;

/** Sets `path` as last written `ago` before now. */
function aged(path: string, ago: number): void {
	const then = new Date(Date.now() - ago);
	utimesSync(path, then, then);
}

/** Where the gate keeps what the run of `check` at `sha` said. */
function logOf(on: Machine, sha: string, check = "lent-check"): string {
	return join(gateHome(on), "here", `${sha}.${check}.log`);
}

/** The logs the gate holds, by name. */
function logs(on: Machine): string[] {
	return readdirSync(join(gateHome(on), "here")).sort();
}

/** A change the gate refuses, whose refusal names its log, pushed as `branch`. */
async function refused(on: Machine, branch: string): Promise<string> {
	const sha = await change(on, "lib/broken.ts");
	await git(on.checkout, "push", "-q", "origin", `HEAD:refs/heads/${branch}`);
	const answered = await answer(on, LENT_GATE, sha);
	expect(answered.code, answered.said).toBe(1);
	expect(answered.said).toContain(`All it said is in ${logOf(on, sha)}.`);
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
	it("keeps the log a refusal names while a branch of origin's still names the commit", async () => {
		const on = await machine();
		const sha = await refused(on, "mending");
		aged(logOf(on, sha), HOURS_AGO);

		await nextRun(on);

		expect(logs(on)).toContain(`${sha}.lent-check.log`);
	});

	it("takes it at its next run once the branch has moved to another head", async () => {
		const on = await machine();
		const sha = await refused(on, "mending");
		aged(logOf(on, sha), HOURS_AGO);
		await change(on, "lib/mended.ts");
		await git(
			on.checkout,
			"push",
			"-q",
			"--force",
			"origin",
			"HEAD:refs/heads/mending",
		);

		const next = await nextRun(on);

		expect(logs(on)).toEqual([`${next}.lent-check.log`]);
	});

	it("takes it once the commit has landed on main, whatever branch still names it", async () => {
		const on = await machine();
		const landed = await change(on, "lib/tidy.ts");
		await git(on.checkout, "push", "-q", "origin", "HEAD:refs/heads/kept");
		expect((await answer(on, LENT_GATE, landed)).code).toBe(0);
		aged(logOf(on, landed), HOURS_AGO);
		await git(on.checkout, "push", "-q", "origin", "HEAD:refs/heads/main");

		const next = await change(on, "lib/after.ts");
		const answered = await answer(on, LENT_GATE, next);

		expect(answered.code, answered.said).toBe(0);
		expect(logs(on)).toEqual([`${next}.lent-check.log`]);
	});

	it("takes one a week old though a branch still names the commit", async () => {
		const on = await machine();
		const sha = await refused(on, "left");
		aged(logOf(on, sha), DAYS_AGO);

		const next = await nextRun(on);

		expect(logs(on)).toEqual([`${next}.lent-check.log`]);
	});

	it("takes none in its first three hours, since a run under way reads its own", async () => {
		const on = await machine();
		const base = await git(on.checkout, "rev-parse", "origin/main");
		const sha = await change(on, "lib/broken.ts");
		expect((await answer(on, LENT_GATE, sha)).code).toBe(1);
		// A net's run at main, which is landed from its first line.
		writeFileSync(logOf(on, base, "test-host"), "a run under way\n");

		const next = await nextRun(on);

		expect(logs(on)).toEqual(
			[
				`${base}.test-host.log`,
				`${sha}.lent-check.log`,
				`${next}.lent-check.log`,
			].sort(),
		);
	});

	it("takes none where origin can't say its branches, since none is then known moved", async () => {
		const on = await machine();
		const sha = await refused(on, "mending");
		aged(logOf(on, sha), HOURS_AGO);
		await git(on.checkout, "push", "-q", "origin", ":refs/heads/mending");
		const real = execFileSync("bash", ["-c", "command -v git"], {
			encoding: "utf8",
		}).trim();
		// A git that fails only when asked for every branch, as the sweep asks.
		program(
			on.bin,
			"git",
			`for word; do [[ $word != "refs/heads/*" ]] || exit 128; done\nexec "${real}" "$@"`,
		);

		await nextRun(on);

		expect(logs(on)).toContain(`${sha}.lent-check.log`);
	});

	it("leaves a file there that no gate wrote", async () => {
		const on = await machine();
		await nextRun(on);
		const note = join(gateHome(on), "here", "notes.log");
		writeFileSync(note, "a person's own\n");
		aged(note, DAYS_AGO);

		await nextRun(on);

		expect(existsSync(note)).toBe(true);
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
		for (const each of old) aged(each, HOURS_AGO);

		await nextRun(on);

		expect(old.filter((each) => existsSync(each))).toEqual([]);
		expect(young.filter((each) => existsSync(each))).toEqual(young);
	});
});
