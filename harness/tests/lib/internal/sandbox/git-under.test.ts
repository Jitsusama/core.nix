/**
 * A folder a sandbox writes, holding a repository a level or two down,
 * is written only around its git folder, so no command writes the
 * settings or hooks git runs at the person's next commit.
 */

import { describe, expect, it } from "vitest";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import {
	aroundGits,
	gitFolderAt,
	gitFoldersUnder,
	keptBare,
	keptUnder,
	MOST_AROUND,
	namedBare,
	writableAround,
} from "../../../../lib/internal/sandbox/git-under.ts";

/** A disk holding `paths`, a trailing slash naming a folder, and the `links` named. */
function diskOf(paths: readonly string[], links: readonly string[] = []): Disk {
	const kinds = new Map<string, "folder" | "file" | "link">();
	for (const given of paths) {
		const folder = given.endsWith("/");
		const path = folder ? given.slice(0, -1) : given;
		kinds.set(path, folder ? "folder" : "file");
		for (let up = path; up.lastIndexOf("/") > 0; ) {
			up = up.slice(0, up.lastIndexOf("/"));
			kinds.set(up, "folder");
		}
	}
	for (const link of links) kinds.set(link, "link");
	return {
		kind: (path) => kinds.get(path),
		entries: (folder) =>
			[...kinds.keys()]
				.filter((path) => path.slice(0, path.lastIndexOf("/")) === folder)
				.map((path) => path.slice(folder.length + 1)),
	};
}

/** A Wharf node's folder: its bare repository, the trees cut from it, and a file. */
const WORLD = [
	"/wharf/wharf.git/HEAD",
	"/wharf/wharf.git/config",
	"/wharf/wharf.git/hooks/",
	"/wharf/wharf.git/objects/",
	"/wharf/trees/zone/.git",
	"/wharf/trees/zone/README.md",
	"/wharf/notes.txt",
];

describe("the git folders a working folder holds", () => {
	it("finds a bare repository and a working one, a level or two down", () => {
		const disk = diskOf([
			...WORLD,
			"/wharf/src/thing/.git/config",
			"/wharf/src/thing/main.ts",
		]);
		expect(gitFoldersUnder("/wharf", disk)).toEqual([
			"/wharf/src/thing/.git",
			"/wharf/wharf.git",
		]);
	});

	it("takes a tree's .git file for no git folder", () => {
		const disk = diskOf(WORLD);
		expect(gitFolderAt("/wharf/trees/zone", disk)).toBeUndefined();
	});

	it("looks no deeper than two levels", () => {
		const disk = diskOf(["/work/a/b/c/.git/config"]);
		expect(gitFoldersUnder("/work", disk)).toEqual([]);
	});

	it("never takes the folder's own .git for a bare repository", () => {
		const disk = diskOf([
			"/work/clone/.git/HEAD",
			"/work/clone/.git/config",
			"/work/clone/.git/objects/",
			"/work/clone/main.ts",
		]);
		expect(gitFoldersUnder("/work/clone", disk)).toEqual([]);
	});

	// A clone's tests may hold a bare repository, which is the clone's
	// own work: keeping it would stop the clone's top taking new files.
	it("finds nothing below a clone's own top, its fixtures' repositories included", () => {
		const disk = diskOf([
			"/work/clone/.git/HEAD",
			"/work/clone/.git/objects/",
			"/work/clone/fixtures/repo.git/HEAD",
			"/work/clone/fixtures/repo.git/objects/",
			"/work/clone/main.ts",
		]);
		expect(gitFoldersUnder("/work/clone", disk)).toEqual([]);
		expect(gitFoldersUnder("/work/clone/fixtures", disk)).toEqual([]);
		expect(aroundGits(["/work/clone"], undefined, [], disk)).toEqual({
			runnable: [],
			written: ["/work/clone"],
		});
	});

	// A command can plant a `.git` at /wharf's top; the machine's grants
	// file, root's alone, still names world.git, so the keep holds.
	it("keeps a repository the machine names below a planted .git, at any depth", () => {
		const disk = diskOf([
			...WORLD,
			"/wharf/.git/HEAD",
			"/wharf/deep/er/down.git/HEAD",
			"/wharf/deep/er/down.git/objects/",
		]);
		const named = ["/wharf/wharf.git", "/wharf/deep/er/down.git"];
		expect(gitFoldersUnder("/wharf", disk)).toEqual([]);
		expect(keptUnder("/wharf", undefined, named, disk)).toEqual(named.sort());
		expect(aroundGits(["/wharf"], undefined, named, disk).runnable).toEqual([
			"/wharf",
		]);
	});

	it("names the bare repositories the machine grants, or grants inside", () => {
		const disk = diskOf([...WORLD, "/wharf/node-check/run.sh"]);
		const grants = {
			read: ["/wharf/wharf.git", "/wharf/node-check"],
			write: ["/wharf/trees", "/wharf/wharf.git/objects"],
		};
		expect(namedBare(grants, disk)).toEqual(["/wharf/wharf.git"]);
		expect(namedBare(undefined, disk)).toEqual([]);
	});

	// A command writing a granted folder could plant a HEAD and an
	// objects there, or above it, to have the grant kept from the next.
	it("names no folder granted write, nor the one holding it, for a planted HEAD and objects", () => {
		const disk = diskOf([
			...WORLD,
			"/wharf/trees/HEAD",
			"/wharf/trees/objects/",
			"/scratch/HEAD",
			"/scratch/objects/",
			"/scratch/cache/",
		]);
		const grants = {
			read: [],
			write: ["/wharf/trees", "/scratch/cache", "/wharf/wharf.git/objects"],
		};
		expect(namedBare(grants, disk)).toEqual(["/wharf/wharf.git"]);
	});

	// A machine may grant a bare repository write whole, as a node did
	// before its parts were granted one by one; it is named by its name.
	it("names a bare repository granted write whole, by its .git name alone", () => {
		const disk = diskOf([
			"/srv/mirror.git/HEAD",
			"/srv/mirror.git/objects/",
			"/srv/cache/HEAD",
			"/srv/cache/objects/",
		]);
		const grants = { read: [], write: ["/srv/mirror.git", "/srv/cache"] };
		expect(namedBare(grants, disk)).toEqual(["/srv/mirror.git"]);
	});

	// Wharf's node build refuses a grant of /wharf itself, so a node
	// names world.git only through what it grants inside: its write list
	// (world-node-git-keeps-its-config-from-the-fence) is all this has.
	it("keeps world.git under a node's own write grants, though /wharf is planted to lift it", () => {
		const planted = Array.from(
			{ length: MOST_AROUND + 1 },
			(_, at) => `/wharf/planted-${at}`,
		);
		const disk = diskOf([...WORLD, "/wharf/.git/HEAD", ...planted]);
		const grants = {
			read: [],
			write: [
				"/wharf/trees",
				"/wharf/wharf.git/objects",
				"/wharf/wharf.git/refs",
				"/wharf/wharf.git/logs",
				"/wharf/wharf.git/worktrees",
				"/dev/kvm",
			],
		};
		const named = namedBare(grants, disk);
		expect(named).toEqual(["/wharf/wharf.git"]);
		const { runnable, written } = aroundGits(
			["/wharf"],
			undefined,
			named,
			disk,
		);
		expect(runnable).toEqual(["/wharf"]);
		expect(written).not.toContain("/wharf");
		expect(written).not.toContain("/wharf/wharf.git");
	});

	it("keeps no named repository in the session's own scratch, wherever the command works", () => {
		const own = "/scratch/QUEST";
		const named = [`${own}/deep/er/mirror.git`, "/scratch/other.git"];
		const disk = diskOf([`${own}/deep/er/mirror.git/HEAD`]);
		expect(keptUnder("/scratch", own, named, disk)).toEqual([
			"/scratch/other.git",
		]);
		expect(keptUnder(own, own, named, disk)).toEqual([]);
	});

	it("keeps whole each bare repository but those in the session's own scratch", () => {
		const own = "/scratch/QUEST";
		expect(
			keptBare(
				[
					"/wharf/wharf.git",
					"/wharf/src/thing/.git",
					`${own}/mirror.git`,
					`${own}-other/mirror.git`,
				],
				own,
			),
		).toEqual(["/wharf/wharf.git", `${own}-other/mirror.git`]);
	});

	it("never walks into a link", () => {
		const disk = diskOf(["/work/linked/repo/.git/config"], ["/work/linked"]);
		expect(gitFoldersUnder("/work", disk)).toEqual([]);
	});

	// A shared cache of compiled code held 1.6 million files on one
	// machine, and asking each what it was took the walk past 5 s.
	it("asks nothing of the files it passes, where the folder's own listing says which entries are folders", () => {
		const files = Array.from({ length: 50 }, (_, index) => `file-${index}.mjs`);
		const held = diskOf([
			"/crowd/mirror.git/HEAD",
			"/crowd/mirror.git/objects/",
			...files.map((name) => `/crowd/${name}`),
		]);
		const asked: string[] = [];
		const disk: Disk = {
			kind: (path) => {
				asked.push(path);
				return held.kind(path);
			},
			entries: held.entries,
			folders: (folder) =>
				held
					.entries(folder)
					.filter((entry) => held.kind(`${folder}/${entry}`) === "folder"),
		};
		expect(gitFoldersUnder("/crowd", disk)).toEqual(["/crowd/mirror.git"]);
		expect(asked.filter((path) => path.startsWith("/crowd/file-"))).toEqual([]);
	});
});

describe("what a sandbox writes around them", () => {
	it("writes the whole folder where it holds no repository", () => {
		const disk = diskOf(["/work/thing/main.ts"]);
		expect(writableAround("/work", [], disk)).toEqual(["/work"]);
	});

	it("writes what lies beside the way to each git folder, never the git folder", () => {
		const disk = diskOf(WORLD);
		const gits = gitFoldersUnder("/wharf", disk);
		expect(writableAround("/wharf", gits, disk)).toEqual([
			"/wharf/notes.txt",
			"/wharf/trees",
		]);
	});

	it("leaves out the folders on the way to a deeper one, and writes what is beside it", () => {
		const disk = diskOf([
			"/work/src/repo/.git/config",
			"/work/src/other.ts",
			"/work/docs/a.md",
		]);
		const gits = gitFoldersUnder("/work", disk);
		expect(writableAround("/work", gits, disk)).toEqual([
			"/work/docs",
			"/work/src/other.ts",
		]);
	});

	it("grants no entry whose name holds a comma, which landrun would split, so it refuses nothing", () => {
		const disk = diskOf([...WORLD, "/wharf/a,b"]);
		const gits = gitFoldersUnder("/wharf", disk);
		expect(writableAround("/wharf", gits, disk)).toEqual([
			"/wharf/notes.txt",
			"/wharf/trees",
		]);
	});

	it("writes a folder whole whose only bare repository is in the session's own scratch", () => {
		const disk = diskOf([
			"/scratch/QUEST/mirror.git/HEAD",
			"/scratch/QUEST/mirror.git/objects/",
		]);
		expect(aroundGits(["/scratch/QUEST"], "/scratch/QUEST", [], disk)).toEqual({
			runnable: [],
			written: ["/scratch/QUEST"],
		});
	});

	it("grants no link beside the way, since a grant follows it", () => {
		const disk = diskOf(WORLD, ["/wharf/elsewhere"]);
		const gits = gitFoldersUnder("/wharf", disk);
		expect(writableAround("/wharf", gits, disk)).not.toContain(
			"/wharf/elsewhere",
		);
	});

	// Each entry is a rule of its own, and thousands would make every
	// strict command there fail for its arguments' length.
	it("writes a folder whole past the most entries it is written around", () => {
		const many = Array.from(
			{ length: MOST_AROUND + 1 },
			(_, index) => `/busy/file-${index}`,
		);
		const disk = diskOf([
			"/busy/mirror.git/HEAD",
			"/busy/mirror.git/objects/",
			...many,
		]);
		expect(aroundGits(["/busy"], undefined, [], disk)).toEqual({
			runnable: [],
			written: ["/busy"],
		});
		// One the machine names is never opened for a crowd a command made.
		expect(
			aroundGits(["/busy"], undefined, ["/busy/mirror.git"], disk).runnable,
		).toEqual(["/busy"]);
		const fewer = diskOf([
			"/busy/mirror.git/HEAD",
			"/busy/mirror.git/objects/",
			...many.slice(1),
		]);
		expect(aroundGits(["/busy"], undefined, [], fewer).runnable).toEqual([
			"/busy",
		]);
	});

	it("splits only the folders holding a repository, and runs each of those", () => {
		const disk = diskOf([...WORLD, "/scratch/build/out.o"]);
		expect(aroundGits(["/wharf", "/scratch"], undefined, [], disk)).toEqual({
			runnable: ["/wharf"],
			written: ["/wharf/notes.txt", "/wharf/trees", "/scratch"],
		});
	});
});
