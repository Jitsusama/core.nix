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
import { asideRefsKept } from "../../../../lib/core/work/kept-work/aside-refs.ts";
import {
	type ArrivalLine,
	type Arriving,
	arrive,
} from "../../../../lib/internal/carry/arrive.ts";
import {
	doneFileOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { landsRefusals } from "../../../../lib/internal/carry/lands.ts";
import { tellGaveWay } from "../../../../lib/internal/carry/left-here.ts";
import { gitIn } from "../../../../lib/internal/carry/origin-view.ts";
import { standOnBranch } from "../../../../lib/internal/carry/settle-tree.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	fakeClock,
	leavesFrom,
	QUEST,
	SESSION,
	scratchOf,
} from "./support/arriving.ts";
import * as machines from "./support/machines.ts";

const { bareOrigin, cloneAt, commit, exec, folder, removeAll } = machines;

const made: string[] = [];
afterEach(() => removeAll(made));

/** The machine the session comes back to, as its carries name their handover. */
const HERE = "osprey";

/** When each arrival of a test keeps a ref, and how a ref's name carries it. */
const NOW = Date.UTC(2026, 11, 18, 5, 30, 0);
const STAMPED = "20261218T053000Z";

/** The ref a branch that stood at `commit` is kept under by an arrival at {@link NOW}. */
const keptAs = (commit: string) =>
	`refs/pi-aside/${STAMPED}-left-${commit.slice(0, 12)}`;

/** Where the work tool cuts trees, under a home. */
const TREES = "trees";

/** A session on the machine it began on, and what it is carried with. */
interface Away {
	readonly origin: string;
	/** Its tree where it began, on `topic`. */
	readonly tree: string;
	readonly home: string;
	/** The handover folder that machine writes for the hypha. */
	readonly from: string;
}

/**
 * A session with a tree on `topic` at `place` under its home, one
 * commit no remote has, nothing uncommitted.
 */
async function began(place = join("src", "app")): Promise<Away> {
	const origin = await bareOrigin(made);
	const home = folder(made, "leaving");
	const tree = await cloneAt(origin, join(home, place));
	await git(tree, "checkout", "-q", "-b", "topic");
	await commit(tree, "work.txt", "unpushed\n");
	const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	return { origin, tree, home, from };
}

/** Carries the session from `home`, where it holds `tree`, into `into`. */
const leaves = (home: string, tree: string, into: string) =>
	leavesFrom(made, home, tree, into);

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

/**
 * Arrives on `here` from `from`, with no pi running the session there
 * and nothing working in its trees unless `more` says otherwise;
 * answers whether it was whole, its trees' lines and each line told
 * of as its tree came.
 */
async function arrives(
	here: ReturnType<typeof landing>,
	from: string,
	more: Partial<Arriving> = {},
) {
	const said: ArrivalLine[] = [];
	const told: unknown[] = [];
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
		trees: join(here.home, TREES),
		records: here.records,
		inUse: () => undefined,
		runsHere: () => false,
		working: () => [],
		moved: (line) => told.push(line),
		leftFrom: join(dirname(from), HERE),
		aside: { notes: here.notes, now: () => NOW },
		...more,
	});
	return { whole, trees: said.filter((line) => line.kind === "tree"), told };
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
 * commit it made on the landing. Its tree lies at `place` under each
 * home, and `readied` is given the landing before it first arrives.
 * Answers the landing, its tree there, the commit made there, the
 * commit it comes back at, and the folder the landing's own carries
 * are written in.
 */
async function wentAndWoundBack(
	place = join("src", "app"),
	readied: (away: Away, home: string) => Promise<void> = async () => {},
) {
	const away = await began(place);
	await leaves(away.home, away.tree, away.from);
	const here = landing();
	await readied(away, here.home);
	const first = await arrives(here, away.from);
	expect(first.whole, "its first arrival is whole").toBe(true);
	const tree = join(here.home, place);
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

/** Each note in `notes` of a checkout whose repository keeps a ref aside. */
function notedIn(notes: string): unknown[] {
	return readdirSync(notes)
		.filter((name) => name.endsWith(".json"))
		.map((name) => JSON.parse(readFileSync(join(notes, name), "utf8")));
}

/** Rewrites the done file of the session in `dir` as `change` makes it. */
function rewritten(
	dir: string,
	change: (said: Record<string, unknown>) => Record<string, unknown>,
): void {
	const done = doneFileOf(dir, SESSION);
	writeFileSync(
		done,
		JSON.stringify(change(JSON.parse(readFileSync(done, "utf8")))),
	);
}

/** A tree's line refused for commits the carried branch lacks, that says `why` it stays. */
const stays = (why: RegExp) => ({
	did: "refused",
	why: expect.stringMatching(
		new RegExp(
			`^Its branch topic here has commits the carried one lacks, and stays, since ${why.source}.*: a carry to a machine that holds no such branch lands the tree\\.`,
		),
	),
});

describe("a session carried back to a machine it left", () => {
	it("has the branch it left there give way to the one it comes back with, its old head kept under a ref, and is told as the tree comes", async () => {
		const { away, here, tree, madeHere, back } = await wentAndWoundBack();

		const { whole, trees, told } = await arrives(here, away.from);

		expect(whole, "it arrives whole though it dropped a commit").toBe(true);
		expect(trees).toMatchObject([
			{ did: "fetched", branch: "topic", gaveWay: keptAs(madeHere) },
		]);
		expect(told, "the line is handed on to be told of").toMatchObject([
			{ path: tree, gaveWay: keptAs(madeHere) },
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await git(tree, "symbolic-ref", "--short", "HEAD")).toBe("topic");
		expect(await keptRefs(tree)).toEqual([keptAs(madeHere)]);
		expect(await git(tree, "rev-parse", keptAs(madeHere))).toBe(madeHere);
	});

	it("notes the checkout whose repository keeps the ref, where the sweep of kept work reads it with its day", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();

		await arrives(here, away.from);

		expect(notedIn(here.notes)).toEqual([{ checkout: tree }]);
		const { things, unread } = await asideRefsKept(here.notes, exec);
		expect(unread).toEqual([]);
		expect(things).toMatchObject([
			{
				name: `${keptAs(madeHere)} in ${tree}`,
				madeAt: NOW,
				commit: madeHere,
			},
		]);
	});

	it("keeps the ref in the checkout a tree was cut from, and notes that checkout", async () => {
		const place = join(TREES, "app-topic");
		const { away, here, tree, madeHere, back } = await wentAndWoundBack(
			place,
			async ({ origin }, home) => {
				await cloneAt(origin, join(home, "src", "origin"));
			},
		);
		const checkout = join(here.home, "src", "origin");

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			{ did: "fetched", gaveWay: keptAs(madeHere) },
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await keptRefs(checkout), "the checkout's own refs").toEqual([
			keptAs(madeHere),
		]);
		expect(notedIn(here.notes)).toEqual([{ checkout }]);
	});

	it("notes nothing of a clone the sweep's git won't run in, whose ref stands all the same", async () => {
		// A clone of its own where the work tool cuts trees, which that
		// git takes only worktrees in.
		const { away, here, tree, madeHere } = await wentAndWoundBack(
			join(TREES, "app-topic"),
		);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			{ did: "fetched", gaveWay: keptAs(madeHere) },
		]);
		expect(await keptRefs(tree)).toEqual([keptAs(madeHere)]);
		expect(existsSync(here.notes), "no note is written").toBe(false);
	});

	it("refuses a branch that moved there since the session left, keeping nothing aside", async () => {
		const { away, here, tree } = await wentAndWoundBack();
		const since = await commitsIn(tree, "since.txt");

		const { whole, trees } = await arrives(here, away.from);

		expect(whole, "an arrival with a tree refused is not whole").toBe(false);
		expect(trees).toMatchObject([
			stays(/the done file of the session's last leaving .* names no tree/),
		]);
		expect(trees[0]).not.toHaveProperty("gaveWay");
		expect(await git(tree, "rev-parse", "HEAD")).toBe(since);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it.each([
		[
			"names another session",
			"here",
			{ session: "another" },
			/the done file in this machine's folder .* names another session or hypha/,
		],
		[
			"names another hypha",
			"here",
			{ quest: "QEST-20261101-OTHER1" },
			/the done file in this machine's folder .* names another session or hypha/,
		],
		[
			"was written after the carry that arrives",
			"here",
			{ at: "2999-01-01T00:00:00.000Z" },
			/the carry arriving isn't one made since the session last left/,
		],
		[
			"is met by a carry whose done file says no time",
			"away",
			{ at: undefined },
			/the carry arriving isn't one made since the session last left/,
		],
	] as const)(
		"refuses where the done file this machine wrote %s",
		async (_, which, change, why) => {
			const { away, here, tree, madeHere, own } = await wentAndWoundBack();
			rewritten(which === "here" ? own : away.from, (said) => ({
				...said,
				...change,
			}));

			const { trees } = await arrives(here, away.from);

			expect(trees).toMatchObject([stays(why)]);
			expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
			expect(await keptRefs(tree)).toEqual([]);
		},
	);

	it("refuses where the done file this machine wrote names the tree on another branch", async () => {
		const { away, here, tree, madeHere, own } = await wentAndWoundBack();
		rewritten(own, (said) => ({
			...said,
			trees: (said.trees as Record<string, unknown>[]).map((one) => ({
				...one,
				branch: "other",
			})),
		}));

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			stays(
				/the done file .* names no tree there that is on that branch, at the commit it stands at, with nothing uncommitted/,
			),
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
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

		expect(trees).toMatchObject([
			stays(/the work tool's records don't say this session alone holds/),
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses where the records name no tree there", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();

		const { trees } = await arrives(
			{ ...here, records: join(folder(made, "other"), "cut") },
			away.from,
		);

		expect(trees).toMatchObject([
			stays(/the work tool's records name no tree there/),
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
	});

	it("refuses a carry made before the session last left there, whatever it left since", async () => {
		const { away, here, tree, own } = await wentAndWoundBack();
		await arrives(here, away.from);
		const since = await commitsIn(tree, "since.txt");
		await leaves(here.home, tree, own);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			stays(/the carry arriving isn't one made since the session last left/),
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(since);
		expect(
			await keptRefs(tree),
			"only the first return kept a ref",
		).toHaveLength(1);
	});

	it("refuses a carry the records say arrived in that tree before, though the branch stands where it was left again", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();
		await arrives(here, away.from);
		// Put back by hand, to where the leaving this machine wrote of left it.
		await git(tree, "checkout", "-q", "-B", "topic", madeHere);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			stays(/this carry arrived in that tree before/),
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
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

		expect(trees).toMatchObject([stays(/the done file .* names no tree/)]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it.each([
		[
			"a pi there runs the session by now",
			{ runsHere: () => true },
			/a pi on this machine runs this session by now/,
		],
		[
			"nothing says whether a pi there runs it",
			{ runsHere: undefined },
			/a pi on this machine runs this session by now/,
		],
		[
			"a process works in the tree",
			{ working: () => [4242] },
			/process 4242 works in the tree/,
		],
	] as const)("refuses where %s", async (_, more, why) => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();

		const { trees } = await arrives(here, away.from, more);

		expect(trees).toMatchObject([stays(why)]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses a branch the tree there isn't on, which may be another tree's", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();
		await git(tree, "checkout", "-q", "-b", "elsewhere");

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([stays(/the tree there is on another branch/)]);
		expect(await git(tree, "rev-parse", "refs/heads/topic")).toBe(madeHere);
		expect(await keptRefs(tree)).toEqual([]);
	});

	it("refuses where the commit can't be kept under a ref first, the branch where it stood", async () => {
		const { away, here, tree, madeHere } = await wentAndWoundBack();
		const other = await git(tree, "rev-parse", `${madeHere}~1`);
		await git(tree, "update-ref", keptAs(madeHere), other);

		const { trees } = await arrives(here, away.from);

		expect(trees).toMatchObject([
			stays(/the commit it stands at couldn't be kept under a ref first/),
		]);
		expect(trees[0]).not.toHaveProperty("gaveWay");
		expect(await git(tree, "rev-parse", "HEAD")).toBe(madeHere);
		expect(
			await git(tree, "rev-parse", keptAs(madeHere)),
			"the ref that stood at its name is left as it was",
		).toBe(other);
	});

	it("names no ref on a tree whose checkout failed once its ref was made, and keeps the same ref when it is asked again", async () => {
		const { away, here, tree, madeHere, back } = await wentAndWoundBack();
		const lock = join(tree, ".git", "index.lock");
		writeFileSync(lock, "");

		const failed = await arrives(here, away.from);

		expect(failed.trees).toMatchObject([
			{ did: "refused", why: expect.stringContaining("couldn't check out") },
		]);
		expect(failed.trees[0], "the branch didn't move").not.toHaveProperty(
			"gaveWay",
		);
		expect(failed.told, "so nothing is told of it").toEqual([]);
		expect(await git(tree, "rev-parse", "refs/heads/topic")).toBe(madeHere);
		unlinkSync(lock);

		const again = await arrives(here, away.from, {
			aside: { notes: here.notes, now: () => NOW + 60_000 },
		});

		expect(again.trees).toMatchObject([
			{ did: "fetched", gaveWay: keptAs(madeHere) },
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await keptRefs(tree), "one ref, however often asked").toEqual([
			keptAs(madeHere),
		]);
	});

	it("keeps the commit under a ref of the day it gives way on, where the one an arrival of an earlier day kept has spent days of its own", async () => {
		const { away, here, tree, madeHere, back } = await wentAndWoundBack();
		const lock = join(tree, ".git", "index.lock");
		writeFileSync(lock, "");
		await arrives(here, away.from);
		unlinkSync(lock);
		const later = `refs/pi-aside/20261220T053000Z-left-${madeHere.slice(0, 12)}`;

		const again = await arrives(here, away.from, {
			aside: { notes: here.notes, now: () => NOW + 2 * 24 * 3_600_000 },
		});

		expect(again.trees).toMatchObject([{ did: "fetched", gaveWay: later }]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await git(tree, "rev-parse", later)).toBe(madeHere);
		expect(await keptRefs(tree), "the earlier one stands its own days").toEqual(
			[keptAs(madeHere), later],
		);
	});

	it("keeps the commit under a ref of its own where a ref named as a kept one of that day only names the branch", async () => {
		const { away, here, tree, madeHere, back } = await wentAndWoundBack();
		const names = `refs/pi-aside/20261218T000000Z-left-${madeHere.slice(0, 12)}`;
		await git(tree, "symbolic-ref", names, "refs/heads/topic");

		const again = await arrives(here, away.from);

		expect(again.trees).toMatchObject([
			{ did: "fetched", gaveWay: keptAs(madeHere) },
		]);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(back);
		expect(await git(tree, "rev-parse", keptAs(madeHere))).toBe(madeHere);
	});

	it.each([
		{
			refused: false,
			said: "nothing of the branch it left there, which then gives way",
		},
		{
			refused: true,
			said: "it would refuse the branch it left there, which then stays, where a pi there runs the session",
		},
	])("is told, asked before it leaves again, $said", async ({ refused }) => {
		// It comes back at the commit it first left with, which the
		// landing holds: an ask can't judge a commit the machine lacks.
		const away = await began();
		await leaves(away.home, away.tree, away.from);
		const here = landing();
		await arrives(here, away.from);
		const tree = join(here.home, "src", "app");
		await commitsIn(tree, "here.txt");
		const own = join(dirname(away.from), HERE);
		await leaves(here.home, tree, own);
		await leaves(away.home, away.tree, away.from);
		const coming = readHandover(doneFileOf(away.from, SESSION))?.trees[0];
		if (coming === undefined) throw new Error("the carry named no tree");
		const { path, origin, branch, head } = coming;

		const { refusals, unjudged } = await landsRefusals(
			{
				exec,
				home: here.home,
				trees: join(here.home, TREES),
				records: here.records,
				machine: HERE,
				session: SESSION,
				handover: away.from,
				leftFrom: own,
				runsHere: () => refused,
				working: () => [],
				now: () => new Date(Date.now() + 1000),
			},
			{ from: "kestrel", trees: [{ path, origin, branch, head }] },
		);
		const again = await arrives(here, away.from, { runsHere: () => refused });

		expect(unjudged, "the ask judged the tree").toBe(0);
		expect({
			asked: refusals.length > 0,
			arrived: again.trees[0]?.did === "refused",
		}).toEqual({ asked: refused, arrived: refused });
	});
});

describe("a branch asked to give way", () => {
	it("stays where it moved while it was asked, since the commit kept is the one asked of", async () => {
		const away = await began();
		const git = gitIn(exec, away.tree);
		const carried = {
			path: "~/src/app",
			origin: away.origin,
			branch: "topic",
			head: "1".repeat(40),
			needs: [],
		};

		const why = await standOnBranch(git, carried, away.from, [], async () => {
			await commitsIn(away.tree, "meanwhile.txt");
			return undefined;
		});

		expect(why).toBe(
			"Its branch topic here has commits the carried one lacks, and stays, since it moved while it was asked to give way: a carry to a machine that holds no such branch lands the tree.",
		);
	});
});

describe("telling a session its branch gave way", () => {
	it("names each tree and the ref its old head is kept under, and what takes that ref", () => {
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
		expect(steer?.text).toMatch(/takes such a ref after \d+ days where/);
		expect(steer?.text).toContain("given back whole at its hypha's end");
	});

	it("counts the trees past the five it names", () => {
		const root = folder(made, "steer");
		const lines = [1, 2, 3, 4, 5, 6, 7].map((n) => ({
			kind: "tree",
			path: `/home/worker/src/app-${n}`,
			gaveWay: `refs/pi-aside/20261218T053000Z-left-00000000000${n}`,
		}));

		tellGaveWay(root, SESSION, lines);

		const [steer] = takeSteers(
			inboxOf(root, sessionAddress(SESSION)),
			"1",
		).steers;
		expect(steer?.text).toContain(
			"This machine held 7 trees of this session's",
		);
		expect(steer?.text).toContain("app-5");
		expect(steer?.text).not.toContain("app-6");
		expect(steer?.text).toContain("And 2 more trees likewise");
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
