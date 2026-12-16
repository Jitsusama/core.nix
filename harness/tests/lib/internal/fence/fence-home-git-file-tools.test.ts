/**
 * What pi's file tools are kept from in a repository that is an entry
 * of the home folder: the settings, hooks and worktrees a fenced
 * command is kept from there, and nothing else of it.
 */

import { describe, expect, it } from "vitest";
import {
	fenceArgs,
	fenceRefusesWrite,
} from "../../../../lib/internal/fence/fence.ts";
import type { Disk } from "../../../../lib/internal/fence/fence-disk.ts";

const HOME = "/home/someone";

/** What a git folder holds, as the fence asks of it. */
function gitAt(git: string): string[] {
	return [
		"HEAD",
		"config",
		"hooks/",
		"info/",
		"objects/",
		"refs/",
		"worktrees/",
	].map((name) => `${git}/${name}`);
}

/** A disk of `paths`, a folder where one ends in `/`. */
function diskOf(paths: readonly string[]): Disk {
	const kinds = new Map<string, "folder" | "file">();
	for (const given of paths) {
		const folder = given.endsWith("/");
		const path = folder ? given.slice(0, -1) : given;
		kinds.set(path, folder ? "folder" : "file");
		for (let up = path; up.lastIndexOf("/") > 0; ) {
			up = up.slice(0, up.lastIndexOf("/"));
			kinds.set(up, "folder");
		}
	}
	return {
		kind: (path) => kinds.get(path),
		entries: (folder) =>
			[...kinds.keys()]
				.filter((path) => path.slice(0, path.lastIndexOf("/")) === folder)
				.map((path) => path.slice(folder.length + 1)),
	};
}

describe("what pi's file tools are kept from in a repository the home folder holds", () => {
	const project = `${HOME}/project/.git`;
	const hidden = `${HOME}/.dotfiles/.git`;
	const bare = `${HOME}/.notes.git`;
	const disk = diskOf([
		...gitAt(project),
		`${project}/index`,
		`${HOME}/project/readme.md`,
		...gitAt(hidden),
		`${hidden}/worktrees/mine/HEAD`,
		`${hidden}/worktrees/other/HEAD`,
		`${HOME}/.dotfiles/vimrc`,
		...gitAt(bare),
	]);
	const place = {
		home: HOME,
		runtimeDir: undefined,
		cwd: `${HOME}/project`,
	};
	const refused = (path: string) => fenceRefusesWrite(path, place, disk);

	it("refuses the settings, hooks and info of the one the session works in", () => {
		for (const path of [
			`${project}/config`,
			`${project}/config.worktree`,
			`${project}/hooks`,
			`${project}/hooks/pre-commit`,
			`${project}/info/attributes`,
			`${project}/worktrees/other/config.worktree`,
		]) {
			expect(refused(path), `${path} written`).toBe(true);
		}
	});

	it("refuses them in a hidden entry that is a repository, working or bare", () => {
		for (const path of [
			`${hidden}/config`,
			`${hidden}/hooks/post-checkout`,
			`${hidden}/info/attributes`,
			`${bare}/config`,
			`${bare}/hooks/reference-transaction`,
		]) {
			expect(refused(path), `${path} written`).toBe(true);
		}
	});

	it("leaves the tree and what a commit writes as they were", () => {
		for (const path of [
			`${HOME}/project/readme.md`,
			`${HOME}/project/hooks/notes.md`,
			`${HOME}/project/src/info/config`,
			`${project}/index`,
			`${project}/refs/heads/main`,
			`${project}/objects/ab/cd`,
			`${HOME}/.dotfiles/vimrc`,
			`${HOME}/.dotfiles/config`,
			`${hidden}/index`,
			`${bare}/refs/heads/main`,
		]) {
			expect(refused(path), `${path} refused`).toBe(false);
		}
	});

	it("leaves a tree the session writes its own git folder, but for what points it elsewhere", () => {
		const own = `${hidden}/worktrees/mine`;
		const held = { ...place, cwd: "/work/tree", ownGitFolder: own };
		const asked = (path: string) => fenceRefusesWrite(path, held, disk);
		for (const path of [`${own}/index`, `${own}/HEAD`, `${own}/logs/HEAD`]) {
			expect(asked(path), `${path} refused`).toBe(false);
		}
		for (const path of [
			`${own}/commondir`,
			`${own}/gitdir`,
			`${own}/config.worktree`,
			`${hidden}/worktrees/other/HEAD`,
			`${hidden}/worktrees/made/commondir`,
		]) {
			expect(asked(path), `${path} written`).toBe(true);
		}
	});

	it("refuses every path the fence binds read-only for a command in such a repository", () => {
		const args = fenceArgs(place, disk);
		const kept = args
			.map((word, at) =>
				word === "--ro-bind" && args[at + 1] === args[at + 2]
					? (args[at + 1] ?? "")
					: "",
			)
			.filter((path) =>
				[project, hidden, bare].some((git) => path.startsWith(`${git}/`)),
			);
		expect(kept.length, "names bound read-only in the three").toBe(12);
		for (const path of kept) {
			expect(refused(path), `${path} written`).toBe(true);
			expect(refused(`${path}/made`), `${path}/made written`).toBe(true);
		}
	});
});
