/**
 * The clones the fence finds in the home folder's state and data, and
 * what it keeps of each: which folders the walk takes for one, and that
 * a fenced command and pi's file tools are kept from a found clone's
 * settings and hooks while its tree and what a commit writes stay
 * writable. The same for the one clone kept by its name, Nix's store
 * of fetched sources in the home folder's cache.
 */

import { describe, expect, it } from "vitest";
import {
	fenceArgs,
	fenceRefusesWrite,
} from "../../../../lib/internal/fence/fence.ts";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import {
	CLONE_DEPTH,
	homeClones,
} from "../../../../lib/internal/fence/fence-home-clones.ts";
import { seatbeltProfile } from "../../../../lib/internal/fence/fence-seatbelt.ts";
import { diskOf } from "./support/disk-of.ts";

const HOME = "/home/someone";
const STATE = `${HOME}/.local/state`;
const SHARE = `${HOME}/.local/share`;
const NIX_STORE = `${HOME}/.cache/nix/tarball-cache-v2`;

/** What a git folder holds, as the walk and the fence ask of it. */
function gitAt(git: string): string[] {
	return ["HEAD", "config", "hooks/", "info/", "objects/", "refs/"].map(
		(name) => `${git}/${name}`,
	);
}

describe("the clones found in the home folder's state and data", () => {
	it("finds a working clone and a bare one at each level down to the third", () => {
		const gits = [
			`${SHARE}/bottle/.git`,
			`${STATE}/behind/core.git`,
			`${STATE}/net/core/.git`,
			`${STATE}/net/train/checkout/.git`,
			`${SHARE}/someone/sites/living/.git`,
			`${SHARE}/backup/quests.git`,
		];
		const disk = diskOf([...gits.flatMap(gitAt), `${STATE}/net/needs.jsonl`]);
		expect(homeClones(HOME, disk)).toEqual([...gits].sort());
	});

	it("finds none a level deeper than it looks", () => {
		const deep = `${STATE}/a/b/c/clone/.git`;
		expect(CLONE_DEPTH, "the depth this case is laid for").toBe(3);
		expect(homeClones(HOME, diskOf(gitAt(deep)))).toEqual([]);
	});

	it("stops at a repository, so a clone in a clone's tree is the tree's own", () => {
		const outer = `${STATE}/net/core/.git`;
		const inner = `${STATE}/net/core/fixture/.git`;
		const disk = diskOf([...gitAt(outer), ...gitAt(inner)]);
		expect(homeClones(HOME, disk)).toEqual([outer]);
	});

	it("passes by what the fence keeps read-only whole", () => {
		const disk = diskOf([
			...gitAt(`${STATE}/cadence/core.git`),
			...gitAt(`${STATE}/pi/work/clone/.git`),
			...gitAt(`${SHARE}/nvim/lazy/plugin/.git`),
			...gitAt(`${STATE}/cadence/other.git`),
		]);
		expect(homeClones(HOME, disk)).toEqual([`${STATE}/cadence/other.git`]);
	});

	it("finds a hidden folder that is a clone, and no clone through a hidden folder", () => {
		const hidden = `${SHARE}/.kept/.git`;
		const disk = diskOf([
			...gitAt(hidden),
			...gitAt(`${SHARE}/.cache/clone/.git`),
		]);
		expect(homeClones(HOME, disk)).toEqual([hidden]);
	});

	it("follows no link, at a clone's place or on the way to one", () => {
		const disk = diskOf(
			[...gitAt(`${STATE}/linked/.git`), ...gitAt(`${STATE}/way/clone/.git`)],
			[`${STATE}/linked`, `${STATE}/way`],
		);
		expect(homeClones(HOME, disk)).toEqual([]);
	});

	it("finds none in a state folder that is a link", () => {
		const disk = diskOf(gitAt(`${STATE}/net/core/.git`), [STATE]);
		expect(homeClones(HOME, disk)).toEqual([]);
	});

	it("finds Nix's store of fetched sources by its name in the cache, and nothing beside it there", () => {
		const disk = diskOf([
			...gitAt(NIX_STORE),
			...gitAt(`${HOME}/.cache/nix/gitv3/one`),
			...gitAt(`${HOME}/.cache/other/.git`),
		]);
		expect(homeClones(HOME, disk)).toEqual([NIX_STORE]);
	});

	it("finds no store where its folder is no repository, or lies through a link", () => {
		expect(homeClones(HOME, diskOf([`${NIX_STORE}/notes`]))).toEqual([]);
		for (const link of [`${HOME}/.cache`, `${HOME}/.cache/nix`, NIX_STORE]) {
			const disk = diskOf(gitAt(NIX_STORE), [link]);
			expect(homeClones(HOME, disk), `a link at ${link}`).toEqual([]);
		}
	});

	it("takes a tree whose .git is a file for no clone, and looks no deeper in it", () => {
		const disk = diskOf([
			`${STATE}/tree/.git`,
			...gitAt(`${STATE}/tree/inner/.git`),
		]);
		expect(homeClones(HOME, disk)).toEqual([]);
	});

	it("asks a disk that lists its folders nothing of the files beside them", () => {
		const git = `${STATE}/net/core/.git`;
		const plain = diskOf([...gitAt(git), `${STATE}/net/needs.jsonl`]);
		const asked: string[] = [];
		const disk: Disk = {
			kind(path) {
				asked.push(path);
				return plain.kind(path);
			},
			entries: () => {
				throw new Error("the walk listed every entry");
			},
			folders: (folder) =>
				plain
					.entries(folder)
					.filter((entry) => plain.kind(`${folder}/${entry}`) === "folder"),
		};
		expect(homeClones(HOME, disk)).toEqual([git]);
		expect(asked, "a file was asked about").not.toContain(
			`${STATE}/net/needs.jsonl`,
		);
	});
});

describe("what a walk keeps of the folders it read", () => {
	/** A disk of `paths` that marks each folder, and counts what is read of it. */
	function marked(paths: readonly string[], home: string) {
		let plain = diskOf(paths);
		const marks = new Map<string, number>();
		const unsettled = new Set<string>();
		const read: string[] = [];
		const disk: Disk = {
			kind(path) {
				if (path.startsWith(`${home}/.local/`)) read.push(path);
				return plain.kind(path);
			},
			entries(folder) {
				read.push(folder);
				return plain.entries(folder);
			},
			changed: (folder) =>
				plain.kind(folder) === "folder"
					? {
							mark: `${folder}:${marks.get(folder) ?? 0}`,
							settled: !unsettled.has(folder),
						}
					: undefined,
		};
		return {
			disk,
			read,
			unsettled,
			/** Lay `more` on the disk, moving the mark of each of `folders`. */
			change(more: readonly string[], folders: readonly string[]) {
				plain = diskOf([...paths, ...more]);
				for (const folder of folders) {
					marks.set(folder, (marks.get(folder) ?? 0) + 1);
				}
			},
		};
	}

	it("reads nothing again of a folder whose mark hasn't moved", () => {
		const home = "/home/kept";
		const git = `${home}/.local/state/net/core/.git`;
		const { disk, read } = marked(gitAt(git), home);
		expect(homeClones(home, disk)).toEqual([git]);
		read.length = 0;
		expect(homeClones(home, disk)).toEqual([git]);
		// Only whether each of the two is a folder still.
		expect(read, "read again").toEqual([
			`${home}/.local/state`,
			`${home}/.local/share`,
		]);
	});

	it("finds a clone made since, by the mark of the folder it was made in", () => {
		const home = "/home/made";
		const net = `${home}/.local/state/net`;
		const { disk, change } = marked(gitAt(`${net}/core/.git`), home);
		homeClones(home, disk);
		change(gitAt(`${net}/train/.git`), [net, `${net}/train`]);
		expect(homeClones(home, disk)).toEqual([
			`${net}/core/.git`,
			`${net}/train/.git`,
		]);
	});

	it("finds a folder turned into a clone, by its own mark", () => {
		const home = "/home/turned";
		const plain = `${home}/.local/share/notes`;
		const { disk, change } = marked([`${plain}/page.md`], home);
		expect(homeClones(home, disk)).toEqual([]);
		change(gitAt(`${plain}/.git`), [plain]);
		expect(homeClones(home, disk)).toEqual([`${plain}/.git`]);
	});

	it("keeps nothing of a folder changed too lately to tell a later change from", () => {
		const home = "/home/lately";
		const plain = `${home}/.local/share/notes`;
		const { disk, change, unsettled } = marked([`${plain}/page.md`], home);
		unsettled.add(plain);
		homeClones(home, disk);
		// Made in the instant of the last read: the mark stays as it was.
		change(gitAt(`${plain}/.git`), []);
		expect(homeClones(home, disk)).toEqual([`${plain}/.git`]);
	});
});

describe("what the fence keeps of a clone in the home folder's state and data", () => {
	const working = `${SHARE}/someone/sites/site/.git`;
	const bare = `${STATE}/behind/core.git`;
	const disk = diskOf([
		...gitAt(working),
		`${working}/index`,
		`${SHARE}/someone/sites/site/page.html`,
		...gitAt(bare),
		`${bare}/worktrees/`,
	]);
	const place = { home: HOME, runtimeDir: undefined };
	const args = fenceArgs(place, disk);
	const bound = (flag: string, path: string) =>
		args.some(
			(word, at) =>
				word === flag && args[at + 1] === path && args[at + 2] === path,
		);

	it("binds each clone's settings, hooks and info read-only", () => {
		for (const git of [working, bare]) {
			for (const name of ["config", "hooks", "info"]) {
				expect(bound("--ro-bind", `${git}/${name}`), `${git}/${name}`).toBe(
					true,
				);
			}
		}
	});

	it("binds nothing where a clone has no such name yet", () => {
		expect(
			bound("--ro-bind", `${working}/config.worktree`),
			"a name not there was bound",
		).toBe(false);
	});

	it("leaves a clone's tree, its git folder and its worktrees as writable as they were", () => {
		for (const path of [
			`${SHARE}/someone/sites/site`,
			working,
			`${working}/objects`,
			bare,
			`${bare}/worktrees`,
		]) {
			expect(bound("--ro-bind", path), `${path} kept`).toBe(false);
		}
	});

	it("keeps pi's file tools from a clone's settings and hooks, and from nothing else of it", () => {
		const refused = (path: string) => fenceRefusesWrite(path, place, disk);
		for (const path of [
			`${working}/config`,
			`${working}/config.worktree`,
			`${working}/hooks/pre-commit`,
			`${working}/info/attributes`,
			`${bare}/config`,
			`${bare}/hooks/reference-transaction`,
		]) {
			expect(refused(path), `${path} written`).toBe(true);
		}
		for (const path of [
			`${SHARE}/someone/sites/site/page.html`,
			`${SHARE}/someone/sites/site/hooks/notes.md`,
			`${working}/index`,
			`${working}/refs/heads/main`,
			`${bare}/worktrees/tree/HEAD`,
			`${STATE}/behind/config`,
		]) {
			expect(refused(path), `${path} refused`).toBe(false);
		}
	});

	it("leaves a clone in the session's own quest folder as writable as that folder", () => {
		const root = `${SHARE}/quests`;
		const own = `${root}/QEST-1`;
		const git = `${own}/.git`;
		const mine = diskOf(gitAt(git));
		const at = { ...place, share: { root, own } };
		const given = fenceArgs(at, mine);
		expect(
			given.some(
				(word, index) =>
					word === "--ro-bind" && given[index + 1] === `${git}/config`,
			),
			"its settings bound read-only",
		).toBe(false);
		expect(
			fenceRefusesWrite(`${git}/config`, at, mine),
			"its settings refused to pi's file tools",
		).toBe(false);
	});
});

describe("what the fence keeps of Nix's store of fetched sources", () => {
	const disk = diskOf([...gitAt(NIX_STORE), `${NIX_STORE}/objects/pack/`]);
	const place = { home: HOME, runtimeDir: undefined };
	const args = fenceArgs(place, disk);
	const kept = ["config", "hooks", "info"].map(
		(name) => `${NIX_STORE}/${name}`,
	);
	const readOnly = (path: string) =>
		args.some(
			(word, at) =>
				word === "--ro-bind" && args[at + 1] === path && args[at + 2] === path,
		);

	it("binds its settings, hooks and info read-only for a command, and not its packs or refs", () => {
		for (const path of kept) expect(readOnly(path), path).toBe(true);
		for (const path of [
			NIX_STORE,
			`${NIX_STORE}/objects`,
			`${NIX_STORE}/objects/pack`,
			`${NIX_STORE}/refs`,
		]) {
			expect(readOnly(path), `${path} kept`).toBe(false);
		}
	});

	it("says the same to a Mac's fence", () => {
		const { profile } = seatbeltProfile(args, {
			sockets: [],
			real: (path) => path,
		});
		for (const path of kept) {
			expect(profile, path).toContain(`(deny file-write* (subpath "${path}"))`);
		}
	});

	it("keeps pi's file tools from them, and not from its packs or refs", () => {
		const refused = (path: string) => fenceRefusesWrite(path, place, disk);
		for (const path of [
			`${NIX_STORE}/config`,
			`${NIX_STORE}/hooks/pre-commit`,
			`${NIX_STORE}/info/attributes`,
		]) {
			expect(refused(path), `${path} written`).toBe(true);
		}
		for (const path of [
			`${NIX_STORE}/objects/pack/pack-1.pack`,
			`${NIX_STORE}/refs/heads/main`,
			`${HOME}/.cache/nix/config`,
		]) {
			expect(refused(path), `${path} refused`).toBe(false);
		}
	});
});
