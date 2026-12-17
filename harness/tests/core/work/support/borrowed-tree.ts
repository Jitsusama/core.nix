/**
 * What the borrowed-tree bundling cases stand on: a store and a tree
 * that borrows its objects, made by real git, and a git that can be
 * stopped at one question.
 */

import { execFile } from "node:child_process";
import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach } from "vitest";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";

type Said = { code: number; stdout: string; stderr: string };

/** An exec over real processes, shaped the way the library expects. */
export const exec = (command: string, args: readonly string[]) =>
	new Promise<Said>((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code:
					error === null ? 0 : typeof error.code === "number" ? error.code : 1,
				stdout: stdout ?? "",
				stderr: stderr ?? "",
			}),
		),
	);

/** The exec above, but for a git asked with `word`, which ends as `said`. */
export const endingAt =
	(word: string, said: Said) => (command: string, args: readonly string[]) =>
		args.includes(word) ? Promise.resolve(said) : exec(command, args);

/** The exec above, but for a git asked of the store with `word`, which ends as `said`. */
export const storeEndingAt =
	(word: string, said: Said) => (command: string, args: readonly string[]) =>
		args[0]?.startsWith("--git-dir=") === true &&
		args.some((arg) => arg.startsWith(word))
			? Promise.resolve(said)
			: exec(command, args);

/** Whether git is asked with `args` which refs stand at a commit. */
export const asksWhatStandsAt = (args: readonly string[]): boolean =>
	args.some((arg) => arg.startsWith("--format=%(if:equals="));

/**
 * Whether git is asked with `args` which refs name a commit: those
 * that hold it, or those that stand at it.
 */
export const asksWhatNames = (args: readonly string[]): boolean =>
	asksWhatStandsAt(args) || args.some((arg) => arg.startsWith("--contains="));

/** The exec above, but for a store asked what names a commit, which ends as `said`. */
export const storeNamingAs =
	(said: Said) => (command: string, args: readonly string[]) =>
		args[0]?.startsWith("--git-dir=") === true && asksWhatNames(args)
			? Promise.resolve(said)
			: exec(command, args);

/** A git that was stopped before it answered. */
export const STOPPED: Said = { code: 143, stdout: "", stderr: "" };

/** Where the tree's origin is said to be. */
export const ORIGIN = "https://example.com/r.git";

// Every folder made here goes after each test of the file that
// imports this, which vitest loads apart from every other file.
let dirs: string[] = [];
afterEach(() => {
	for (const dir of dirs) disposeRepo(dir);
	dirs = [];
});

/** A folder of its own, removed after the test. */
export function folder(name: string): string {
	const made = realpathSync(mkdtempSync(join(tmpdir(), `borrowed-${name}-`)));
	dirs.push(made);
	return made;
}

/** A repository of its own, removed after the test. */
export async function repository(name: string): Promise<string> {
	const made = await freshRepo(name);
	dirs.push(made);
	return made;
}

/** One more commit on the branch the repo at `repo` is on; its id. */
export async function commit(repo: string, name: string): Promise<string> {
	writeFileSync(join(repo, `${name}.txt`), `${name}\n`);
	await git(repo, "add", ".");
	await git(repo, "commit", "-q", "-m", name);
	return git(repo, "rev-parse", "HEAD");
}

/**
 * A store on `main`, three commits long, and a tree that borrows its
 * objects, names an origin and views no remote's branch, on `topic`
 * at the store's main. The store is answered as its git folder.
 */
export async function borrowing(): Promise<{
	lender: string;
	store: string;
	tree: string;
	main: string;
}> {
	const lender = await repository("borrowed-lender");
	await commit(lender, "second");
	const main = await commit(lender, "third");
	const tree = folder("tree");
	await git(tree, "init", "-q", "-b", "main");
	writeFileSync(
		join(tree, ".git", "objects", "info", "alternates"),
		`${join(lender, ".git", "objects")}\n`,
	);
	await git(tree, "config", "user.email", "test@example.com");
	await git(tree, "config", "user.name", "Test");
	await git(tree, "config", "commit.gpgsign", "false");
	await git(tree, "config", "remote.origin.url", ORIGIN);
	await git(tree, "checkout", "-q", "-b", "topic", main);
	return { lender, store: join(lender, ".git"), tree, main };
}

/**
 * A commit past the store's main that only its view of the remote
 * `remote`, said to be at `url`, holds; its id.
 */
export async function viewedBy(
	lender: string,
	remote: string,
	url: string,
): Promise<string> {
	await git(lender, "config", `remote.${remote}.url`, url);
	await git(lender, "checkout", "-q", "--detach");
	const ahead = await commit(lender, "ahead");
	await git(lender, "update-ref", `refs/remotes/${remote}/main`, ahead);
	await git(lender, "checkout", "-q", "main");
	return ahead;
}
