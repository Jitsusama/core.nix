/**
 * What the merge gates' store keeps of the commits it names, and for
 * how long (scripts/gate-store-kept.sh). Each fetch a gate makes writes
 * a ref of the store's own for the commit it brought, and until
 * 16 December 2026 none was ever taken away and nothing collected the
 * store, so every head a room ever judged stayed in it whole. The gate
 * that writes them takes them away as its own work ends: a commit no
 * gate has named in fourteen days goes, never one the run itself names,
 * and what no commit still holds is collected once in a day. A commit
 * that goes is fetched again by the gate next asked for it.
 *
 * The functions are run as the gates source them, on a store made
 * here, and one gate is run whole for what it names as it reads.
 * merge-gate.sh calling the tidy as it ends is merge-gate.test.ts's.
 */

import { execFile, execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import { isRecord } from "../../lib/internal/record.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { freshRepo, git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs them from their paths below.
import "../../scripts/gate-objects.sh";
import "../../scripts/gate-store-kept.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a room is the commit's own, which the case
// that runs a gate commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import {
	answer,
	change,
	gateHome,
	program,
	machine as room,
} from "./support/room-gates.ts";

const run = promisify(execFile);
const SCRIPTS = scriptsAtTop();
/** What every gate sources, which sources the store's keeping in turn. */
const OBJECTS = join(SCRIPTS, "gate-objects.sh");
const LENT_GATE = join(SCRIPTS, "lent-check-gate.sh");

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A gates' home under a state folder of its own, and a repository to fetch from. */
interface Kept {
	readonly state: string;
	readonly home: string;
	readonly store: string;
	readonly repo: string;
}

/**
 * A store as a gate's first run made it `madeAgo` before now, days by
 * default, holding nothing yet.
 */
async function kept(madeAgo = 5 * DAY_MS): Promise<Kept> {
	const state = folder(made, "state");
	const home = join(state, "pi", "agentic-harness.pi", "merge-gate");
	const store = join(home, "objects.git");
	mkdirSync(home, { recursive: true });
	await git(home, "init", "-q", "--bare", store);
	aged(join(store, "HEAD"), madeAgo);
	const repo = await freshRepo("gate-store");
	made.push(repo);
	return { state, home, store, repo };
}

/** The file whose text only the commit `name` holds. */
const fileOf = (name: string): string => `${name}.txt`;

/**
 * A commit of its own on main, named `name`, fetched into the store
 * under the ref a gate's fetch writes, and nowhere named yet.
 */
async function held(on: Kept, name: string): Promise<string> {
	await git(on.repo, "checkout", "-q", "-B", name, "main");
	writeFileSync(join(on.repo, fileOf(name)), `${name}\n`);
	await git(on.repo, "add", fileOf(name));
	await git(on.repo, "commit", "-q", "-m", name);
	const id = await git(on.repo, "rev-parse", "HEAD");
	const to = `+refs/heads/${name}:refs/gate/commits/${id}`;
	await git(on.store, "fetch", "-q", "--no-tags", on.repo, to);
	return id;
}

/** Sets `path` as last written `ago` before now. */
function aged(path: string, ago: number): void {
	const then = new Date(Date.now() - ago);
	utimesSync(path, then, then);
}

/** How long ago `path` was last written. */
const age = (path: string): number => Date.now() - statSync(path).mtimeMs;

/** Where the store keeps when a gate last named the commit `id`. */
const stamp = (on: Kept, id: string): string => join(on.home, "named", id);

/** Says the commit `id` was last named by a gate `ago` before now. */
function named(on: Kept, id: string, ago: number): void {
	mkdirSync(dirname(stamp(on, id)), { recursive: true });
	writeFileSync(stamp(on, id), "");
	aged(stamp(on, id), ago);
}

/** The commits the store names by a ref, sorted. */
async function refs(on: Kept): Promise<string[]> {
	const said = await git(
		on.store,
		"for-each-ref",
		"--format=%(refname:lstrip=3)",
		"refs/gate/commits",
	);
	return said.split("\n").filter(Boolean).sort();
}

/** The commits the store keeps a stamp for, sorted. */
const stamps = (on: Kept): string[] =>
	readdirSync(join(on.home, "named")).sort();

/** Whether the store holds the object `id`. */
async function holds(on: Kept, id: string): Promise<boolean> {
	try {
		await git(on.store, "cat-file", "-e", id);
		return true;
	} catch {
		// Git ends 1, saying nothing, for an object it doesn't hold.
		return false;
	}
}

/** The blob only the commit `name` holds, which goes when that commit is collected. */
const blobOf = (on: Kept, name: string): Promise<string> =>
	git(on.repo, "rev-parse", `${name}:${fileOf(name)}`);

/** Sets every object the store holds as written `ago` before now. */
function objectsAged(on: Kept, ago: number): void {
	const walk = (at: string): void => {
		for (const entry of readdirSync(at, { withFileTypes: true })) {
			const path = join(at, entry.name);
			if (entry.isDirectory()) walk(path);
			else aged(path, ago);
		}
	};
	walk(join(on.store, "objects"));
}

/** A blob no commit holds, written into the store `ago` before now. */
function strayBlob(on: Kept, text: string, ago: number): string {
	const id = execFileSync(
		"git",
		["--git-dir", on.store, "hash-object", "-w", "--stdin"],
		{ input: text, encoding: "utf8" },
	).trim();
	aged(join(on.store, "objects", id.slice(0, 2), id.slice(2)), ago);
	return id;
}

/**
 * What bash answers running `body` with the gates' scripts sourced as a
 * gate sources them, under a gate's own settings, `words` its
 * arguments.
 */
async function sourced(
	on: Kept,
	body: string,
	words: string[],
	given: NodeJS.ProcessEnv = {},
): Promise<{ code: number; said: string }> {
	const script = `set -euo pipefail; source "$1"; shift; ${body}`;
	try {
		const { stdout, stderr } = await run(
			"bash",
			["-c", script, "gate", OBJECTS, ...words],
			{ env: { ...process.env, XDG_STATE_HOME: on.state, ...given } },
		);
		return { code: 0, said: stdout + stderr };
	} catch (error) {
		if (!isRecord(error)) throw error;
		const { code, stdout, stderr } = error;
		return {
			code: typeof code === "number" ? code : -1,
			said: `${typeof stdout === "string" ? stdout : ""}${typeof stderr === "string" ? stderr : ""}`,
		};
	}
}

/** The store tidied as merge-gate.sh tidies it, by a run that named nothing. */
const tidied = (
	on: Kept,
	given: NodeJS.ProcessEnv = {},
): Promise<{ code: number; said: string }> =>
	sourced(on, "gate_store_kept merge-gate", [], given);

/** A gate naming `id` as it is about to read whether the store holds it. */
const gateNames = (
	on: Kept,
	id: string,
): Promise<{ code: number; said: string }> =>
	sourced(on, 'gate_named "$1"', [id]);

describe("what the gates' store keeps of the commits it names", () => {
	it("takes a commit no gate has named in fourteen days and keeps one named since, saying both counts and listing what goes", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		const head = await held(on, "asked");
		const old = await held(on, "old");
		const recent = await held(on, "recent");
		named(on, main, MINUTE_MS);
		named(on, head, MINUTE_MS);
		named(on, old, 15 * DAY_MS);
		named(on, recent, 13 * DAY_MS);

		const answered = await tidied(on);

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([main, head, recent].sort());
		expect(stamps(on)).toEqual([main, head, recent].sort());
		const went = join(on.home, "dropped");
		expect(answered.said).toContain(
			`merge-gate: the gates' store names 4 commit(s), and 1 of them no gate has named in 14 days: each goes, listed in ${went}`,
		);
		expect(readFileSync(went, "utf8")).toBe(`${old}\n`);
	});

	it("says so where every commit was named in the fourteen days, and takes none", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		named(on, main, 13 * DAY_MS);

		const answered = await tidied(on);

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([main]);
		expect(answered.said).toContain(
			"merge-gate: the gates' store names 1 commit(s), each named by a gate in the last 14 days, so none goes",
		);
		expect(
			existsSync(join(on.home, "dropped")),
			"a list of what went, with nothing gone",
		).toBe(false);
	});

	// A run's naming writes the commit's file anew, which alone would keep
	// it; the file is set back here, as where it couldn't be written, to
	// show the run keeps what it named whatever the file says.
	it("never takes a commit the run itself named, whatever its file says", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		const head = await held(on, "asked");
		const other = await held(on, "other");
		named(on, other, 40 * DAY_MS);

		const answered = await sourced(
			on,
			'for id; do gate_named "$id"; touch -d "40 days ago" "$gate_named_in/$id"; done; gate_store_kept merge-gate',
			[main, head],
		);

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([main, head].sort());
		expect(answered.said).toContain("3 commit(s), and 1 of them");
	});

	it("keeps a commit another gate has named again since, and forgets one named and never held", async () => {
		const on = await kept();
		const again = await held(on, "again");
		named(on, again, 40 * DAY_MS);
		const never = "c".repeat(40);
		named(on, never, 40 * DAY_MS);

		const naming = await gateNames(on, again);
		const answered = await tidied(on);

		expect(naming.code, naming.said).toBe(0);
		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([again]);
		expect(stamps(on)).toEqual([again]);
		expect(age(stamp(on, again))).toBeLessThan(HOUR_MS);
	});

	it("counts a commit held before any was named from when its ref was written", async () => {
		const on = await kept();
		const old = await held(on, "old");
		const recent = await held(on, "recent");
		const at = (id: string): string =>
			join(on.store, "refs", "gate", "commits", id);
		aged(at(old), 15 * DAY_MS);
		aged(at(recent), 3 * DAY_MS);

		const answered = await tidied(on);

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([recent]);
		expect(age(stamp(on, recent))).toBeGreaterThan(2 * DAY_MS);
	});

	it("counts one whose ref git has packed since from when the pack was written", async () => {
		const on = await kept();
		const first = await held(on, "first");
		const second = await held(on, "second");
		await git(on.store, "pack-refs", "--all");
		aged(join(on.store, "packed-refs"), 3 * DAY_MS);

		const young = await tidied(on);
		const stood = await refs(on);
		aged(stamp(on, first), 15 * DAY_MS);
		const answered = await tidied(on);

		expect(young.code, young.said).toBe(0);
		expect(stood).toEqual([first, second].sort());
		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([second]);
	});

	it("takes nothing where git can't take a ref, having said the count, and fails no gate", async () => {
		const on = await kept();
		const old = await held(on, "old");
		named(on, old, 15 * DAY_MS);
		const bin = folder(made, "bin");
		const real = execFileSync("bash", ["-c", "command -v git"], {
			encoding: "utf8",
		}).trim();
		program(
			bin,
			"git",
			`for word; do [[ $word != update-ref ]] || { echo "fatal: the disk is full" >&2; exit 128; }; done\nexec "${real}" "$@"`,
		);

		const answered = await tidied(on, {
			PATH: `${bin}:${process.env.PATH ?? ""}`,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([old]);
		expect(stamps(on)).toEqual([old]);
		expect(answered.said).toContain("1 of them no gate has named in 14 days");
		expect(answered.said).toContain("fatal: the disk is full");
		expect(answered.said).toContain(
			"merge-gate: git couldn't take them from the store, so each stays",
		);
	});

	it("leaves the store as it is while another gate holds its lock, saying so", async () => {
		const on = await kept();
		const old = await held(on, "old");
		named(on, old, 15 * DAY_MS);

		const answered = await sourced(
			on,
			`flock "$gate_home/objects.lock" bash -c 'set -euo pipefail; source "$1"; gate_store_kept merge-gate' gate "$1"`,
			[OBJECTS],
		);

		expect(answered.code, answered.said).toBe(0);
		expect(await refs(on)).toEqual([old]);
		expect(answered.said).toContain(
			"merge-gate: another gate holds the store's lock, so this one leaves the store as it is",
		);
	});
});

describe("what the gates' store is collected of", () => {
	it("collects what no commit it names holds, and once in a day at the most", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		const old = await held(on, "old");
		named(on, main, MINUTE_MS);
		named(on, old, 15 * DAY_MS);
		objectsAged(on, 2 * DAY_MS);
		const gone = await blobOf(on, "old");

		const first = await tidied(on);

		expect(first.code, first.said).toBe(0);
		expect(first.said).toContain("merge-gate: the gates' store is collected");
		expect(await holds(on, gone), "the commit taken, collected").toBe(false);
		expect(await holds(on, main), "the commit named, held").toBe(true);

		const stray = strayBlob(on, "left by a gate long ended\n", 2 * DAY_MS);
		const sameDay = await tidied(on);

		expect(sameDay.code, sameDay.said).toBe(0);
		expect(sameDay.said).not.toContain("collected");
		expect(await holds(on, stray), "within the day").toBe(true);

		aged(join(on.home, "collected"), 25 * HOUR_MS);
		const nextDay = await tidied(on);

		expect(nextDay.code, nextDay.said).toBe(0);
		expect(await holds(on, stray), "a day on").toBe(false);
	});

	it("leaves what a gate wrote in the last day, which a run under way may still read", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		named(on, main, MINUTE_MS);
		const fresh = strayBlob(on, "a run's own, an hour old\n", HOUR_MS);

		const answered = await tidied(on);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			"merge-gate: the gates' store is collected",
		);
		expect(await holds(on, fresh), "the run's own, an hour old").toBe(true);
	});

	it("counts a store never collected from when it was made, so a new one waits its day", async () => {
		const on = await kept(HOUR_MS);
		const main = await held(on, "landed");
		named(on, main, MINUTE_MS);
		const stray = strayBlob(on, "left by a gate long ended\n", 2 * DAY_MS);

		const answered = await tidied(on);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).not.toContain("collected");
		expect(await holds(on, stray), "in the store's first day").toBe(true);
		expect(age(join(on.home, "collected"))).toBeGreaterThan(HOUR_MS / 2);

		aged(join(on.home, "collected"), 25 * HOUR_MS);
		const nextDay = await tidied(on);

		expect(nextDay.code, nextDay.said).toBe(0);
		expect(await holds(on, stray), "a day on").toBe(false);
	});

	it("collects nothing while a gate fetches a commit it has named", async () => {
		const on = await kept();
		const main = await held(on, "landed");
		named(on, main, MINUTE_MS);
		const stray = strayBlob(on, "left by a gate long ended\n", 2 * DAY_MS);
		const fetching = "d".repeat(40);
		const naming = await gateNames(on, fetching);

		const during = await tidied(on);

		expect(naming.code, naming.said).toBe(0);
		expect(during.code, during.said).toBe(0);
		expect(during.said).toContain(
			"merge-gate: a gate is fetching a commit it named, so the gates' store is collected at a later run",
		);
		expect(await holds(on, stray), "while it fetches").toBe(true);

		aged(stamp(on, fetching), 181 * MINUTE_MS);
		const after = await tidied(on);

		expect(after.code, after.said).toBe(0);
		expect(await holds(on, stray), "once no fetch is that old").toBe(false);
	});
});

describe("a gate naming what it reads of the store", () => {
	it("names its main and its head as it reads them, and again each time it finds them held", async () => {
		const on = await room(made);
		const sha = await change(on, "lib/tidy.ts");
		const main = await git(on.checkout, "rev-parse", "origin/main");
		const at = (id: string): string => join(gateHome(on), "named", id);

		const first = await answer(on, LENT_GATE, sha);

		expect(first.code, first.said).toBe(0);
		expect(readdirSync(join(gateHome(on), "named")).sort()).toEqual(
			[main, sha].sort(),
		);

		aged(at(main), 20 * DAY_MS);
		aged(at(sha), 20 * DAY_MS);
		const second = await answer(on, LENT_GATE, sha);

		expect(second.code, second.said).toBe(0);
		expect(age(at(main)), "main, named again").toBeLessThan(HOUR_MS);
		expect(age(at(sha)), "the head, named again").toBeLessThan(HOUR_MS);
	});
});
