/**
 * The sweeper outside every host takes the work kept for ended
 * sessions once it is past its days, with this machine's own git and
 * folders, and says each taking whole in its journal and its log.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	noteAsides,
	takeKeptWorkAndLog,
} from "../../../extensions/work-integration/sweep-kept-work.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";
import { removeTree } from "../../../lib/internal/files/remove-tree.ts";
import { unattendedExec } from "../../../lib/internal/sandbox/unattended-exec.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

// The machine's processes can't be read from a test's own namespace on
// every machine, and no test's folder has one working in it.
vi.mock(
	"../../../extensions/work-integration/use-signs.ts",
	async (original) => ({
		...(await original<
			typeof import("../../../extensions/work-integration/use-signs.ts")
		>()),
		useSigns: () => ({ busyAmong: async () => new Set<string>() }),
	}),
);

const DAY = 24 * 60 * 60 * 1000;
const DAYS = SWEEP_NUMBERS.keptWorkDays;
const NOW = Date.parse("2026-12-16T12:00:00.000Z");

/** The stamp a ref put aside `days` before {@link NOW} carries in its name. */
function stampOf(days: number): string {
	return new Date(NOW - days * DAY)
		.toISOString()
		.replace(/[-:]/g, "")
		.replace(/\.\d+Z$/, "Z");
}

let root = "";
let state = "";
let trees = "";
let main = "";
let logged: Record<string, unknown>[] = [];

beforeEach(async () => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "sweep-kept-work-")));
	state = join(root, "work");
	trees = join(state, "trees");
	mkdirSync(join(state, "stranded"), { recursive: true });
	mkdirSync(join(state, "stranded-kept"));
	main = await freshRepo("sweep-kept-work");
	writeFileSync(join(main, "kept.txt"), "as committed\n");
	await git(main, "add", "-A");
	await git(main, "commit", "-qm", "what the tree starts from");
	logged = [];
});

afterEach(() => {
	removeTree(root);
	disposeRepo(main);
});

/** A ref holding an ended tree's work, put aside `days` ago, and its commit. */
async function putAside(name: string, days: number): Promise<string> {
	const tree = await git(main, "rev-parse", "HEAD^{tree}");
	const commit = await git(
		main,
		"commit-tree",
		tree,
		"-p",
		"HEAD",
		"-m",
		`the work of /trees/${name}, put aside`,
	);
	await git(
		main,
		"update-ref",
		`refs/pi-aside/${stampOf(days)}-${name}-0a1b2c3d`,
		commit,
	);
	return commit;
}

/** A folder moved out of a tree set aside, last written `days` ago. */
function movedOut(name: string, days: number): string {
	const folder = join(state, "stranded-kept", name);
	mkdirSync(folder);
	writeFileSync(join(folder, "todo.txt"), "kept");
	const when = new Date(NOW - days * DAY);
	utimesSync(folder, when, when);
	return folder;
}

/** A run on a machine whose first run, which only lists, is behind it. */
const run = async (
	more: Partial<Parameters<typeof takeKeptWorkAndLog>[0]> = {},
): Promise<string[]> => {
	mkdirSync(join(state, "aside-refs"), { recursive: true });
	writeFileSync(join(state, "aside-refs", ".listed"), "");
	return firstRun(more);
};

const firstRun = (
	more: Partial<Parameters<typeof takeKeptWorkAndLog>[0]> = {},
): Promise<string[]> =>
	takeKeptWorkAndLog({
		living: () => ({ living: [] }),
		state,
		trees,
		now: NOW,
		log: (line) => logged.push(line),
		// A test's repository lies where no fence keeps git's settings
		// read-only, so the fenced git a sweep runs refuses it.
		exec: unattendedExec(),
		// No room, whatever machine the cases run on.
		returned: join(root, "no-room"),
		...more,
	});

it("takes a ref and a folder past their days, and says each whole", async () => {
	const old = await putAside("skiff", DAYS + 4);
	const young = await putAside("tern", DAYS - 1);
	const folder = movedOut("osprey-0a1b2c3d", DAYS + 2);
	noteAsides([{ checkout: main }], state);

	const lines = await run();

	const ref = `refs/pi-aside/${stampOf(DAYS + 4)}-skiff-0a1b2c3d`;
	expect(lines).toEqual([
		`took the ref ${ref} in ${main}, at ${old}: it was kept for a session that ended, ${DAYS + 4} days ago, which is past the ${DAYS} days such work is kept, and no hypha it was kept for has a living session here`,
		`took the folder ${folder}: it was kept for a session that ended, ${DAYS + 2} days ago, which is past the ${DAYS} days such work is kept, and no hypha it was kept for has a living session here`,
		`3 pieces of work kept for ended sessions stand, each kept ${DAYS} days from its making; 2 past that; 2 taken this run`,
	]);
	expect(
		await git(main, "for-each-ref", "--format=%(objectname)", "refs/pi-aside/"),
		"the younger ref alone stands",
	).toBe(young);
	expect(existsSync(folder), `${folder} is gone`).toBe(false);
	expect(logged).toEqual([
		{
			keptWork: expect.objectContaining({ stands: 3, due: 2 }),
			keptWorkNotedFromLog: 0,
		},
	]);
});

it("takes nothing on a machine's first run: it names each thing that would go, in its journal and its log, and the run after takes them", async () => {
	const old = await putAside("skiff", DAYS + 4);
	const folder = movedOut("osprey-0a1b2c3d", DAYS + 2);
	noteAsides([{ checkout: main }], state);
	const ref = `refs/pi-aside/${stampOf(DAYS + 4)}-skiff-0a1b2c3d`;

	const lines = await firstRun();

	expect(lines).toEqual([
		`2 pieces of work kept for ended sessions stand, each kept ${DAYS} days from its making; 2 past that; 0 taken this run; this machine's first run of the rule takes none and names what would go, each in sweep.log: the ref ${ref} in ${main}, at ${old}, kept ${DAYS + 4} days; the folder ${folder}, kept ${DAYS + 2} days; a run after this one takes them`,
	]);
	expect(logged).toEqual([
		{
			keptWork: expect.objectContaining({
				took: [],
				listed: [
					expect.objectContaining({ name: `${ref} in ${main}`, commit: old }),
					expect.objectContaining({ name: folder }),
				],
			}),
			keptWorkNotedFromLog: 0,
		},
	]);
	expect(existsSync(folder), `${folder} stands`).toBe(true);

	const next = await firstRun();

	expect(next.slice(0, 2).map((line) => line.slice(0, 13))).toEqual([
		"took the ref ",
		"took the fold",
	]);
	expect(existsSync(folder), `${folder} is gone`).toBe(false);
});

it("lists again where its first run couldn't be marked done, and says so", async () => {
	const folder = movedOut("osprey-0a1b2c3d", DAYS + 2);
	// A folder where the mark's file would stand.
	mkdirSync(join(state, "aside-refs", ".listed"), { recursive: true });

	const lines = await firstRun();
	const again = await firstRun();

	expect(lines).toHaveLength(2);
	expect(lines[1]).toMatch(
		/^couldn't mark this machine's first run of the rule as made \(.+\), so the run after this one lists again and takes none$/,
	);
	expect(again).toEqual(lines);
	expect(existsSync(folder), `${folder} stands`).toBe(true);
});

it("takes a tree a room's arrival put aside, once past its days", async () => {
	const returned = join(root, ".returned");
	const at = NOW - (DAYS + 3) * DAY;
	const tree = join(returned, `skiff.earlier-${at}`);
	mkdirSync(join(tree, ".git"), { recursive: true });
	writeFileSync(join(tree, ".git", "HEAD"), "ref: refs/heads/topic\n");
	utimesSync(join(tree, ".git", "HEAD"), new Date(at), new Date(at));

	const lines = await run({ returned });

	expect(lines).toEqual([
		`took the tree ${tree}: it was kept for a session that ended, ${DAYS + 3} days ago, which is past the ${DAYS} days such work is kept, and no hypha it was kept for has a living session here`,
		`1 piece of work kept for ended sessions stands, each kept ${DAYS} days from its making; 1 past that; 1 taken this run`,
	]);
	expect(existsSync(tree), `${tree} is gone`).toBe(false);
});

it("keeps what a living hypha's tree is named as, and says why", async () => {
	const folder = movedOut("osprey-0a1b2c3d", DAYS + 2);

	const lines = await run({
		living: () => ({
			living: [{ id: "QEST-20261101-AAAAAA", trees: ["/trees/osprey"] }],
		}),
	});

	expect(lines).toEqual([
		`1 piece of work kept for ended sessions stands, each kept ${DAYS} days from its making; 1 past that; 0 taken this run; 1 past it stays (${folder}: QEST-20261101-AAAAAA, which has a living session, lists a tree of its name)`,
	]);
	expect(existsSync(folder), `${folder} stands`).toBe(true);
});

it("says nothing and logs nothing on a machine that keeps none, past its first reading of the log", async () => {
	await run();
	logged = [];

	expect(await run()).toEqual([]);
	expect(logged).toEqual([]);
});

it("says a repository git couldn't list, takes nothing of it, and fails no run", async () => {
	await putAside("skiff", DAYS + 4);
	noteAsides([{ checkout: main }], state);

	const lines = await run({
		exec: async () => ({ code: 128, stdout: "", stderr: "fatal: no" }),
	});

	expect(lines).toEqual([
		`couldn't list the refs that hold ended trees' work in ${main} (fatal: no), so none of them is judged; a run after this one asks again`,
	]);
});

it("judges no ref in a repository the fence's guard won't run git in, and says so", async () => {
	await putAside("skiff", DAYS + 4);
	noteAsides([{ checkout: main }], state);

	const lines = await run({
		exec: unattendedExec(undefined, { fenced: true }),
	});

	expect(lines).toHaveLength(1);
	expect(lines[0]).toMatch(
		/^couldn't list the refs that hold ended trees' work in \S+ \(.*the sandbox doesn't keep read-only.*\), so none of them is judged; a run after this one asks again$/,
	);
	expect(
		await git(main, "for-each-ref", "--format=%(refname)", "refs/pi-aside/"),
		"the ref stands",
	).not.toBe("");
});

it("notes no checkout a sweep named no string for", () => {
	noteAsides([{ checkout: undefined }, {}], state);

	expect(existsSync(join(state, "aside-refs")), "no folder made").toBe(false);
});
