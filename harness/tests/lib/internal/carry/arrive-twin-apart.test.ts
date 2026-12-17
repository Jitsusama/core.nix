/**
 * Arriving beside a twin whose objects git can't link into the new tree,
 * through real git: a twin on another volume, or under another mount of
 * one disk. A clone left to itself then copies every pack the twin
 * holds, one for one, so the tree takes what the twin's view of origin
 * holds as one pack instead; and where git can link, it links as before.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { git } from "../../../support/git-fixture.ts";
import { tmpfs } from "../../../support/mapped-writer.ts";
import { arrivals, boundedFetches, fakeClock } from "./support/arriving.ts";
import {
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
	viewOf,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => {
	vi.restoreAllMocks();
	removeAll(made);
});

const { carried, arriveAt } = arrivals(made);

/**
 * A tmpfs on another device than the tests' temp folder, which no file
 * there can be linked from; nothing where the machine has none.
 */
const apart =
	tmpfs !== undefined && statSync(tmpfs).dev !== statSync(tmpdir()).dev
		? tmpfs
		: undefined;

/** What git says of a clone told to link that can't. */
const CANT_LINK =
	"fatal: failed to create link 'objects/info/packs': Invalid cross-device link";

/**
 * Real git, but a clone told to link the twin's objects can't, as
 * across two volumes, on a machine with no mount table to read.
 */
const unlinkable: Exec = (command, args) => {
	if (command === "cat") {
		return Promise.resolve({ code: 1, stdout: "", stderr: "" });
	}
	return command === "git" && args.includes("clone") && args.includes("--local")
		? Promise.resolve({ code: 128, stdout: "", stderr: `${CANT_LINK}\n` })
		: exec(command, args);
};

/** The packs the repository whose git folder is `kept` holds, by name. */
function packsIn(kept: string): string[] {
	return readdirSync(join(kept, "objects", "pack"))
		.filter((name) => name.endsWith(".pack"))
		.sort();
}

/** How many names the pack `name` in `kept` has on its disk. */
const namesOf = (kept: string, name: string) =>
	statSync(join(kept, "objects", "pack", name)).nlink;

/** The file the pack `name` in `kept` is, as its disk numbers it. */
const fileOf = (kept: string, name: string) =>
	statSync(join(kept, "objects", "pack", name)).ino;

/** The tree's views of origin, its tags and what waits aside, as `ref commit` lines. */
function refsBeside(tree: string): Promise<string> {
	return git(
		tree,
		"for-each-ref",
		"--format=%(refname) %(objectname)",
		"refs/remotes/",
		"refs/tags/",
		"refs/carry/",
	);
}

/**
 * A twin of `url` at `at` as a checkout that fetched its origin a few
 * times stands: origin's main in a pack a fetch, a tag on it, and a
 * branch of its own with a commit no remote has, tagged too and packed
 * apart. Answers that commit and origin's main.
 */
async function twinOfManyPacks(url: string, at: string) {
	const twin = await cloneAt(url, at);
	const other = await cloneAt(url, join(folder(made, "elsewhere"), "other"));
	for (const round of ["one", "two", "three"]) {
		await commit(other, `${round}.txt`, `${round}\n`);
		await git(other, "push", "-q", "origin", "main");
		await git(twin, "-c", "fetch.unpackLimit=1", "fetch", "-q", "origin");
	}
	await git(twin, "tag", "v1", "origin/main");
	await git(twin, "checkout", "-q", "-b", "mine");
	const only = await commit(twin, "mine.txt", "the twin's alone\n");
	await git(twin, "tag", "own", only);
	await git(twin, "repack", "-q", "-d");
	return { only, main: await git(twin, "rev-parse", "origin/main") };
}

/**
 * A session carried to a home where a twin of many packs stands at
 * `twinAt`: the handover, the carried head, and what the twin holds.
 */
async function carriedBeside(twinAt: string) {
	let twin = { only: "", main: "" };
	const sent = await carried(undefined, {}, async (tree) => {
		twin = await twinOfManyPacks(
			await git(tree, "remote", "get-url", "origin"),
			twinAt,
		);
	});
	return { ...sent, ...twin };
}

/**
 * Arrives at `home` beside the twin at `twinAt`, which git can't link
 * to, and holds the tree made to what it took: the view and the tag as
 * one pack beside its bundle's, none of the twin's own packs, and the
 * twin left as it was.
 */
async function takesOnePack(home: string, twinAt: string, through: Exec) {
	const { from, head, origin, only, main } = await carriedBeside(twinAt);
	const kept = join(twinAt, ".git");
	const before = packsIn(kept);
	expect(before.length, "the twin holds several packs").toBeGreaterThan(3);
	const tree = join(home, "src", "app");

	const { whole, said } = await arriveAt(
		home,
		from,
		fakeClock(),
		[],
		{},
		through,
	);

	expect(whole, "it arrived whole").toBe(true);
	expect(said[0], "sure of origin").not.toHaveProperty("unsure");
	expect(await git(tree, "rev-parse", "HEAD")).toBe(head);
	const packs = packsIn(join(tree, ".git"));
	expect(
		packs,
		"what it took of the twin came as one pack, beside the one its bundle is",
	).toHaveLength(2);
	expect(
		packs.filter((name) => before.includes(name)),
		"and neither is a pack of the twin's own",
	).toEqual([]);
	expect(
		await refsBeside(tree),
		"it views origin as the twin did, with the tag on that and not the one on the twin's own",
	).toBe(
		[
			`refs/remotes/origin/HEAD ${main}`,
			`refs/remotes/origin/main ${main}`,
			`refs/tags/v1 ${main}`,
		].join("\n"),
	);
	expect(
		await viewOf(tree).ok("cat-file", "-e", only),
		"the twin's own branch, which the tree names nowhere, didn't come",
	).toBe(false);
	expect(
		existsSync(join(tree, ".git", "objects", "info", "alternates")),
		"it keeps its own objects rather than borrowing the twin's",
	).toBe(false);
	expect(
		await git(tree, "fsck", "--no-progress", "--no-dangling"),
		"and it is whole",
	).toBe("");
	expect(
		await git(tree, "remote", "get-url", "origin"),
		"its origin is the carried one, not the twin",
	).toBe(origin);
	expect(packsIn(kept), "the twin's packs stand as they did").toEqual(before);
	expect(
		before.map((name) => namesOf(kept, name)),
		"each under its one name",
	).toEqual(before.map(() => 1));
	expect(await git(twinAt, "rev-parse", "HEAD"), "on its own commit").toBe(
		only,
	);
	expect(await git(twinAt, "status", "--porcelain"), "unchanged").toBe("");
}

describe("arriving beside a twin git can't link to", () => {
	it.skipIf(apart === undefined)(
		"takes from a twin on another volume what its view of origin holds, as one pack",
		async () => {
			// On the tmpfs, which the temp folder's own removal doesn't reach:
			// `made` takes it out with the rest.
			const volume = mkdtempSync(join(apart ?? "", "carry-twin-"));
			made.push(volume);
			const home = folder(made, "arriving");
			// The twin is found beside the tree through a folder of the tree's
			// name, as a sibling tree's `src` is (twin.ts).
			mkdirSync(join(home, "src", "lent"), { recursive: true });
			symlinkSync(join(volume, "twin"), join(home, "src", "lent", "app"));

			await takesOnePack(home, join(volume, "twin"), exec);
		},
	);

	it("takes the same where git says it can't link the twin's objects", async () => {
		const home = folder(made, "arriving");

		await takesOnePack(home, join(home, "src", "twin"), unlinkable);
	});

	it("lends a bare twin's own branches as origin's, where origin agrees", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin.git");
		const { from, head, origin } = await carried(
			undefined,
			{},
			async (tree) => {
				const url = await git(tree, "remote", "get-url", "origin");
				await git(home, "clone", "-q", "--bare", url, twinAt);
				await git(twinAt, "branch", "mine", "main");
			},
		);
		const tree = join(home, "src", "app");

		const { whole } = await arriveAt(
			home,
			from,
			fakeClock(),
			[],
			{},
			unlinkable,
		);

		expect(whole, "it arrived whole").toBe(true);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(head);
		const main = await git(origin, "rev-parse", "main");
		expect(
			await refsBeside(tree),
			"origin's main comes, and the twin's own branch origin lacks doesn't",
		).toBe(
			`refs/remotes/origin/HEAD ${main}\nrefs/remotes/origin/main ${main}`,
		);
	});

	it("keeps the view it took where the twin fetches its origin meanwhile", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from, head, main } = await carriedBeside(twinAt);
		// Once its pack has come, the twin's view of main moves to a commit
		// the tree never took.
		const moving: Exec = async (command, args) => {
			const done = await unlinkable(command, args);
			if (args.includes("fetch") && args.includes(join(twinAt, ".git"))) {
				await git(twinAt, "update-ref", "refs/remotes/origin/main", "mine");
			}
			return done;
		};

		const { whole, said } = await arriveAt(
			home,
			from,
			fakeClock(),
			[],
			{},
			moving,
		);

		expect(whole, "it arrived whole").toBe(true);
		expect(said[0], "sure of origin").not.toHaveProperty("unsure");
		const tree = join(home, "src", "app");
		expect(await git(tree, "rev-parse", "HEAD")).toBe(head);
		expect(
			await git(tree, "rev-parse", "refs/remotes/origin/main"),
			"it still views origin's main, as it was sent",
		).toBe(main);
	});

	it("bounds the taking by what is left of the hour its tree has", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from, head } = await carriedBeside(twinAt);
		const { through, fetches } = boundedFetches();
		const clock = fakeClock();
		// Learning that it can't link, as the clock reads it, takes ten minutes.
		const slow: Exec = async (command, args) => {
			if (command === "cat") return unlinkable(command, args);
			if (command !== "git" || !args.includes("--local")) {
				return through(command, args);
			}
			await clock.sleep(600_000);
			return unlinkable(command, args);
		};

		const { whole } = await arriveAt(home, from, clock, [], {}, slow);

		expect(whole, "it arrived whole").toBe(true);
		expect(await git(join(home, "src", "app"), "rev-parse", "HEAD")).toBe(head);
		const taken = fetches.filter(({ args }) =>
			args.includes(join(twinAt, ".git")),
		);
		expect(taken, "one fetch from the twin").toHaveLength(1);
		expect(taken[0]?.seconds, "within what is left of its hour").toBe(3000);
	});

	it("takes nothing once its tree's hour has run out", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from } = await carriedBeside(twinAt);
		const { through, fetches } = boundedFetches();
		const clock = fakeClock();
		// Learning that it can't link, as the clock reads it, takes the hour.
		const slow: Exec = async (command, args) => {
			if (command === "cat") return unlinkable(command, args);
			if (command !== "git" || !args.includes("--local")) {
				return through(command, args);
			}
			await clock.sleep(3_600_000);
			return unlinkable(command, args);
		};

		const { whole, said } = await arriveAt(home, from, clock, [], {}, slow);

		expect(whole, "a refused tree leaves the arrival not whole").toBe(false);
		expect(said[0]).toMatchObject({
			did: "refused",
			why: "It wasn't cloned, since the 3600 seconds its tree had to reach origin all told ran out.",
		});
		expect(fetches, "the twin was asked for nothing").toEqual([]);
		expect(readdirSync(join(home, "src")), "only the twin stands").toEqual([
			"twin",
		]);
	});

	it("says a taking was stopped, and leaves nothing of it", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from } = await carriedBeside(twinAt);
		const timeout = AbortSignal.timeout.bind(AbortSignal);
		vi.spyOn(AbortSignal, "timeout").mockImplementation((ms) =>
			// any time: an hour told as a second, which a twin that never
			// answers outlasts as it would the hour.
			timeout(ms === 3_600_000 ? 1000 : ms),
		);
		const silent: Exec = (command, args) => {
			const asksTwin =
				args.includes("fetch") && args.includes(join(twinAt, ".git"));
			if (command !== "git" || !asksTwin) {
				return unlinkable(command, args);
			}
			const at = args.indexOf("--") + 1;
			return exec(command, [
				"-c",
				"protocol.ext.allow=always",
				...args.slice(0, at),
				"ext::sh -c sleep% 30",
				...args.slice(at + 1),
			]);
		};

		const { whole, said } = await arriveAt(
			home,
			from,
			fakeClock(),
			[],
			{},
			silent,
		);

		expect(whole, "a refused tree leaves the arrival not whole").toBe(false);
		expect(said[0]).toMatchObject({
			did: "refused",
			why: `git couldn't clone ${join(twinAt, ".git")}: ${CANT_LINK}; and a pack of it didn't come: git was stopped after 3600 seconds.`,
		});
		expect(readdirSync(join(home, "src")), "only the twin stands").toEqual([
			"twin",
		]);
	});

	it("writes over nothing a clone that couldn't link left behind, refusing the tree", async () => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from } = await carriedBeside(twinAt);
		const halfMade: Exec = (command, args) => {
			if (command !== "git" || !args.includes("--local")) {
				return exec(command, args);
			}
			writeFileSync(join(args.at(-1) ?? "", "left"), "half made\n");
			return unlinkable(command, args);
		};

		const { whole, said } = await arriveAt(
			home,
			from,
			fakeClock(),
			[],
			{},
			halfMade,
		);

		expect(whole, "a refused tree leaves the arrival not whole").toBe(false);
		expect(said[0]).toMatchObject({
			did: "refused",
			why: `git couldn't clone ${join(twinAt, ".git")}: ${CANT_LINK}`,
		});
		expect(readdirSync(join(home, "src")), "only the twin stands").toEqual([
			"twin",
		]);
	});
});

describe("arriving beside a twin git can link to", () => {
	it("links every pack of the twin's, copying none", async ({ skip }) => {
		const home = folder(made, "arriving");
		const twinAt = join(home, "src", "twin");
		const { from, head, only } = await carriedBeside(twinAt);
		const kept = join(twinAt, ".git");
		const tree = join(home, "src", "app");
		const packs = packsIn(kept);
		// How the arrival's own clone went, and the packs it left as it
		// ended: git's later upkeep of a tree may fold them, which is no
		// doing of its clone's.
		const clone = { code: -1, said: "it wasn't asked for", files: [""] };
		const watched: Exec = async (command, args) => {
			const done = await exec(command, args);
			if (command === "git" && args.includes("--local")) {
				const into = join(args.at(-1) ?? "", ".git");
				clone.code = done.code;
				clone.said = done.stderr.trim();
				clone.files = packs.map((name) =>
					existsSync(join(into, "objects", "pack", name))
						? String(fileOf(into, name))
						: `no ${name}`,
				);
			}
			return done;
		};

		const { whole } = await arriveAt(home, from, fakeClock(), [], {}, watched);

		expect(whole, "it arrived whole").toBe(true);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(head);
		// Where git on a machine won't link in its temp folder, the tree
		// took a pack as any apart does: nothing linked to pin.
		if (clone.code !== 0) skip(`git didn't link its clone: ${clone.said}`);
		expect(
			clone.files,
			"each the twin's own file under a second name, not a copy",
		).toEqual(packs.map((name) => String(fileOf(kept, name))));
		expect(
			await git(tree, "cat-file", "-t", only),
			"so all the twin holds is here",
		).toBe("commit");
	});
});

describe("arriving beside a twin its disk reaches by another path", () => {
	/**
	 * A machine whose disk is mounted twice, as its mount table says: all
	 * of it at `whole`, and its folder `homes/x` at `home` as well. Real
	 * git, but a clone told to link into `home` by that name can't, as
	 * across two mounts of one disk, nor by any name where `links` is
	 * false. Answers each folder such a clone was asked to make and each
	 * fetch asked for.
	 */
	function mountedTwice(home: string, whole: string, links = true) {
		const table = [
			`21 1 8:0 / ${whole} rw,noatime - ext4 /dev/disk rw`,
			`22 1 8:0 /homes/x ${home} rw,noatime - ext4 /dev/disk rw`,
		].join("\n");
		const clones: string[] = [];
		const fetches: string[][] = [];
		const through: Exec = (command, args) => {
			if (command === "cat" && args.includes("/proc/self/mountinfo")) {
				return Promise.resolve({ code: 0, stdout: `${table}\n`, stderr: "" });
			}
			const into = args.at(-1) ?? "";
			if (command === "git" && args.includes("--local")) {
				clones.push(into);
				if (!links || into.startsWith(`${home}/`)) {
					return unlinkable(command, args);
				}
			}
			if (command === "git" && args.includes("fetch")) fetches.push([...args]);
			return exec(command, args);
		};
		return { through, clones, fetches };
	}

	/** A home, and the disk it lies on mounted whole, where `homes/x` is `under`. */
	function homeOnDisk(under?: string) {
		const home = folder(made, "arriving");
		const whole = folder(made, "whole");
		mkdirSync(join(whole, "homes"));
		symlinkSync(under ?? home, join(whole, "homes", "x"));
		return { home, whole, twinAt: join(home, "src", "twin") };
	}

	it("links the twin's packs by that path, taking no pack", async () => {
		const { home, whole, twinAt } = homeOnDisk();
		const { from, head, only } = await carriedBeside(twinAt);
		const kept = join(twinAt, ".git");
		const tree = join(home, "src", "app");
		const packs = packsIn(kept);
		const { through, clones, fetches } = mountedTwice(home, whole);
		// The packs as the clone that linked ends, before any upkeep of git's.
		const files: string[] = [];
		const watched: Exec = async (command, args) => {
			const done = await through(command, args);
			if (command === "git" && args.includes("--local") && done.code === 0) {
				const into = join(args.at(-1) ?? "", ".git");
				files.push(...packs.map((name) => String(fileOf(into, name))));
			}
			return done;
		};

		const arrived = await arriveAt(home, from, fakeClock(), [], {}, watched);

		expect(arrived.whole, "it arrived whole").toBe(true);
		expect(await git(tree, "rev-parse", "HEAD")).toBe(head);
		expect(
			clones.map((into) => into.slice(0, into.indexOf(".cloning-"))),
			"asked by the path it knows, then by the disk's other",
		).toEqual([tree, join(whole, "homes", "x", "src", "app")]);
		expect(files, "each pack the twin's own file, not a copy").toEqual(
			packs.map((name) => String(fileOf(kept, name))),
		);
		expect(
			fetches.filter((args) => args.includes(kept)),
			"no pack asked of the twin",
		).toEqual([]);
		expect(
			await git(tree, "cat-file", "-t", only),
			"so all the twin holds is here",
		).toBe("commit");
	});

	it("takes a pack where the other path its table names is another folder", async () => {
		const decoy = folder(made, "decoy");
		mkdirSync(join(decoy, "src"));
		const { home, whole, twinAt } = homeOnDisk(decoy);
		const { from, head } = await carriedBeside(twinAt);
		const { through, clones, fetches } = mountedTwice(home, whole);

		const arrived = await arriveAt(home, from, fakeClock(), [], {}, through);

		expect(arrived.whole, "it arrived whole").toBe(true);
		expect(await git(join(home, "src", "app"), "rev-parse", "HEAD")).toBe(head);
		expect(clones, "asked by the path it knows alone").toHaveLength(1);
		expect(readdirSync(join(decoy, "src")), "nothing made elsewhere").toEqual(
			[],
		);
		expect(
			fetches.filter((args) => args.includes(join(twinAt, ".git"))),
			"one pack asked of the twin",
		).toHaveLength(1);
	});

	it("takes a pack where git can't link by the other path either", async () => {
		const { home, whole, twinAt } = homeOnDisk();
		const { from, head } = await carriedBeside(twinAt);
		const { through, clones, fetches } = mountedTwice(home, whole, false);

		const arrived = await arriveAt(home, from, fakeClock(), [], {}, through);

		expect(arrived.whole, "it arrived whole").toBe(true);
		expect(await git(join(home, "src", "app"), "rev-parse", "HEAD")).toBe(head);
		expect(clones, "asked by both paths").toHaveLength(2);
		expect(
			fetches.filter((args) => args.includes(join(twinAt, ".git"))),
			"one pack asked of the twin",
		).toHaveLength(1);
	});
});
