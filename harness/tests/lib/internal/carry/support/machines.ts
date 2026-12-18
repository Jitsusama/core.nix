/**
 * Two machines' homes and a bare origin, for carrying work between them
 * through real git: a fake exec would answer whatever it was told and
 * prove nothing about a bundle or a patch.
 */

import { execFile } from "node:child_process";
import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { type Exec, spawnExec } from "../../../../../lib/core/exec/index.ts";
import type { HandedTree } from "../../../../../lib/internal/carry/handover.ts";
import {
	gitIn,
	type ViewGit,
} from "../../../../../lib/internal/carry/origin-view.ts";
import { freshRepo, git } from "../../../../support/git-fixture.ts";

const run = promisify(execFile);

/** git as the library runs it: unattended, never prompting. */
export const exec = spawnExec();

/** The git an arrival runs in the tree at `path`. */
export const viewOf = (path: string): ViewGit => gitIn(exec, path);

/** A folder of its own, at its real path; `made` keeps it for removal. */
export function folder(made: string[], name: string): string {
	const dir = realpathSync(mkdtempSync(join(tmpdir(), `carry-${name}-`)));
	made.push(dir);
	return dir;
}

/** Removes every folder `made` holds. */
export function removeAll(made: string[]): void {
	for (const dir of made.splice(0))
		rmSync(dir, { recursive: true, force: true });
}

/** Whether anything lies at `path`, said so a failed expect names which. */
export const lies = (path: string) =>
	statSync(path, { throwIfNoEntry: false }) ? "there" : "gone";

/** A bare origin holding `main` with one commit. */
export async function bareOrigin(made: string[]): Promise<string> {
	const seed = await freshRepo("carry-seed");
	made.push(seed);
	const origin = join(folder(made, "origin"), "origin.git");
	await run("git", ["clone", "-q", "--bare", seed, origin]);
	return origin;
}

/** A clone of `origin` at `path`, able to commit. */
export async function cloneAt(origin: string, path: string): Promise<string> {
	mkdirSync(join(path, ".."), { recursive: true });
	await run("git", ["clone", "-q", origin, path]);
	await git(path, "config", "user.email", "test@example.com");
	await git(path, "config", "user.name", "Test");
	await git(path, "config", "commit.gpgsign", "false");
	return path;
}

/** Commits `file` holding `text` in the tree at `path`. */
export async function commit(
	path: string,
	file: string,
	text: string,
): Promise<string> {
	writeFileSync(join(path, file), text);
	await git(path, "add", file);
	await git(path, "commit", "-q", "-m", `add ${file}`);
	return git(path, "rev-parse", "HEAD");
}

/**
 * A clone of an origin of its own, named `name` under a home of its
 * own, whose newest commit has git ignore logs: the tree and that
 * commit.
 */
export async function cloneIgnoringLogs(
	made: string[],
	name: string,
): Promise<{ readonly tree: string; readonly at: string }> {
	const tree = await cloneAt(
		await bareOrigin(made),
		join(folder(made, "home"), name),
	);
	return { tree, at: await commit(tree, ".gitignore", "*.log\n") };
}

/** Takes the tree at `path` off its branch, at the commit it is on. */
export async function detach(path: string): Promise<void> {
	await git(path, "checkout", "-q", "--detach");
}

/**
 * A clone of `origin` at `path` on the branch `topic-<name>`, a branch
 * of its own, with a commit no remote has.
 */
export async function cloneAhead(
	origin: string,
	path: string,
	name: string,
): Promise<string> {
	const tree = await cloneAt(origin, path);
	await git(tree, "checkout", "-q", "-b", `topic-${name}`);
	await commit(tree, "work.txt", `made in ${name}\n`);
	return tree;
}

/**
 * A tree to hand an arrival, placed at `path` within the home it
 * arrives in: its bundle, in the handover's folder `from`, holds what
 * a checkout elsewhere has on `topic-app` that no remote has.
 */
export async function handedAhead(made: string[], path: string) {
	const origin = await bareOrigin(made);
	const leaving = await cloneAhead(
		origin,
		join(folder(made, "leaving"), "app"),
		"app",
	);
	const head = await git(leaving, "rev-parse", "HEAD");
	const from = folder(made, "handover");
	await git(
		leaving,
		"bundle",
		"create",
		"-q",
		join(from, "app.bundle"),
		"origin/main..topic-app",
	);
	const home = folder(made, "arriving");
	const tree: HandedTree = {
		path,
		origin,
		branch: "topic-app",
		head,
		needs: [],
		bundle: "app.bundle",
		own: true,
	};
	return { origin, head, from, home, tree };
}

/**
 * Cuts `count` worktrees of `checkout` in the folder `under`, each
 * `app-<n>` on `topic-<n>` with a commit no remote has and a change:
 * where each lies and the commit it stands at.
 */
export async function worktreesOf(
	checkout: string,
	under: string,
	count: number,
): Promise<{ trees: string[]; heads: string[] }> {
	const trees: string[] = [];
	const heads: string[] = [];
	for (let at = 0; at < count; at++) {
		const tree = join(under, `app-${at}`);
		await git(checkout, "worktree", "add", "-q", "-b", `topic-${at}`, tree);
		heads.push(await commit(tree, `work-${at}.txt`, `made in ${at}\n`));
		writeFileSync(join(tree, "README.md"), `changed in ${at}\n`);
		trees.push(tree);
	}
	return { trees, heads };
}

/** The tree a git's words name with `-C`, at its real path. */
export function treeNamed(args: readonly string[]): string | undefined {
	const at = args.indexOf("-C");
	const named = at === -1 ? undefined : args[at + 1];
	if (named === undefined) return undefined;
	try {
		return realpathSync(named);
	} catch {
		return named;
	}
}

/** The arrival's own git, and each command it was asked for, in `outside`. */
export function ranAsItself(): { outside: string[]; asItself: Exec } {
	const outside: string[] = [];
	return {
		outside,
		asItself: (command, args) => {
			outside.push([command, ...args].join(" "));
			return exec(command, args);
		},
	};
}

/**
 * Whether the repository of `tree` holds `file`'s bytes as an object,
 * as it does once a git of its own has hashed that file.
 */
export async function holdsBytesOf(
	tree: string,
	file: string,
): Promise<boolean> {
	const id = await run("git", ["hash-object", "--no-filters", file]);
	const has = await exec("git", [
		"-C",
		tree,
		"cat-file",
		"-e",
		id.stdout.trim(),
	]);
	return has.code === 0;
}
