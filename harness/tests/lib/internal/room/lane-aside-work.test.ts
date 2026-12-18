/**
 * The git work of a folder set aside, kept whole before the folder
 * may go: every repository in it found, however deep, held to the
 * door before any git reads it, and what it holds that no remote has
 * kept as a bundle and a patch that come back in a fresh clone; what
 * goes unkept counted; and the folder kept aside, nothing left of a
 * keep begun, where a repository can't be read, kept or read back.
 */

import {
	appendFileSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import {
	KEPT_FOR_MS,
	PATCH_MOST,
} from "../../../../lib/internal/room/lane-aside-keep.ts";
import {
	type AsideWork,
	KEEP_NOTE,
	type WorkAsking,
	type WorkKeep,
	workKept,
} from "../../../../lib/internal/room/lane-aside-work.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NAME = "abc123-1205082752-3b885b54";
const NOW = Date.parse("2026-12-19T09:00:00Z");
const NOTE = {
	stood: `/room/trees/${NAME}`,
	machine: "kestrel",
	session: "01a24551-25de-7528-af05-ab00eba482f1",
};

/** A folder set aside holding a build, and a clone nine folders deep that holds what its origin does. */
async function aside() {
	const at = join(folder(made, "aside"), NAME);
	mkdirSync(join(at, ".tmp"), { recursive: true });
	writeFileSync(join(at, "build.bin"), "12345");
	writeFileSync(join(at, ".tmp", "x"), "abc");
	const origin = await bareOrigin(made);
	const clone = await cloneAt(
		origin,
		join(at, "a", "b", "c", "d", "e", "f", "g", "h", "clone"),
	);
	const kept = join(folder(made, "kept"), ".lanes-kept");
	const asking: WorkAsking = {
		exec,
		inNone: spawnExec({ cwd: "/" }),
		kept,
		now: () => NOW,
	};
	return { at, origin, clone, kept, asking, rel: "a/b/c/d/e/f/g/h/clone" };
}

/** The keep `work` names, as its note says it; it throws where the work wasn't kept. */
function keepOf(work: AsideWork | string): WorkKeep & { at: string } {
	if (typeof work === "string") throw new Error(work);
	if (work.keep === undefined) throw new Error("no work was kept");
	const note: WorkKeep = JSON.parse(
		readFileSync(join(work.keep.at, KEEP_NOTE), "utf8"),
	);
	return { ...note, at: work.keep.at };
}

/** The keeps that lie in the place for them, each by its folder's name and its own. */
const keepsIn = (kept: string): string[] =>
	existsSync(kept)
		? readdirSync(kept).flatMap((name) =>
				readdirSync(join(kept, name)).map((one) => `${name}/${one}`),
			)
		: [];

/** A fresh clone of `origin`, to bring a keep back into. */
const fresh = (origin: string) =>
	cloneAt(origin, join(folder(made, "back"), "clone"));

describe("a folder set aside whose repositories hold nothing no remote has", () => {
	it("is kept of nothing: its files outside any repository are counted, and no keep is made", async () => {
		const { at, asking, kept } = await aside();

		expect(await workKept(asking, at, NOTE)).toEqual({
			files: 2,
			bytes: 8,
			repositories: 1,
		});
		expect(keepsIn(kept)).toEqual([]);
	});

	it("stays aside where it can't be looked through", async () => {
		const { at, asking } = await aside();

		expect(await workKept(asking, join(at, "gone"), NOTE)).toContain(
			"its git work couldn't be kept whole (ENOENT",
		);
	});
});

describe("the work a repository in a folder set aside holds that no remote has", () => {
	it("is kept as a bundle git verifies where it is a commit, in a folder named for the folder and the time, and comes back by it", async () => {
		const { at, origin, clone, asking, kept, rel } = await aside();
		const head = await commit(clone, "work.txt", "only here\n");

		const work = await workKept(asking, at, NOTE);

		const keep = keepOf(work);
		expect(work).toMatchObject({
			files: 2,
			bytes: 8,
			repositories: 1,
			keep: {
				at: join(kept, NAME, "20261219T090000000Z"),
				held: 1,
				noneBefore: new Date(NOW + KEPT_FOR_MS).toISOString(),
			},
		});
		expect(keep).toMatchObject({
			folder: at,
			...NOTE,
			keptOn: new Date(NOW).toISOString(),
			asked: 1,
			repositories: [
				{
					path: rel,
					head,
					branch: "main",
					origin,
					commits: 1,
					heads: [`${head} refs/heads/main`, `${head} HEAD`],
					stashes: [],
					bundle: { file: "repository-1.bundle" },
				},
			],
		});
		expect(typeof work === "object" && work.keep?.bytes).toBe(
			keep.repositories[0]?.bundle?.bytes,
		);
		const back = await fresh(origin);
		await git(
			back,
			"fetch",
			"-q",
			join(keep.at, "repository-1.bundle"),
			"refs/heads/*:refs/kept/*",
		);
		expect(await git(back, "rev-parse", "refs/kept/main")).toBe(head);
	});

	it("is kept as a patch git reads back where it is an uncommitted change or a file never added, and comes back by it", async () => {
		const { at, origin, clone, asking } = await aside();
		writeFileSync(join(clone, "README.md"), "changed here\n");
		writeFileSync(join(clone, "never-added.txt"), "only here\n");

		const keep = keepOf(await workKept(asking, at, NOTE));

		const [kept] = keep.repositories;
		expect(kept).toMatchObject({
			commits: 0,
			heads: [],
			patch: {
				file: "repository-1.patch",
				paths: 2,
				against: await git(clone, "rev-parse", "HEAD"),
			},
		});
		expect(kept?.bundle).toBeUndefined();
		const back = await fresh(origin);
		await git(back, "apply", "--index", join(keep.at, "repository-1.patch"));
		expect(readFileSync(join(back, "README.md"), "utf8")).toBe(
			"changed here\n",
		);
		expect(readFileSync(join(back, "never-added.txt"), "utf8")).toBe(
			"only here\n",
		);
	});

	it("is kept with every entry of its stash, each named by its commit and brought back by the bundle", async () => {
		const { at, origin, clone, asking } = await aside();
		writeFileSync(join(clone, "README.md"), "stashed first\n");
		await git(clone, "stash", "-q");
		writeFileSync(join(clone, "README.md"), "stashed second\n");
		await git(clone, "stash", "-q");
		const newest = await git(clone, "rev-parse", "stash@{0}");
		const older = await git(clone, "rev-parse", "stash@{1}");

		const keep = keepOf(await workKept(asking, at, NOTE));

		expect(keep.repositories[0]).toMatchObject({
			heads: [`${newest} refs/stash`],
			stashes: [newest, older],
		});
		const back = await fresh(origin);
		await git(back, "bundle", "unbundle", join(keep.at, "repository-1.bundle"));
		await git(back, "stash", "apply", older);
		expect(readFileSync(join(back, "README.md"), "utf8")).toBe(
			"stashed first\n",
		);
	});

	it("is kept as a patch against the empty tree where the repository has no commit", async () => {
		const { at, asking } = await aside();
		const bare = join(at, "begun");
		mkdirSync(bare);
		await git(bare, "init", "-q");
		writeFileSync(join(bare, "notes.md"), "never committed\n");

		const keep = keepOf(await workKept(asking, at, NOTE));

		expect(keep.asked).toBe(2);
		expect(keep.repositories).toMatchObject([
			{ path: "begun", commits: 0, patch: { against: "the empty tree" } },
		]);
		expect(keep.repositories[0]?.head).toBeUndefined();
		const back = join(folder(made, "back"), "begun");
		mkdirSync(back);
		await git(back, "init", "-q");
		await git(back, "apply", "--index", join(keep.at, "repository-2.patch"));
		expect(readFileSync(join(back, "notes.md"), "utf8")).toBe(
			"never committed\n",
		);
	});

	it("is kept of a repository with no files of its own, by its branches", async () => {
		const { at, asking } = await aside();
		const held = join(at, "held.git");
		renameSync(await bareOrigin(made), held);
		const head = await git(held, "rev-parse", "HEAD");

		const keep = keepOf(await workKept(asking, at, NOTE));

		expect(keep.repositories).toMatchObject([
			{ path: "held.git", heads: [`${head} refs/heads/main`, `${head} HEAD`] },
		]);
		expect(keep.repositories[0]?.patch).toBeUndefined();
	});
});

describe("a tree in a folder set aside that is linked to a store elsewhere", () => {
	/** A folder set aside holding a tree cut from a store outside it, the store with a branch and a stash of its own. */
	async function linked() {
		const store = await cloneAt(
			await bareOrigin(made),
			join(folder(made, "store"), "app"),
		);
		await git(store, "checkout", "-q", "-b", "the-stores-own");
		await commit(store, "store.txt", "the store's own branch\n");
		writeFileSync(join(store, "README.md"), "the store's own stash\n");
		await git(store, "stash", "-q");
		const lanes = folder(made, "lanes");
		const stood = join(lanes, "trees", NAME);
		await git(
			store,
			"worktree",
			"add",
			"-q",
			"--detach",
			join(stood, "src"),
			"main",
		);
		const at = join(lanes, "aside", NAME);
		mkdirSync(join(lanes, "aside"));
		renameSync(stood, at);
		const asking: WorkAsking = {
			exec,
			inNone: spawnExec({ cwd: "/" }),
			kept: join(lanes, ".lanes-kept"),
			now: () => NOW,
		};
		return { store, stood, at, tree: join(at, "src"), asking };
	}

	it("is kept of its head's commits and its changes alone, a head on no branch included: the store's branches and stash stay the store's", async () => {
		const { store, stood, at, tree, asking } = await linked();
		const head = await commit(tree, "work.txt", "on no branch\n");
		writeFileSync(join(tree, "README.md"), "changed in the tree\n");

		const keep = keepOf(await workKept(asking, at, { ...NOTE, stood }));

		expect(keep.repositories).toMatchObject([
			{
				path: "src",
				store: join(store, ".git"),
				head,
				commits: 1,
				heads: [`${head} HEAD`],
				stashes: [],
				patch: { paths: 1 },
			},
		]);
		expect(keep.repositories[0]?.branch).toBeUndefined();
	});

	it("keeps the folder aside, no git reading the tree, where the store doesn't name the tree back", async () => {
		const { at, tree, asking } = await linked();
		const read: string[][] = [];
		const heard: Exec = (command, args) => {
			read.push(args);
			return exec(command, args);
		};

		const work = await workKept({ ...asking, exec: heard }, at, NOTE);

		expect(work).toContain(
			`no git of the sweep reads the repository at ${tree}: its entry in its store`,
		);
		expect(read).toEqual([]);
	});
});

describe("a folder set aside whose git work can't be kept whole", () => {
	it("stays aside, no git reading the repository, where the door is shut to it", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		appendFileSync(
			join(clone, ".git", "config"),
			"[extensions]\n\trefStorage = files:///tmp/other.git\n",
		);
		const read: string[][] = [];
		const heard: Exec = (command, args) => {
			read.push(args);
			return exec(command, args);
		};

		const work = await workKept({ ...asking, exec: heard }, at, NOTE);

		expect(work).toContain(
			`no git of the sweep reads the repository at ${clone}: its settings at ${join(clone, ".git", "config")} say extensions.refstorage files:///tmp/other.git`,
		);
		expect(read).toEqual([]);
		expect(keepsIn(kept)).toEqual([]);
	});

	// What a git asked yes or no ends with, and what it says: neither is its no.
	it.each<[string, number, string]>([
		["ends other than 0 or 1", 128, "fatal: bad object refs/stash"],
		["couldn't be started, which ends 1 with words", 1, "spawn git ENOENT"],
	])(
		"stays aside, nothing left of the keep begun, where the git asking for a stash %s",
		async (_what, code, stderr) => {
			const { at, clone, asking, kept } = await aside();
			await commit(clone, "work.txt", "only here\n");
			const unasked: Exec = (command, args) =>
				args.includes("refs/stash")
					? Promise.resolve({ code, stdout: "", stderr })
					: exec(command, args);

			const work = await workKept({ ...asking, exec: unasked }, at, NOTE);

			expect(work).toBe(
				`the repository at ${clone} couldn't be asked for a stash (${stderr})`,
			);
			expect(keepsIn(kept)).toEqual([]);
		},
	);

	it("stays aside where the heads its bundle lists don't reach every commit no remote holds", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		const short: Exec = async (command, args) => {
			const ran = await exec(command, args);
			return args.includes("list-heads")
				? { ...ran, stdout: ran.stdout.split("\n").slice(1).join("\n") }
				: ran;
		};
		await git(clone, "checkout", "-q", "-b", "another", "origin/main");
		await commit(clone, "other.txt", "only here too\n");
		await git(clone, "checkout", "-q", "--detach", "origin/main");

		const work = await workKept({ ...asking, exec: short }, at, NOTE);

		expect(work).toContain(
			"was bundled, but its bundle's heads don't reach every commit no remote holds",
		);
		expect(keepsIn(kept)).toEqual([]);
	});

	it("stays aside where its changed and never-added files hold more than a patch takes", async () => {
		const { at, clone, asking, kept } = await aside();
		writeFileSync(join(clone, "built.bin"), "");
		truncateSync(join(clone, "built.bin"), PATCH_MOST + 1);

		expect(await workKept(asking, at, NOTE)).toBe(
			`the repository at ${clone} holds ${PATCH_MOST + 1} bytes in files changed or never added, more than the ${PATCH_MOST} a keep takes as a patch`,
		);
		expect(keepsIn(kept)).toEqual([]);
	});

	it("stays aside, no keep begun, where the disk has no room for one", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		const full = "the disk it lies on is 81% full";

		expect(await workKept({ ...asking, room: () => full }, at, NOTE)).toBe(
			full,
		);
		expect(keepsIn(kept)).toEqual([]);
	});
});

describe("the git work of a folder set aside, kept again", () => {
	it("holds one keep where nothing moved since the one its note names: the fresh one is removed", async () => {
		const { at, clone, asking, kept } = await aside();
		await commit(clone, "work.txt", "only here\n");
		writeFileSync(join(clone, "README.md"), "changed here\n");
		const first = keepOf(await workKept(asking, at, NOTE));

		const again = await workKept({ ...asking, now: () => NOW + 60_000 }, at, {
			...NOTE,
			kept: { at: first.at },
		});

		expect(keepOf(again).at).toBe(first.at);
		expect(keepsIn(kept)).toEqual([`${NAME}/20261219T090000000Z`]);
	});

	it.each<[string, (clone: string, first: string) => Promise<unknown>]>([
		[
			"a commit was made since",
			(clone) => commit(clone, "more.txt", "newer\n"),
		],
		[
			"the bundle of the keep before no longer reads back by its sum",
			async (_clone, first) =>
				appendFileSync(join(first, "repository-1.bundle"), "more"),
		],
	])(
		"holds a fresh keep beside the one before where %s",
		async (_what, moved) => {
			const { at, clone, asking, kept } = await aside();
			await commit(clone, "work.txt", "only here\n");
			const first = keepOf(await workKept(asking, at, NOTE));
			await moved(clone, first.at);

			const again = await workKept({ ...asking, now: () => NOW + 60_000 }, at, {
				...NOTE,
				kept: { at: first.at },
			});

			expect(keepOf(again).at).toBe(join(kept, NAME, "20261219T090100000Z"));
			expect(keepsIn(kept)).toHaveLength(2);
		},
	);
});
