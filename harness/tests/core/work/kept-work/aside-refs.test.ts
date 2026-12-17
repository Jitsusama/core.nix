/**
 * The refs that hold ended trees' work, listed as kept work, against
 * real git: which repositories are read, how each ref is dated and
 * whose it is said to be, and what its taking removes.
 */

import {
	appendFileSync,
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	asideRefsKept,
	noteAsideCheckout,
	notesFromLog,
} from "../../../../lib/core/work/kept-work/aside-refs.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { putAside } from "../../../../lib/core/work/sweep-put-aside.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import { folder } from "../support/borrowed-tree.ts";
import { exec } from "../support/sweep-live.ts";

let top = "";
let notes = "";
let repos: string[] = [];

beforeEach(() => {
	// A folder of its own, which the support removes after the test.
	top = folder("aside-refs");
	notes = join(top, "aside-refs");
});

afterEach(() => {
	for (const repo of repos) disposeRepo(repo);
	repos = [];
});

/** A repository with one commit, and that commit. */
async function repository(): Promise<{ main: string; head: string }> {
	const main = await freshRepo("aside-refs");
	repos.push(main);
	writeFileSync(join(main, "kept.txt"), "as committed\n");
	await git(main, "add", "-A");
	await git(main, "commit", "-qm", "what the tree starts from");
	return { main, head: await git(main, "rev-parse", "HEAD") };
}

/** A commit under `ref` in `main` whose record is `record`, and its id. */
async function asideRef(
	main: string,
	ref: string,
	record: string,
): Promise<string> {
	const tree = await git(main, "rev-parse", "HEAD^{tree}");
	const commit = await git(
		main,
		"commit-tree",
		tree,
		"-p",
		"HEAD",
		"-m",
		record,
	);
	await git(main, "update-ref", ref, commit);
	return commit;
}

const RECORD = [
	"the work of /trees/skiff, put aside",
	"",
	"pi's sweep removed this ended worktree on 2026-11-10T08:00:00.000Z.",
	"It was kept until then because it held a change nobody committed.",
].join("\n");

it("lists each ref of a noted repository by name, commit and the moment its name carries", async () => {
	const { main } = await repository();
	const ref = "refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d";
	const commit = await asideRef(main, ref, RECORD);
	noteAsideCheckout(notes, main);

	const { things, unread } = await asideRefsKept(notes, exec);

	expect(unread).toEqual([]);
	expect(things).toHaveLength(1);
	expect(things[0]).toMatchObject({
		kind: "ref",
		name: `${ref} in ${main}`,
		commit,
		madeAt: Date.parse("2026-11-10T08:00:00Z"),
	});
	expect(things[0]?.hyphae, "its record names no hypha").toBeUndefined();
});

it("says the hyphae a record says claimed the tree, in the word it was written by, and where it names more than it lists", async () => {
	const { main } = await repository();
	const claimed = (quests: string, word = "hypha") =>
		`${RECORD}\nA ${word} claimed it${quests}, and its work went aside because its node said the claim was spent.\nIt stood on topic, at abc.`;
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-a-00000001",
		claimed(" (QEST-20261101-AAAAAA, QEST-20261102-BBBBBB)"),
	);
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-b-00000002",
		claimed(" (QEST-20261101-AAAAAA, 3 more)"),
	);
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-c-00000003",
		claimed(""),
	);
	// A record written before the harness said hypha: read as naming
	// nobody, its ref would go by its age while its hypha's session lives.
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-d-00000004",
		claimed(" (QEST-20261101-AAAAAA)", "quest"),
	);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);

	expect(
		things.map(({ hyphae, hyphaeMore }) => ({ hyphae, hyphaeMore })),
	).toEqual([
		{
			hyphae: ["QEST-20261101-AAAAAA", "QEST-20261102-BBBBBB"],
			hyphaeMore: undefined,
		},
		{ hyphae: ["QEST-20261101-AAAAAA"], hyphaeMore: true },
		{ hyphae: [], hyphaeMore: true },
		{ hyphae: ["QEST-20261101-AAAAAA"], hyphaeMore: undefined },
	]);
});

it("reads what a real putting aside wrote: its moment, its commit and the hyphae it says claimed the tree", async () => {
	const { main } = await repository();
	const tree = `${main}-skiff`;
	repos.push(tree);
	await git(main, "worktree", "add", "-q", "-b", "skiff", tree);
	writeFileSync(join(tree, "kept.txt"), "changed and never committed\n");
	const now = Date.parse("2026-11-10T08:00:00Z");
	const put = await putAside(exec, {
		tree,
		gitDir: await git(tree, "rev-parse", "--absolute-git-dir"),
		main,
		path: tree,
		why: "it holds uncommitted changes",
		stillSince: Date.now() + 24 * 60 * 60 * 1000,
		now,
		claim: {
			quests: ["QEST-20261101-AAAAAA", "QEST-20261102-BBBBBB"],
			by: "its node said the claim was spent",
		},
	});
	if ("kept" in put) throw new Error(`kept: ${put.kept}`);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);

	expect(things).toHaveLength(1);
	expect(things[0]).toMatchObject({
		name: `${put.ref} in ${main}`,
		commit: put.commit,
		madeAt: now,
		hyphae: ["QEST-20261101-AAAAAA", "QEST-20261102-BBBBBB"],
	});
	expect(things[0]?.hyphaeMore, "every hypha it names is listed").toBe(
		undefined,
	);
	expect(
		await git(main, "log", "-1", "--format=%B", put.ref),
		"whoever reads the record is told how long it is kept",
	).toContain(
		`pi's sweep deletes it itself ${SWEEP_NUMBERS.keptWorkDays} days after it was made, once no hypha\nnamed above has a session living on that machine.`,
	);
});

it("reads a real putting aside of a tree nobody claimed as naming nobody, its record saying its days alone", async () => {
	const { main } = await repository();
	const tree = `${main}-tern`;
	repos.push(tree);
	await git(main, "worktree", "add", "-q", "-b", "tern", tree);
	writeFileSync(join(tree, "kept.txt"), "changed and never committed\n");
	const put = await putAside(exec, {
		tree,
		gitDir: await git(tree, "rev-parse", "--absolute-git-dir"),
		main,
		path: tree,
		why: "it holds uncommitted changes",
		stillSince: Date.now() + 24 * 60 * 60 * 1000,
		now: Date.parse("2026-11-10T08:00:00Z"),
	});
	if ("kept" in put) throw new Error(`kept: ${put.kept}`);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);

	expect(things[0]?.hyphae, "it names no hypha").toBeUndefined();
	expect(things[0]?.hyphaeMore, "and none unlisted").toBeUndefined();
	expect(await git(main, "log", "-1", "--format=%B", put.ref)).toMatch(
		new RegExp(
			`^pi's sweep deletes it itself ${SWEEP_NUMBERS.keptWorkDays} days after it was made\\.$`,
			"m",
		),
	);
});

it("keeps a ref whose record names what is no hypha's id, as one whose hyphae can't be read", async () => {
	const { main } = await repository();
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-a-00000001",
		`${RECORD}\nA quest claimed it (QEST-20261101-AAAAAA, somebody's), and its work went aside because its node said so.`,
	);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);

	expect(things[0]).toMatchObject({
		hyphae: ["QEST-20261101-AAAAAA"],
		hyphaeMore: true,
	});
});

it("dates a ref whose name carries no moment as no number, which stays", async () => {
	const { main } = await repository();
	await asideRef(main, "refs/pi-aside/by-hand", RECORD);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);

	expect(things[0]?.madeAt).toBeNaN();
});

it("deletes the ref it takes, and leaves the commit and every other ref", async () => {
	const { main, head } = await repository();
	const gone = "refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d";
	const stays = "refs/pi-aside/20261111T080000Z-tern-0a1b2c3d";
	const commit = await asideRef(main, gone, RECORD);
	await asideRef(main, stays, RECORD);
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);
	await things.find((one) => one.name.startsWith(gone))?.take();

	expect(await git(main, "for-each-ref", "--format=%(refname)")).toBe(
		["refs/heads/main", stays].join("\n"),
	);
	expect(await git(main, "cat-file", "-t", commit), "named again by hand").toBe(
		"commit",
	);
	expect(await git(main, "rev-parse", "HEAD")).toBe(head);
});

it("won't take a ref that names another commit by then", async () => {
	const { main } = await repository();
	const ref = "refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d";
	await asideRef(main, ref, RECORD);
	noteAsideCheckout(notes, main);
	const { things } = await asideRefsKept(notes, exec);
	const moved = await asideRef(main, ref, `${RECORD}\nwritten again`);

	await expect(things[0]?.take()).rejects.toThrow();

	expect(await git(main, "rev-parse", ref), "the ref stands").toBe(moved);
});

it("drops the note of a repository that holds no such ref, and of a checkout gone from a folder that stands", async () => {
	const { main } = await repository();
	noteAsideCheckout(notes, main);
	noteAsideCheckout(notes, join(top, "gone"));

	const read = await asideRefsKept(notes, exec);

	expect(read).toMatchObject({ things: [], unread: [] });
	expect([...read.dropped].sort()).toEqual([main, join(top, "gone")].sort());
	expect(readdirSync(notes).filter((name) => name.endsWith(".json"))).toEqual(
		[],
	);
});

it("keeps the note of a checkout whose folder is gone with the one it lay in, as a disk away is", async () => {
	noteAsideCheckout(notes, join(top, "unmounted", "repo"));

	const read = await asideRefsKept(notes, exec);

	expect(read).toMatchObject({ things: [], unread: [], dropped: [] });
	expect(
		readdirSync(notes).filter((name) => name.endsWith(".json")),
		"looked for again next run",
	).toHaveLength(1);
});

it("marks each ref of a repository no run has read to be listed first, until that run is said", async () => {
	const { main } = await repository();
	await asideRef(main, "refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d", RECORD);
	noteAsideCheckout(notes, main);

	const first = await asideRefsKept(notes, exec);

	expect(first.things[0]?.listsFirst, "at its first reading").toBe(true);
	// A run that names nothing leaves the repository unread.
	const again = await asideRefsKept(notes, exec);
	expect(again.things[0]?.listsFirst, "still, with no run said").toBe(true);

	again.named();
	const after = await asideRefsKept(notes, exec);

	expect(after.things[0]?.listsFirst, "once a run named it").toBeUndefined();
	// Noting it again, as a later putting aside does, unsays nothing.
	noteAsideCheckout(notes, main);
	expect(
		(await asideRefsKept(notes, exec)).things[0]?.listsFirst,
		"after a later note",
	).toBeUndefined();
});

it("writes again a note a write cut short left naming nothing", async () => {
	const { main } = await repository();
	await asideRef(main, "refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d", RECORD);
	noteAsideCheckout(notes, main);
	const [note = ""] = readdirSync(notes).filter((name) =>
		name.endsWith(".json"),
	);
	writeFileSync(join(notes, note), "");
	expect((await asideRefsKept(notes, exec)).things, "unread so").toEqual([]);

	noteAsideCheckout(notes, main);

	expect(JSON.parse(readFileSync(join(notes, note), "utf8"))).toEqual({
		checkout: main,
	});
	expect((await asideRefsKept(notes, exec)).things).toHaveLength(1);
});

it("takes a symbolic ref laid among them and never the branch it names", async () => {
	const { main, head } = await repository();
	const laid = "refs/pi-aside/20261110T080000Z-laid-0a1b2c3d";
	await git(main, "symbolic-ref", laid, "refs/heads/main");
	noteAsideCheckout(notes, main);

	const { things } = await asideRefsKept(notes, exec);
	await things[0]?.take()?.catch(() => undefined);

	expect(await git(main, "rev-parse", "refs/heads/main"), "the branch").toBe(
		head,
	);
});

it("judges no ref of a repository whose list can't be parted whole, and says so", async () => {
	const { main } = await repository();
	// A record holding the byte the fields are parted by, before the
	// line that names who claimed it: cut there it would name nobody.
	await asideRef(
		main,
		"refs/pi-aside/20261110T080000Z-skiff-0a1b2c3d",
		"the work of /trees/ski\x1fff, put aside\n\nA quest claimed it (QEST-20261101-AAAAAA), and its work went aside because its node ended.",
	);
	await asideRef(main, "refs/pi-aside/20261111T080000Z-tern-0a1b2c3d", RECORD);
	noteAsideCheckout(notes, main);

	const read = await asideRefsKept(notes, exec);

	expect(read.things, "none of them").toEqual([]);
	expect(read.unread).toEqual([
		{
			checkout: main,
			why: "git's list of them can't be parted whole into refs",
		},
	]);
});

it("keeps the note and says why where git couldn't list a repository", async () => {
	const { main } = await repository();
	noteAsideCheckout(notes, main);
	const failing: Exec = async () => ({
		code: 124,
		stdout: "",
		stderr: "cut off by its clock",
	});

	expect(await asideRefsKept(notes, failing)).toMatchObject({
		things: [],
		unread: [{ checkout: main, why: "cut off by its clock" }],
		dropped: [],
	});
	expect(
		readdirSync(notes).filter((name) => name.endsWith(".json")),
		"read again next run",
	).toHaveLength(1);
});

it("lists nothing where no note was ever written", async () => {
	expect(await asideRefsKept(notes, exec)).toMatchObject({
		things: [],
		unread: [],
	});
	expect(existsSync(notes), "and makes no folder").toBe(false);
});

it("notes once each checkout the sweep's log says work was put aside in, and reads the log once", async () => {
	const log = join(top, "sweep.log");
	const line = (asideIn: string) =>
		`${JSON.stringify({
			at: "2026-12-10T00:00:00.000Z",
			taken: [
				{ path: "/trees/skiff", aside: "refs/pi-aside/x", asideIn },
				{ path: "/trees/tern" },
			],
		})}\n`;
	writeFileSync(log, line("/src/kestrel") + line("/src/osprey"));
	appendFileSync(log, line("/src/kestrel"));
	appendFileSync(log, '{"taken":[{"asideIn":"/src/cut-sho');

	expect(await notesFromLog(notes, log)).toBe(2);
	appendFileSync(log, `\n${line("/src/later")}`);
	expect(await notesFromLog(notes, log), "read before").toBeUndefined();

	expect(
		readdirSync(notes).filter((name) => name.endsWith(".json")),
	).toHaveLength(2);
});

it("reads a log that isn't there as naming nothing, once", async () => {
	mkdirSync(notes);

	expect(await notesFromLog(notes, join(top, "none.log"))).toBe(0);
	expect(await notesFromLog(notes, join(top, "none.log"))).toBeUndefined();
});

it.skipIf(process.getuid?.() === 0)(
	"leaves no mark where the log can't be read, so the next run reads it",
	async () => {
		const log = join(top, "sweep.log");
		writeFileSync(
			log,
			`${JSON.stringify({ taken: [{ asideIn: "/src/kestrel" }] })}\n`,
		);
		chmodSync(log, 0o000);

		await expect(notesFromLog(notes, log)).rejects.toThrow();

		chmodSync(log, 0o600);
		expect(await notesFromLog(notes, log), "read the run after").toBe(1);
	},
);
