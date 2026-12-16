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
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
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
/** The line a log of another origin's run opens with. */
const ELSEWHERE = "gate-here: a run for origin /elsewhere/origin.git\n";

/** The machine's own git, which a stand-in on a room's PATH hands on to. */
function realGit(): string {
	return execFileSync("bash", ["-c", "command -v git"], {
		encoding: "utf8",
	}).trim();
}

/**
 * Puts a git on `on`'s PATH that does `first` when asked for every
 * branch of origin's, as the sweep asks, and is the machine's own git
 * otherwise.
 */
function askedForBranches(on: Machine, first: string): void {
	program(
		on.bin,
		"git",
		`for word; do [[ $word != --heads ]] || ${first}; done\nexec "${realGit()}" "$@"`,
	);
}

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

/**
 * Lays a log named `name` under the gate's home as though last written
 * `ago` before now, holding `text`, and gives where it is.
 */
function laid(on: Machine, name: string, text: string, ago: number): string {
	const here = join(gateHome(on), "here");
	mkdirSync(here, { recursive: true });
	writeFileSync(join(here, name), text);
	aged(join(here, name), ago);
	return join(here, name);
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

/**
 * Runs the gate once more, on a change of its own that passes, and
 * gives its commit with all the gate said.
 */
async function nextRun(on: Machine): Promise<{ sha: string; said: string }> {
	const sha = await change(on, "lib/tidy.ts");
	const answered = await answer(on, LENT_GATE, sha);
	expect(answered.code, answered.said).toBe(0);
	return { sha, said: answered.said };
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
		// Main's commit takes its log whatever origin the log names, as a
		// net's run names a stand-in for the commits main holds.
		laid(on, `${landed}.test-host.log`, ELSEWHERE, 4 * HOUR_MS);
		await pushed(on, "main");

		const next = await nextRun(on);

		expect(logs(on)).toEqual([named(standing), named(next.sha)].sort());
	});

	it("takes none under three hours old, and a standing head's only past a week", async () => {
		const on = await machine();
		const young = await refused(on, 2 * HOUR_MS);
		const sixDays = await refused(on, 6 * DAY_MS, "left/six");
		await refused(on, 8 * DAY_MS, "left/eight");

		const next = await nextRun(on);

		expect(logs(on)).toEqual(
			[named(young), named(sixDays), named(next.sha)].sort(),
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
			askedForBranches(on, ends);

			await nextRun(on);

			expect(logs(on)).toContain(named(sha));
		},
	);

	it("spares a log another gate began again while origin was asked, and takes one left as it was", async () => {
		const on = await machine();
		const begun = await refused(on, 4 * HOUR_MS);
		await refused(on, 5 * HOUR_MS);
		askedForBranches(on, `touch "${logOf(on, begun)}"`);

		const next = await nextRun(on);

		expect(logs(on)).toEqual([named(begun), named(next.sha)].sort());
	});

	// A net's kept run names a bare copy of its own clone as its origin,
	// and the gates of every checkout of an account share one home. A
	// head of this origin's that moved has origin asked for its branches,
	// so only the origin each file names spares the rest.
	it("judges a log by the branches of the origin it was run for alone, and leaves a file no gate wrote", async () => {
		const on = await machine();
		const moved = await refused(on, 4 * HOUR_MS);
		const others = named("a".repeat(40));
		const unnamed = named("b".repeat(40));
		// Another origin's run of the commit this origin names no more.
		const shared = `${moved}.test-host.log`;
		laid(on, others, ELSEWHERE, 4 * HOUR_MS);
		laid(on, unnamed, "a run of before origins were named\n", 4 * HOUR_MS);
		laid(on, shared, ELSEWHERE, 4 * HOUR_MS);
		laid(on, "notes.log", "a person's own\n", 8 * DAY_MS);
		laid(on, named("c".repeat(40)), ELSEWHERE, 8 * DAY_MS);

		const next = await nextRun(on);

		expect(logs(on)).toEqual(
			[others, unnamed, shared, "notes.log", named(next.sha)].sort(),
		);
	});

	// Git reads no sign-in off a file:// address, so one stands in here
	// for the https address that holds a token.
	it("opens a run's log with its origin, less the sign-in its address holds, and knows that log for its own", async () => {
		const on = await machine();
		const at = (await git(on.checkout, "remote", "get-url", "origin")).trim();
		const signedIn = `file://tern:secret@${at}`;
		await git(on.checkout, "remote", "set-url", "origin", signedIn);
		// A head on no branch, whose log goes only as this origin's own.
		await refused(on, 4 * HOUR_MS);

		const next = await nextRun(on);

		expect(readFileSync(logOf(on, next.sha), "utf8").split("\n")[0]).toBe(
			`gate-here: a run for origin file://${at}`,
		);
		expect(logs(on)).toEqual([named(next.sha)]);
	});

	// Where the tests run as root every file opens, and this proves nothing.
	it("keeps a log it can't read, and says nothing of it", async () => {
		const on = await machine();
		const unread = named("d".repeat(40));
		chmodSync(laid(on, unread, "another account's\n", 4 * HOUR_MS), 0);

		const next = await nextRun(on);

		expect(next.said).not.toContain(unread);
		expect(logs(on)).toEqual([unread, named(next.sha)].sort());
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
