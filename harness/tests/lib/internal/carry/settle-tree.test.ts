/**
 * Taking a carried tree's bundle, through real git.
 *
 * A bundle holds the commits no remote has, and the tree it arrives in
 * already holds all they stand on. Fetched from, git walks every file
 * of what the tree holds to be sure the bundle joins it: in a tree of
 * a very large repository's store that took five seconds an arrival
 * on 17 December, for a bundle of one commit. Unpacked, the bundle's
 * own check of what it stands on is all git makes, so the cases here
 * keep how git is asked beside what the tree then holds, and that a
 * bundle which left out what its commits name is still refused,
 * wherever among them the hole lies. And checking the tree out then:
 * git writes a tree's files one by one unless told, a second and a
 * half for a tree of 22,210 files on 17 December, so the last cases
 * keep that it is told.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	type HandedTree,
} from "../../../../lib/internal/carry/handover.ts";
import { gitIn } from "../../../../lib/internal/carry/origin-view.ts";
import {
	manyHands,
	standOnBranch,
	takeBundle,
} from "../../../../lib/internal/carry/settle-tree.ts";
import { git } from "../../../support/git-fixture.ts";
import { arrivals, SESSION } from "./support/arriving.ts";
import {
	bundled,
	commitDeep,
	joinMain,
	leftOut,
	type Machines,
	machines,
} from "./support/bundled.ts";
import { cloneAt, exec, folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The tree's git here, each thing it is asked kept in `asks`. */
const kept = ({ here, asks }: Machines) =>
	gitIn((command, args) => {
		asks.push(args);
		return exec(command, args);
	}, here);

/**
 * Takes the tree's bundle here; with `whole` unsaid, as a room does,
 * whose store holds each need whole.
 */
function take(
	there: Machines,
	tree: HandedTree,
	whole: readonly string[] = tree.needs.map((need) => need.commit),
): Promise<string | undefined> {
	return takeBundle(kept(there), tree, there.from, whole);
}

/** What git was asked after `word`, the first time it was. */
const askedAfter = (asks: Machines["asks"], word: string) => {
	const args = asks.find((one) => one.includes(word)) ?? [];
	return args.slice(args.indexOf(word) + 1);
};

/** What the tree here holds under the name of the carried tree's head. */
const headHere = (there: Machines, tree: HandedTree) =>
	git(there.here, "cat-file", "-t", tree.head);

describe("taking a carried tree's bundle", () => {
	it("brings the tree its head with no fetch, which walks all the tree holds", async () => {
		const there = await machines(made);
		const tree = await bundled(there);

		expect(await take(there, tree), "said against it").toBeUndefined();

		expect(await headHere(there, tree), "its head, here").toBe("commit");
		expect(
			there.asks.filter((args) => args.includes("fetch")),
			"git is asked for no fetch",
		).toEqual([]);
		expect(
			askedAfter(there.asks, "rev-list"),
			"the commits read are its head's, less what it stands on",
		).toEqual([tree.head, "--not", ...tree.needs.map((need) => need.commit)]);
	});

	it("says why where the bundle stands on a commit the tree lacks", async () => {
		const there = await machines(made);
		const tree = await bundled(there);
		await git(there.here, "update-ref", "-d", "refs/remotes/origin/main");
		await git(there.here, "checkout", "-q", "--orphan", "apart");
		await git(there.here, "update-ref", "-d", "refs/heads/main");
		await git(there.here, "reflog", "expire", "--expire=now", "--all");
		await git(there.here, "gc", "-q", "--prune=now");

		expect(await take(there, tree)).toMatch(/^git couldn't take its bundle: /);
	});

	it("says why where the bundle was cut short on its way", async () => {
		const there = await machines(made);
		const tree = await bundled(there);
		const bundle = join(there.from, tree.bundle);
		const whole = readFileSync(bundle);
		writeFileSync(bundle, whole.subarray(0, whole.length - 20));

		expect(await take(there, tree)).toMatch(/^git couldn't take its bundle: /);
	});

	// A fetch asked for the branch by name and failed where the bundle
	// had none; unpacking takes whatever a bundle names.
	it("refuses a bundle that holds no branch of the name its tree is on", async () => {
		const there = await machines(made);
		const tree = { ...(await bundled(there)), branch: "topic-other" };

		expect(await take(there, tree)).toBe(
			"git couldn't take its bundle: it holds no branch topic-other.",
		);
	});

	it("takes a bundle whose commits remove a file and name another repository's commit", async () => {
		const there = await machines(made);
		await git(there.leaving, "rm", "-q", "work.txt");
		const anothers = `160000,${"1".repeat(40)},vendored`;
		await git(there.leaving, "update-index", "--add", "--cacheinfo", anothers);
		await git(there.leaving, "commit", "-q", "-m", "drop one, name another's");
		const tree = await bundled(there);

		expect(await take(there, tree), "said against it").toBeUndefined();
	});

	it("takes a bundle whose commits join origin's main as it moved since", async () => {
		const there = await machines(made);
		await joinMain(made, there);
		const tree = await bundled(there);

		expect(await take(there, tree), "said against it").toBeUndefined();
	});

	// A tree that keeps part of its repository rightly lacks files its
	// commits name, which the fetch's walk allows for.
	it("fetches from the bundle, as before, in a tree that keeps only part of its repository", async () => {
		const there = await machines(made);
		const tree = await bundled(there);
		await git(there.here, "config", "remote.origin.promisor", "true");

		expect(await take(there, tree), "said against it").toBeUndefined();

		expect(await headHere(there, tree), "its head, here").toBe("commit");
		expect(
			there.asks.filter((args) => args.includes("unbundle")),
			"git is asked to unpack nothing",
		).toEqual([]);
	});
});

// What a fetch's walk refused and unpacking alone would take: its head
// would stand under a branch over a hole.
describe("a bundle that left out what its commits name", () => {
	it.each([
		["beside its other files", "work.txt"],
		["folders down", "deep/in/note.txt"],
	])("is refused by the name of a file left out %s", async (_where, file) => {
		const there = await machines(made);
		await commitDeep(there.leaving, file);
		const tree = await bundled(there);
		const out = await leftOut(there, tree, file);

		expect(await take(there, tree)).toBe(
			`Its bundle didn't bring ${out}, which its commits name.`,
		);
	});

	it.each([
		["its topmost folder", ""],
		["a folder two down", "deep/in"],
	])(
		"is refused where %s was left out, by what git said of it",
		async (_which, path) => {
			const there = await machines(made);
			await commitDeep(there.leaving, "deep/in/note.txt");
			const tree = await bundled(there);
			const out = await leftOut(there, tree, path);

			const why = await take(there, tree);

			expect(why).toMatch(
				/^git couldn't set the commits its bundle brought against what they stand on, /,
			);
			expect(why, "the folder git couldn't read").toContain(out);
		},
	);

	it("is refused where the file is one a commit joining two others put in place", async () => {
		const there = await machines(made);
		await joinMain(made, there);
		const tree = await bundled(there);
		const out = await leftOut(there, tree, "joined.txt");

		expect(await take(there, tree)).toBe(
			`Its bundle didn't bring ${out}, which its commits name.`,
		);
	});

	it("is refused where the file is one its first commit of all put in place", async () => {
		const there = await machines(made);
		const empty = folder(made, "empty");
		await git(empty, "init", "-q");
		const tree = { ...(await bundled(there)), path: empty, needs: [] };
		const first = await git(
			there.leaving,
			"rev-list",
			"--max-parents=0",
			"HEAD",
		);
		const [file = ""] = (
			await git(there.leaving, "ls-tree", "-r", "--name-only", first)
		).split("\n");
		const out = await leftOut(there, tree, file);

		expect(await take({ ...there, here: empty }, tree)).toBe(
			`Its bundle didn't bring ${out}, which its commits name.`,
		);
	});

	// Outside a room a need is known only by its commit being here, and
	// a bundle refused before leaves its pack behind.
	it("is refused again where a later done file names its holed commit as what it stands on", async () => {
		const there = await machines(made);
		const tree = await bundled(there);
		const out = await leftOut(there, tree, "work.txt");
		const refusal = `Its bundle didn't bring ${out}, which its commits name.`;
		expect(await take(there, tree, ["--all"]), "the first time").toBe(refusal);
		const again = { ...tree, needs: [{ commit: tree.head }] };

		expect(await take(there, again, ["--all"])).toBe(refusal);
	});

	it("is refused so at an arrival outside a room, whose tree stood here before", async () => {
		const { carried, arriveAt } = arrivals(made);
		const { origin, from } = await carried();
		const home = folder(made, "arriving");
		await cloneAt(origin, join(home, "src", "app"));
		const done = doneFileOf(from, SESSION);
		const { sizes: _sized, ...handed } = JSON.parse(readFileSync(done, "utf8"));
		const [tree] = handed.trees;
		const desk = await cloneAt(origin, join(folder(made, "desk"), "app"));
		const branch = `refs/heads/${tree.branch}`;
		await git(desk, "fetch", "-q", join(from, tree.bundle), branch);
		const out = await leftOut({ leaving: desk, from }, tree, "work.txt");
		const refusal = `Its bundle didn't bring ${out}, which its commits name.`;
		const arriveNeeding = (needs: HandedTree["needs"]) => {
			const trees = [{ ...tree, needs }];
			writeFileSync(done, JSON.stringify({ ...handed, trees }));
			return arriveAt(home, from);
		};
		const first = await arriveNeeding(tree.needs);
		expect(JSON.stringify(first.said), "the first time").toContain(refusal);

		const again = await arriveNeeding([{ commit: tree.head }]);

		expect(again.whole, "it arrived whole").toBe(false);
		expect(JSON.stringify(again.said), "what it said").toContain(refusal);
	});
});

/** What git was told before `word`, the first time it was asked it. */
const toldBefore = (asks: Machines["asks"], word: string) => {
	const args = asks.find((one) => one.includes(word)) ?? [];
	return args.slice(2, args.indexOf(word));
};

describe("checking a carried tree out on its branch", () => {
	it("tells git eight hands on a machine of many cores, half its cores on a small one, and nothing where that is one", async () => {
		const tree = kept(await machines(made));

		expect(await manyHands(tree, 96), "of 96 cores").toEqual([
			"-c",
			"checkout.workers=8",
		]);
		expect(await manyHands(tree, 6), "of six").toEqual([
			"-c",
			"checkout.workers=3",
		]);
		expect(await manyHands(tree, 3), "of three").toEqual([]);
	});

	it("tells git its share of half the cores where trees are cut together", async () => {
		const tree = kept(await machines(made));

		expect(await manyHands(tree, 96, 4), "one of four, of 96").toEqual([
			"-c",
			"checkout.workers=8",
		]);
		expect(await manyHands(tree, 48, 4), "one of four, of 48").toEqual([
			"-c",
			"checkout.workers=6",
		]);
		expect(await manyHands(tree, 48, 8), "one of eight, of 48").toEqual([
			"-c",
			"checkout.workers=3",
		]);
		expect(await manyHands(tree, 8, 4), "one of four, of eight").toEqual([]);
	});

	it("tells git nothing where the tree's own settings say how many", async () => {
		const there = await machines(made);
		await git(there.here, "config", "checkout.workers", "2");

		expect(await manyHands(kept(there), 96)).toEqual([]);
	});

	// git writes with one hand whatever it is told until a checkout has
	// a hundred files to write, so this one has more.
	it("lands every file of a tree of 150 as its head holds it, written by eight hands", async () => {
		const there = await machines(made);
		const names = Array.from({ length: 150 }, (_, at) => `many/${at}.txt`);
		mkdirSync(join(there.leaving, "many"));
		for (const name of names) {
			writeFileSync(join(there.leaving, name), `${name}\n`);
		}
		await git(there.leaving, "add", "many");
		await git(there.leaving, "commit", "-q", "-m", "many files");
		const tree = await bundled(there);
		await take(there, tree);
		const told = ["-c", "checkout.workers=8"];

		const said = await standOnBranch(kept(there), tree, there.from, told);

		expect(said, "said against it").toBeUndefined();
		expect(toldBefore(there.asks, "checkout"), "what git was told").toEqual(
			told,
		);
		expect(await git(there.here, "rev-parse", "HEAD"), "where").toBe(tree.head);
		expect(await git(there.here, "status", "--porcelain"), "changed").toBe("");
		expect(
			names.map((name) => readFileSync(join(there.here, name), "utf8")),
			"what each file holds",
		).toEqual(names.map((name) => `${name}\n`));
	});

	it("is told so at an arrival, for a tree made alone", async () => {
		const { carried, arriveAt } = arrivals(made);
		const { from } = await carried();
		const home = folder(made, "arriving");
		const asks: Machines["asks"] = [];

		const { whole } = await arriveAt(home, from, undefined, [], {}, (...on) => {
			asks.push(on[1]);
			return exec(...on);
		});

		expect(whole, "it arrived whole").toBe(true);
		const tree = gitIn(exec, join(home, "src", "app"));
		expect(toldBefore(asks, "checkout"), "what git was told").toEqual(
			await manyHands(tree),
		);
	});
});
