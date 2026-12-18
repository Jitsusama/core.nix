/**
 * A session carried back to a machine it left, where the tree it left
 * still stands, through real git: it wound its branch back while it
 * was away, so the branch here holds commits the one that comes back
 * lacks. Two sessions were refused so on 18 December, after each had
 * quit where it left, and ran on no machine until one was brought
 * back.
 */

import {
	existsSync,
	readdirSync,
	readFileSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type ArrivalLine,
	arrive,
} from "../../../../lib/internal/carry/arrive.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { tellGaveWay } from "../../../../lib/internal/carry/left-here.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { git } from "../../../support/git-fixture.ts";
import { fakeClock, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import * as machines from "./support/machines.ts";

const { bareOrigin, cloneAt, commit, exec, folder, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** The machine the session comes back to, as its carries name their handover. */
const HERE = "osprey";

/** What a tree's line says of a branch that gave way: the ref its old head is kept under. */
const KEPT = /^refs\/pi-aside\/\d{8}T\d{6}Z-left-[0-9a-f]{12}$/;

/** A session on the machine it began on, and what it is carried with. */
interface Away {
	/** Its tree where it began: `~/src/app` on `topic`. */
	readonly tree: string;
	readonly home: string;
	/** The handover folder that machine writes for the hypha. */
	readonly from: string;
}

/** A session with a tree on `topic`, one commit no remote has, nothing uncommitted. */
async function began(): Promise<Away> {
	const origin = await bareOrigin(made);
	const home = folder(made, "leaving");
	const tree = await cloneAt(origin, join(home, "src", "app"));
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { tree, home, from };
}

/** Carries the session from `home`, where it holds `tree`, into `into`. */
async function leaves(home: string, tree: string, into: string) {
	const file = join(folder(made, "sessions"), `2026-11-07_${SESSION}.jsonl`);
	writeFileSync(
		file,
		`${JSON.stringify({ type: "session", id: SESSION, cwd: tree })}\n`,
	);
	await carryAway({
		exec,
		into,
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: tree, file },
		trees: [tree],
	});
}

/** The machine the session comes back to: its home, its records and its notes. */
function landing() {
	const state = folder(made, "state");
	return {
		home: folder(made, "arriving"),
		records: join(state, "cut"),
		notes: join(state, "aside-refs"),
		store: folder(made, "store"),
	};
}

/** Arrives on `here` from `from`, answering whether it was whole and its trees' lines. */
async function arrives(here: ReturnType<typeof landing>, from: string) {
	const said: ArrivalLine[] = [];
	const whole = await arrive({
		exec,
		from,
		session: SESSION,
		home: here.home,
		scratch: scratchOf(from),
		sessions: here.store,
		clock: fakeClock(),
		say: (line) => said.push(line),
		timed: () => {},
		takeNotes: async (_quest, notes) => notes.length,
		trees: join(here.home, "trees"),
		records: here.records,
		inUse: () => undefined,
		leftFrom: join(dirname(from), HERE),
		asideNotes: here.notes,
	});
	return { whole, trees: said.filter((line) => line.kind === "tree") };
}

/** Commits a file in the tree at `tree`, as the session working there would. */
async function commitsIn(tree: string, name: string): Promise<string> {
	await git(tree, "config", "user.email", "test@example.com");
	await git(tree, "config", "user.name", "Test");
	await git(tree, "config", "commit.gpgsign", "false");
	return commit(tree, name, `${name}\n`);
}

/**
 * The session arrives on the landing machine, commits there, is
 * carried back to where it began, and there makes another commit on
 * the one it first left with: so what it comes back with lacks the
 * commit it made on the landing. Answers the landing, its tree there,
 * the commit made there, and the commit it comes back at.
 */
async function wentAndWoundBack() {
	const away = await began();
	await leaves(away.home, away.tree, away.from);
	const here = landing();
	const first = await arrives(here, away.from);
	expect(first.whole, "its first arrival is whole").toBe(true);
	const tree = join(here.home, "src", "app");
	const madeHere = await commitsIn(tree, "here.txt");
	const own = join(dirname(away.from), HERE);
	await leaves(here.home, tree, own);
	const back = await commit(away.tree, "away.txt", "made away\n");
	await leaves(away.home, away.tree, away.from);
	return { away, here, tree, madeHere, back, own };
}

/** Every ref kept aside in the repository of `tree`. */
async function keptRefs(tree: string): Promise<string[]> {
	const listed = await git(
		tree,
		"for-each-ref",
		"--format=%(refname)",
		"refs/pi-aside/",
	);
	return listed === "" ? [] : listed.split("\n");
}

describe("a session carried back to a machine it left", () => {
	it("has the branch it left there give way to the one it comes back with, its old head kept under a ref", async () => {
		const { away, here, tree, madeHere, back } = await wentAndWoundBack();

		const { whole, trees } = await arrives(here, away.from);

		expect(whole, "it arrives whole though it dropped a commit").toBe(true);
		expect(trees).toMatchObject([
			{ did: "fetched", branch: "topic", gaveWay: expect.stringMatching(KEPT) },
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await git(tree, "symbolic-ref", "--short", "HEAD")).toBe("topic");
		const [ref] = await keptRefs(tree);
		expect(ref, "the line names the ref that is kept").toBe(
			trees[0]?.kind === "tree" ? trees[0].gaveWay : undefined,
		);
		expect(await git(tree, "rev-parse", ref ?? "none")).toBe(madeHere);
	});

	it("notes the checkout whose repository keeps the ref, for the sweep that takes it past its days", async () => {
		const { away, here, tree } = await wentAndWoundBack();

		await arrives(here, away.from);

		const notes = readdirSync(here.notes).filter((name) =>
			name.endsWith(".json"),
		);
		expect(
			notes.map((name) =>
				JSON.parse(readFileSync(join(here.notes, name), "utf8")),
			),
		).toEqual([{ checkout: tree }]);
	});

	it("refuses a branch that moved there since the session left, keeping nothing aside", async () => {
		const { away, here, tree } = await wentAndWoundBack();
		const since = await commitsIn(tree, "since.txt");

		const { whole, trees } = await arrives(here, away.from);

		expect(whole, "an arrival with a tree refused is not whole").toBe(false);
		expect(trees).toMatchObject([
			{
				did: "refused",
				why: expect.stringContaining("commits the carried one lacks"),
			},
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(since);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses where the done file this machine wrote names another session", async () => {
		const { away, here, tree, madeHere, own } = await wentAndWoundBack();
		const done = doneFileOf(own, SESSION);
		const said = JSON.parse(readFileSync(done, "utf8"));
		writeFileSync(done, JSON.stringify({ ...said, session: "another" }));

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([{ did: "refused" }]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses where the work tool's records name another session on the tree too", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();
		for (const name of readdirSync(here.records)) {
			if (!name.endsWith(".json")) continue;
			const file = join(here.records, name);
			const record = JSON.parse(readFileSync(file, "utf8"));
			writeFileSync(
				file,
				JSON.stringify({ ...record, sessions: [SESSION, "another"] }),
			);
		}

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([{ did: "refused" }]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses where the records name no tree there", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();

		const { trees } = await arrives(
			{ ...here, records: join(folder(made, "other"), "cut") },
			away.from,
		);

		expect(trees).toMatchObject([{ did: "refused" }]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
	});

	it("refuses a carry that arrived there before, whatever the session left since", async () => {
		const { away, here, tree, own } = await wentAndWoundBack();
		await arrives(here, away.from);
		const since = await commitsIn(tree, "since.txt");
		await leaves(here.home, tree, own);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			{
				did: "refused",
				why: expect.stringContaining("commits the carried one lacks"),
			},
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(since);
		expect(
			await keptRefs(tree),
			"only the first return kept a ref",
		).toHaveLength(1);
	});

	it("refuses a tree it left there with changes that are gone since", async () => {
		const away = await began();
		await leaves(away.home, away.tree, away.from);
		const here = landing();
		await arrives(here, away.from);
		const tree = join(here.home, "src", "app");
		const madeHere = await commitsIn(tree, "here.txt");
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		await leaves(here.home, tree, join(dirname(away.from), HERE));
		unlinkSync(join(tree, "draft.txt"));
		await commit(away.tree, "away.txt", "made away\n");
		await leaves(away.home, away.tree, away.from);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			{
				did: "refused",
				why: expect.stringContaining("commits the carried one lacks"),
			},
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("still refuses a tree it left there with changes never committed", async () => {
		const away = await began();
		await leaves(away.home, away.tree, away.from);
		const here = landing();
		await arrives(here, away.from);
		const tree = join(here.home, "src", "app");
		writeFileSync(join(tree, "draft.txt"), "never added\n");
		await leaves(here.home, tree, join(dirname(away.from), HERE));
		await commit(away.tree, "away.txt", "made away\n");
		await leaves(away.home, away.tree, away.from);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			{ did: "refused", why: expect.stringContaining("changes of its own") },
		]);
		expect(existsSync(join(tree, "draft.txt")), "its file stands").toBe(true);
	});
});

describe("telling a session its branch gave way", () => {
	it("names each tree and the ref its old head is kept under, and how long", () => {
		const root = folder(made, "steer");

		const name = tellGaveWay(root, SESSION, [
			{
				kind: "tree",
				path: "/home/worker/src/app",
				gaveWay: "refs/pi-aside/20261218T053000Z-left-0123456789ab",
			},
			{ kind: "tree", path: "/home/worker/src/other" },
		]);

		expect(name, "a steer was given").toBeDefined();
		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toContain(
			"refs/pi-aside/20261218T053000Z-left-0123456789ab",
		);
		expect(steer?.text).toContain("/home/worker/src/app");
		expect(steer?.text).not.toContain("/home/worker/src/other");
		expect(steer?.text).toMatch(/kept for \d+ days/);
	});

	it("says nothing where no branch gave way", () => {
		const root = folder(made, "steer");

		expect(
			tellGaveWay(root, SESSION, [
				{ kind: "tree", path: "/home/worker/src/app" },
			]),
		).toBeUndefined();
	});
});
