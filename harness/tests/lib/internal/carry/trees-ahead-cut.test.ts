/**
 * A session's trees cut ahead of its carry, through real git
 * (lib/internal/carry/trees-ahead-cut.ts): each stands where it will
 * land, on no branch at a commit its remote holds, with that
 * commit's files, marked and written down; which trees are left to
 * their arrival and why; and those named no more taken away.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { type Exec, withCallSignal } from "../../../../lib/core/exec/index.ts";
import type { AheadTree } from "../../../../lib/internal/carry/trees-ahead.ts";
import {
	goingAhead,
	standsAhead,
} from "../../../../lib/internal/carry/trees-ahead-mark.ts";
import { cutAheadRead } from "../../../../lib/internal/carry/trees-ahead-record.ts";
import { git } from "../../../support/git-fixture.ts";
import { SESSION } from "./support/arriving.ts";
import {
	cuttingAhead,
	namedAhead,
	standingAhead,
} from "./support/cut-ahead.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome } = worktreesCarried(made);

/**
 * A session's `count` worktrees carried from one home, and another
 * home it would arrive in: the trees as named ahead, the cut there,
 * and the commit of origin's main each tree stands on.
 */
async function aheadOf(count: number) {
	const origin = await bareOrigin(made);
	const { from, handed } = await carriedWorktrees(origin, count);
	const { home, checkout } = await arrivingHome(origin);
	const main = await git(checkout, "rev-parse", "origin/main");
	const named = namedAhead(handed);
	return {
		origin,
		from,
		home,
		checkout,
		main,
		named,
		...cuttingAhead(made, home, from),
	};
}

/** What a cut said of each tree, by its folder's name. */
const saidOf = (
	lines: readonly { readonly did: string; readonly path: string }[],
) => lines.map((line) => `${line.did} ${line.path.split("/").at(-1)}`);

/** The worktrees git lists for `checkout`, by their folders' names, the checkout's own left out. */
async function worktreesIn(checkout: string): Promise<string[]> {
	const listed = await git(checkout, "worktree", "list", "--porcelain");
	return listed
		.split("\n")
		.flatMap((line) => (line.startsWith("worktree ") ? [line.slice(9)] : []))
		.filter((path) => path !== checkout)
		.map((path) => path.split("/").at(-1) ?? "")
		.sort();
}

describe("a session's trees cut ahead of its carry", () => {
	it("stand where they will land, on no branch at the commit they need, with its files, marked and written down", async () => {
		const { home, checkout, main, named, cut, record } = await aheadOf(3);

		const lines = await cut(named);

		expect(saidOf(lines)).toEqual(["cut app-0", "cut app-1", "cut app-2"]);
		for (const at of [0, 1, 2]) {
			expect(await standingAhead(home, `app-${at}`), `tree ${at}`).toEqual({
				branch: "none",
				head: main,
				changed: "",
			});
			const stands = standsAhead(join(home, TREES, `app-${at}`), home);
			expect(
				{ session: stands?.session, from: stands?.from, cut: stands?.cut },
				`the mark of tree ${at}`,
			).toEqual({ session: SESSION, from: "kestrel", cut: main });
		}
		expect(await worktreesIn(checkout)).toEqual(["app-0", "app-1", "app-2"]);
		// No branch is made: the session still commits where it runs.
		expect(await git(checkout, "branch", "--list", "topic-*")).toBe("");
		const written = cutAheadRead(record);
		expect(written.map((one) => [one.path, one.cut])).toEqual(
			[0, 1, 2].map((at) => [join(home, TREES, `app-${at}`), main]),
		);
		expect(
			written.filter((one) => one.bytes <= 0),
			"trees written down with no bytes",
		).toEqual([]);
		// Nothing that is no tree is left where the trees lie.
		expect(readdirSync(join(home, TREES)).sort()).toEqual([
			"app-0",
			"app-1",
			"app-2",
		]);
	}, 60_000);

	it("fetches a commit the checkout here lacks before it cuts the tree at it", async () => {
		const origin = await bareOrigin(made);
		const { home, checkout } = await arrivingHome(origin);
		// Pushed since the arriving checkout was made, so it lacks it.
		const ahead = await cloneAt(origin, join(folder(made, "ahead"), "origin"));
		const since = await commit(ahead, "since.txt", "pushed since\n");
		await git(ahead, "push", "-q", "origin", "main");
		const { from, handed } = await carriedWorktrees(origin, 2);
		const lacked = await exec("git", ["-C", checkout, "cat-file", "-e", since]);
		expect(lacked.code, "the checkout lacks the commit").not.toBe(0);
		const { cut } = cuttingAhead(made, home, from);

		const lines = await cut(namedAhead(handed));

		expect(saidOf(lines)).toEqual(["cut app-0", "cut app-1"]);
		expect((await standingAhead(home, "app-1")).head).toBe(since);
		expect(
			existsSync(join(home, TREES, "app-1", "since.txt")),
			"the file of the commit made since",
		).toBe(true);
	}, 60_000);

	it("leaves a tree something stands at, and says one it cut before stands", async () => {
		const { home, named, cut, record } = await aheadOf(3);
		mkdirSync(join(home, TREES, "app-1"), { recursive: true });
		writeFileSync(join(home, TREES, "app-1", "note.txt"), "somebody's\n");
		await cut(named.slice(0, 1));

		const lines = await cut(named);

		expect(saidOf(lines)).toEqual(["stands app-0", "left app-1", "cut app-2"]);
		expect(lines[1]).toMatchObject({
			why: "Something stands there already, which its arrival reads.",
		});
		expect(
			cutAheadRead(record).map((one) => one.path.split("/").at(-1)),
		).toEqual(["app-0", "app-2"]);
	}, 60_000);

	it("leaves a tree whose origin no checkout here holds, whose branch a tree here has checked out, or that is bound elsewhere", async () => {
		const { home, checkout, named, cut, record } = await aheadOf(3);
		const [first, second, third] = named as [AheadTree, AheadTree, AheadTree];
		await git(checkout, "checkout", "-q", "-b", second.branch);

		const lines = await cut([
			{ ...first, origin: "https://example.com/another.git" },
			second,
			{ ...third, path: "~/elsewhere/app-2" },
			{ ...third, path: "~/src/app-2" },
		]);

		expect(lines.map((line) => ("why" in line ? line.why : line.did))).toEqual([
			"No checkout the fence guards holds its origin here, so its arrival clones it.",
			`Its branch topic-1 is checked out at ${checkout}, which a tree cut here would share.`,
			// As an arrival would refuse it, in the words of where it is placed.
			expect.stringContaining("outside the work broker's trees"),
			"It is bound for no place the work tool cuts trees in, so its arrival makes it.",
		]);
		expect(existsSync(join(home, TREES)), "the trees' folder").toBe(true);
		expect(readdirSync(join(home, TREES))).toEqual([]);
		// An ask that cut nothing writes nothing down.
		expect(existsSync(record), "a record that names no tree").toBe(false);
	}, 60_000);

	it("cuts no tree that would take the disk its trees lie on past 63 hundredths, counting those it cuts", async () => {
		const { home, named, cut } = await aheadOf(3);
		const [first] = await cut(named.slice(0, 1));
		const bytes = first?.did === "cut" ? first.bytes : 0;
		expect(bytes).toBeGreaterThan(0);
		// Room for one more tree under the line, and not for two.
		const disk = async () => ({ used: 630_000 - bytes, free: 370_000 + bytes });

		// One at a time, so which tree is counted first is the first named.
		const lines = await cut(named, { disk, cores: 2 });

		expect(saidOf(lines)).toEqual(["stands app-0", "cut app-1", "left app-2"]);
		expect(lines[2]).toMatchObject({
			why: `Its files, ${bytes} bytes, would take the disk its trees lie on past 63 hundredths, so it isn't cut ahead.`,
		});
		expect(
			existsSync(join(home, TREES, "app-2")),
			"the tree past the line",
		).toBe(false);
	}, 60_000);

	it("cuts the first sixty-four named and says each past them is left", async () => {
		const { named, cut } = await aheadOf(1);
		const [one] = named as [AheadTree];
		const many = Array.from({ length: 66 }, (_, at) => ({
			...one,
			path: `~/${TREES}/many-${at}`,
			branch: `many-${at}`,
			origin: "https://example.com/another.git",
		}));

		const lines = await cut(many);

		expect(lines.length).toBe(66);
		expect(
			lines.slice(64).map((line) => ("why" in line ? line.why : line.did)),
		).toEqual([
			"It is past the 64 trees of a session that are cut ahead, so its arrival makes it.",
			"It is past the 64 trees of a session that are cut ahead, so its arrival makes it.",
		]);
	}, 60_000);

	it("takes out what a cut that was stopped left half made, and cuts the tree", async () => {
		const { home, checkout, main, named, cut } = await aheadOf(1);
		const stage = join(home, TREES, ".cut-ahead", SESSION, "app-0");
		await git(checkout, "worktree", "add", "-q", "--detach", stage, main);

		const lines = await cut(named);

		expect(saidOf(lines)).toEqual(["cut app-0"]);
		expect(await worktreesIn(checkout)).toEqual(["app-0"]);
		expect(readdirSync(join(home, TREES))).toEqual(["app-0"]);
	}, 60_000);

	it("cuts over an entry of git's that a cut that was killed left for its stage, locked and with no folder", async () => {
		const { home, checkout, main, named, cut } = await aheadOf(1);
		const stage = join(home, TREES, ".cut-ahead", SESSION, "app-0");
		await git(checkout, "worktree", "add", "-q", "--detach", stage, main);
		const entry = await git(stage, "rev-parse", "--absolute-git-dir");
		// As git leaves one it was killed while making.
		writeFileSync(join(entry, "locked"), "initializing\n");
		rmSync(dirname(stage), { recursive: true });

		const lines = await cut(named);

		expect(saidOf(lines)).toEqual(["cut app-0"]);
		expect(await worktreesIn(checkout)).toEqual(["app-0"]);
	}, 60_000);

	// Off a cloud room a fenced command may come to write the staging
	// folder, and a `.git` file there can name any entry: only one that
	// names the folder back is taken for the folder's own.
	it("takes out a staged folder that names another tree's entry, and leaves that tree's entry be", async () => {
		const { home, named, cut } = await aheadOf(2);
		await cut(named);
		const other = join(home, TREES, "app-1");
		const entry = await git(other, "rev-parse", "--absolute-git-dir");
		const planted = join(home, TREES, ".cut-ahead", SESSION, "planted");
		mkdirSync(planted, { recursive: true });
		writeFileSync(join(planted, ".git"), `gitdir: ${entry}\n`);

		await cut(named);

		expect(existsSync(planted), "the planted folder stands").toBe(false);
		expect(existsSync(entry), "the other tree's entry stands").toBe(true);
		expect((await standingAhead(home, "app-1")).changed).toBe("");
	}, 60_000);

	it("takes out the tree it staged, with git's entry for it, once its time is up, and cuts it at the next ask", async () => {
		const { home, checkout, named, cut } = await aheadOf(2);
		const time = new AbortController();
		// Up as the first tree is given its files: no git is started after.
		const through: Exec = (command, args) => {
			if (args.includes("checkout")) time.abort();
			return exec(command, args);
		};

		const lines = await withCallSignal(time.signal, () =>
			cut(named, { through, cores: 2 }),
		);

		expect(lines.map((line) => ("why" in line ? line.why : line.did))).toEqual([
			"The ask ran out of time before it was cut, so its arrival makes it.",
			"The ask ran out of time before it was cut, so its arrival makes it.",
		]);
		expect(await worktreesIn(checkout)).toEqual([]);
		expect(readdirSync(join(home, TREES))).toEqual([]);
		expect(saidOf(await cut(named))).toEqual(["cut app-0", "cut app-1"]);
	}, 60_000);

	it("cuts a tree where its path led as it was judged, whatever a link in it leads to since, and once where it is named twice", async () => {
		const { home, checkout, named, cut } = await aheadOf(1);
		const [one] = named as [AheadTree];
		const elsewhere = folder(made, "elsewhere");
		mkdirSync(join(home, TREES), { recursive: true });
		symlinkSync(join(home, TREES), join(home, "link"));
		// Turned elsewhere as the tree is about to be put in its place.
		const through: Exec = (command, args) => {
			if (args.includes("move")) {
				rmSync(join(home, "link"));
				symlinkSync(elsewhere, join(home, "link"));
			}
			return exec(command, args);
		};

		const lines = await cut([{ ...one, path: "~/link/app-0" }, one], {
			through,
		});

		expect(lines.map((line) => `${line.did} ${line.path}`).sort()).toEqual([
			`cut ${join(home, TREES, "app-0")}`,
			`left ${join(home, TREES, "app-0")}`,
		]);
		expect(readdirSync(elsewhere), "where the link led since").toEqual([]);
		expect(await worktreesIn(checkout)).toEqual(["app-0"]);
		expect(standsAhead(join(home, TREES, "app-0"), home)?.session).toBe(
			SESSION,
		);
	}, 60_000);

	it("takes its cut out again where something took the place between its look and the move", async () => {
		const { home, checkout, named, cut, record } = await aheadOf(1);
		const place = join(home, TREES, "app-0");
		// As an arrival's own cut makes it: git moves a tree into a folder.
		const through: Exec = (command, args) => {
			if (args.includes("move")) {
				mkdirSync(place);
				writeFileSync(join(place, "note.txt"), "an arrival's\n");
			}
			return exec(command, args);
		};

		const lines = await cut(named, { through });

		expect(lines).toEqual([
			{
				did: "left",
				path: place,
				why: "Something took its place as it was cut, which its arrival reads.",
			},
		]);
		expect(readdirSync(place), "what took the place").toEqual(["note.txt"]);
		expect(await worktreesIn(checkout)).toEqual([]);
		expect(cutAheadRead(record)).toEqual([]);
	}, 60_000);

	it("takes into its record a tree that stands cut for its session under another, as after it changed machine", async () => {
		const { home, main, named, cut, record } = await aheadOf(2);
		await cut(named);
		const since = join(dirname(dirname(record)), "osprey", `${SESSION}.json`);

		const lines = await cut(named, { record: since, from: "osprey" });

		expect(saidOf(lines)).toEqual(["stands app-0", "stands app-1"]);
		expect(cutAheadRead(since).map((one) => [one.path, one.cut])).toEqual(
			[0, 1].map((at) => [join(home, TREES, `app-${at}`), main]),
		);
	}, 60_000);

	it.skipIf(process.getuid?.() === 0)(
		"cuts nothing and says why where it may not write where trees are cut, as in a fence",
		async () => {
			const { home, named, cut, record } = await aheadOf(2);
			mkdirSync(join(home, TREES), { recursive: true });
			chmodSync(join(home, TREES), 0o555);

			const lines = await cut(named);
			chmodSync(join(home, TREES), 0o755);

			expect(saidOf(lines)).toEqual(["left app-0", "left app-1"]);
			expect(lines[0]).toMatchObject({
				why: expect.stringMatching(
					/^This run may not write where trees are cut \(.*\), so its arrival makes it\.$/,
				),
			});
			expect(readdirSync(join(home, TREES))).toEqual([]);
			expect(existsSync(record), "a record of what was cut").toBe(false);
		},
		60_000,
	);

	// A pass laid in a fence asks after the machine's launcher has cut.
	it.skipIf(process.getuid?.() === 0)(
		"says a tree cut for its session before as standing, where it may not write where trees are cut",
		async () => {
			const { home, named, cut } = await aheadOf(2);
			await cut(named.slice(0, 1));
			chmodSync(join(home, TREES), 0o555);

			const lines = await cut(named);
			const other = await cut(named, { session: "01a19111-another" });
			chmodSync(join(home, TREES), 0o755);

			expect(saidOf(lines)).toEqual(["stands app-0", "left app-1"]);
			expect(saidOf(other), "asked for another session").toEqual([
				"left app-0",
				"left app-1",
			]);
		},
		60_000,
	);
});

describe("trees cut ahead that are named no more", () => {
	it("are taken away by the next cut, which keeps those it still names", async () => {
		const { home, checkout, named, cut, record } = await aheadOf(3);
		await cut(named);

		const lines = await cut(named.slice(0, 1));

		expect(saidOf(lines)).toEqual([
			"taken app-1",
			"taken app-2",
			"stands app-0",
		]);
		expect(await worktreesIn(checkout)).toEqual(["app-0"]);
		expect(readdirSync(join(home, TREES))).toEqual(["app-0"]);
		expect(cutAheadRead(record).map((one) => one.path)).toEqual([
			join(home, TREES, "app-0"),
		]);
	}, 60_000);

	it("are all taken away by a cut that names none", async () => {
		const { home, checkout, named, cut, record } = await aheadOf(2);
		await cut(named);

		const lines = await cut([]);

		expect(saidOf(lines)).toEqual(["taken app-0", "taken app-1"]);
		expect(await worktreesIn(checkout)).toEqual([]);
		expect(readdirSync(join(home, TREES))).toEqual([]);
		// With the folder it lay in, which holds no other.
		expect(existsSync(dirname(record)), "the record's folder").toBe(false);
	}, 60_000);

	it("stay, marked as they were, where they hold a file git doesn't, and are said", async () => {
		const { home, named, cut, record } = await aheadOf(2);
		await cut(named);
		const tree = join(home, TREES, "app-1");
		writeFileSync(join(tree, "stray.txt"), "somebody's\n");

		const lines = await cut(named.slice(0, 1));

		expect(saidOf(lines)).toEqual(["kept app-1", "stands app-0"]);
		expect(lines[0]).toMatchObject({
			why: expect.stringContaining("contains modified or untracked files"),
		});
		expect(
			existsSync(join(tree, "stray.txt")),
			"the file git doesn't hold",
		).toBe(true);
		expect(standsAhead(tree, home)?.session).toBe(SESSION);
		expect(goingAhead(tree, home)).toBeUndefined();
		expect(
			cutAheadRead(record)
				.map((one) => one.path)
				.sort(),
		).toEqual([join(home, TREES, "app-0"), tree]);
	}, 60_000);

	it("leave alone a tree an arrival took up, which stands on its branch", async () => {
		const { home, checkout, named, cut, record } = await aheadOf(2);
		await cut(named);
		// As an arrival leaves one it took up: on its branch, its mark gone.
		await git(join(home, TREES, "app-0"), "checkout", "-q", "-b", "topic-0");

		const lines = await cut([]);

		expect(saidOf(lines)).toEqual(["taken app-1"]);
		expect(await worktreesIn(checkout)).toEqual(["app-0"]);
		expect(cutAheadRead(record)).toEqual([]);
	}, 60_000);
});
