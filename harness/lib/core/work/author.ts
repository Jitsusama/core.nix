/**
 * Recording work: staging, committing, and moving onto a branch.
 *
 * The history facet reads a tree and this one writes to it, kept
 * apart because reading is safe and writing is not. A consumer
 * that only wants to know whether a tree is dirty should not be
 * handed the ability to commit in it.
 *
 * Names are checked here rather than left to git, and not only for
 * the names git would reject anyway. The dangerous ones are the
 * names git accepts: a branch called `-rf` is a valid ref and a
 * flag to every command that later takes it, so it has to be
 * refused before it reaches a command line rather than after.
 */

import { lstat } from "node:fs/promises";
import { resolve } from "node:path";
// The leaf rather than the barrel, so a working layer that never draws anything
// does not pull the TUI in behind one string helper.
import { count, verb } from "../../ui/count.ts";
import { displayPath } from "../../ui/path.ts";
import {
	EXIT_ABORTED,
	type Exec,
	type ExecResult,
	run,
} from "../exec/index.ts";

/** What a commit says. */
export interface CommitMessage {
	subject: string;
	body?: string;
}

/** Where a new branch starts. */
export interface BranchOptions {
	from?: string;
}

/** Writing to a tree. */
export interface WorkAuthor {
	/** Stage these paths, or everything when none are named. */
	stage(treePath: string, paths?: readonly string[]): Promise<void>;
	/** Record what is staged. */
	commit(treePath: string, message: CommitMessage): Promise<void>;
	/**
	 * Create a branch and check it out. Answers what went undone once
	 * the branch stood, to be said on, or nothing.
	 */
	branch(
		treePath: string,
		name: string,
		options?: BranchOptions,
	): Promise<string | undefined>;
}

/**
 * Characters and shapes a ref may not carry.
 *
 * This is git's own `check-ref-format` rule set, minus the parts
 * that need a repo to answer, plus the leading dash. Doing it as a
 * deny list rather than an allow list is deliberate: branch names
 * legitimately carry slashes, dots and unicode, and an allow list
 * narrow enough to be safe would refuse names people already use.
 */
const UNSAFE_IN_REF = /[\s~^:?*[\\]|\.\.|^-|^\/|\/$|\.lock$|^$/;

/**
 * Highest code point that is a control character, plus delete.
 *
 * Tested by code point rather than folded into the pattern above,
 * because a regex holding literal control characters is
 * unreadable and reads to a linter as a mistake. The intent is the
 * same and the check is easier to be sure of.
 */
function hasControlCharacter(name: string): boolean {
	for (const character of name) {
		const code = character.codePointAt(0);
		if (code === undefined) continue;
		if (code <= 0x1f || code === 0x7f) return true;
	}
	return false;
}

/**
 * A ref name, trimmed, or nothing when it is not safe to use.
 *
 * Returns the name rather than a boolean so a caller cannot check
 * one string and then pass a different one, which is the shape of
 * mistake that makes a validator decorative.
 */
export function safeBranchName(name: string): string | undefined {
	const trimmed = name?.trim() ?? "";
	if (trimmed === "") return undefined;
	if (hasControlCharacter(trimmed)) return undefined;
	if (UNSAFE_IN_REF.test(trimmed)) return undefined;
	return trimmed;
}

/**
 * Why a ref's full name can't be a branch to make, or nothing when
 * `name` isn't one.
 *
 * Git takes `refs/remotes/origin/main` as a new branch's name and
 * makes `refs/heads/refs/remotes/origin/main`, which then shadows
 * origin's main wherever it is named in full. Nobody means that, so
 * the name is refused with the short one it most likely meant.
 */
export function fullRefRefusal(name: string): string | undefined {
	if (!name.startsWith("refs/")) return undefined;
	const short = name.replace(/^refs\/(?:heads\/|remotes\/[^/]+\/|tags\/)?/, "");
	return (
		`${name} is a ref's full name, and a branch made from it would sit at ` +
		`refs/heads/${name}, shadowing it. To work on a branch, name the branch ` +
		`itself, such as ${short}; to start from ${name}, give it as where the ` +
		"branch starts."
	);
}

/** How long a whole branch name should stay under, by convention. */
export const BRANCH_NAME_BUDGET = 40;

/**
 * Where a branch name departs from the house convention.
 *
 * Advice, not a verdict. {@link safeBranchName} decides what git will
 * accept and this decides what the convention prefers, and the two
 * must not be confused: a name git accepts is workable, and a repo
 * with its own conventions is entitled to it. So this decorates the
 * answer rather than blocking the branch, which is the same shape as
 * every other caution here.
 *
 * The `username/` prefix is checked for shape and not for identity.
 * Who the authenticated user is belongs to whatever hosts the repo,
 * and this layer speaks git; asking a forge would put a network call
 * behind making a branch.
 */
export function namingComplaints(name: string): string[] {
	const said: string[] = [];
	if (!name.includes("/")) {
		said.push(
			"it has no username prefix, and the form is username/what-it-does",
		);
	}
	if (name.length > BRANCH_NAME_BUDGET) {
		said.push(
			`it is ${name.length} characters and the convention keeps them under ${BRANCH_NAME_BUDGET}`,
		);
	}
	if (name !== name.toLowerCase()) {
		said.push("it has capitals, and these are lower case with hyphens");
	}
	if (name.includes("_")) {
		said.push("it separates words with underscores rather than hyphens");
	}
	return said;
}

/**
 * What came of asking for a branch this tree is already on: moved up
 * from the commit it was at, already at the start, or left where it is
 * and why.
 */
export type Repointed =
	| { kind: "moved"; was: string }
	| { kind: "there" }
	| { kind: "refused"; why: string };

/**
 * Move a branch that already exists up to a fresh start, when the move
 * loses nothing; nothing when no branch of that name exists here, so it
 * is made as new.
 *
 * `work tree` on a new branch makes it at the start a recent fetch left,
 * and on 19 November one so made on a heavy checkout sat at a stale main. Asking
 * `work branch` for the same name from `origin/main` then failed on git's
 * "a branch named ... already exists" however fresh the fetch, so the
 * branch could never reach the new base. Asking for a branch by a name
 * the tree is already on, from a start, says where it should start, so
 * it moves there, but only when its head is an ancestor of the start:
 * then every commit on it is in the start too, and moving it is a fast
 * forward. A branch with commits of its own is left alone and the answer
 * says to rebase, which keeps them, and so is one this tree is not on.
 *
 * The start is resolved to a commit once, and the move is a fast-forward
 * merge to that commit, which git refuses unless it is one: a ref that
 * moves after the check cannot carry the branch somewhere unchecked. A
 * fast forward carries staged and unstaged changes along apart, as a
 * checkout does, and refuses, changing nothing, where the start would
 * overwrite one. A name that shadows a remote's branch, or is a ref's
 * full name, is left to the new-branch path, which refuses it. The
 * upstream is set to the start only where the branch had none, as
 * `checkout -b` would have, so a pushed branch keeps tracking its own.
 * `asked` is the start as the caller named it, for the answer, when
 * `start` is its full spelling. A stopped git throws rather than being
 * read as an answer.
 */
export async function repointBranch(
	exec: Exec,
	treePath: string,
	name: string,
	start: string,
	asked: string = start,
): Promise<Repointed | undefined> {
	const safe = safeBranchName(name);
	const from = safeBranchName(start);
	// An unusable name is the new-branch path's to refuse, in its words.
	if (safe === undefined || from === undefined) return undefined;
	if (fullRefRefusal(safe) !== undefined) return undefined;
	const git = async (...args: string[]) => {
		const result = await exec("git", ["-C", treePath, ...args]);
		if (result.code === EXIT_ABORTED) {
			throw new Error(`Stopped while moving ${safe}; it was left where it is.`);
		}
		return result;
	};
	const local = `refs/heads/${safe}`;
	const shadow = await git(
		"rev-parse",
		"--verify",
		"--quiet",
		`refs/remotes/${safe}`,
	);
	if (shadow.code === 0) return undefined;
	const was = await git("rev-parse", "--verify", "--quiet", local);
	if (was.code !== 0) return undefined;
	const current = await git("symbolic-ref", "--quiet", "HEAD");
	if (current.code !== 0 || current.stdout.trim() !== local) {
		return {
			kind: "refused",
			why: `${safe} already exists and this tree is not on it, so it was left where it is. Switch this tree to it first, or name a new branch.`,
		};
	}
	const target = await git(
		"rev-parse",
		"--verify",
		"--quiet",
		`${from}^{commit}`,
	);
	if (target.code !== 0) return undefined;
	const head = was.stdout.trim();
	const commit = target.stdout.trim();
	if (head !== commit) {
		const contained = await git("merge-base", "--is-ancestor", head, commit);
		if (contained.code !== 0) {
			const said = contained.stderr.trim().split("\n")[0]?.trim() ?? "";
			return {
				kind: "refused",
				why:
					said === ""
						? `${safe} already exists here with commits ${asked} lacks, so it was not moved, which would drop them. Rebase it onto ${asked} to bring it up.`
						: `${safe} already exists here, and git could not say whether ${asked} holds its commits (${said}), so it was not moved.`,
			};
		}
		const moved = await git(
			"merge",
			"-q",
			"--ff-only",
			"--no-autostash",
			"--no-verify-signatures",
			commit,
		);
		if (moved.code !== 0) {
			const said = moved.stderr.trim().split("\n").slice(0, 3).join(" ").trim();
			return {
				kind: "refused",
				why: `${safe} could not move up to ${asked}, so it was left where it is.${said === "" ? "" : ` Git said: ${said}`}`,
			};
		}
	}
	if (from.startsWith("refs/remotes/")) {
		const tracked = await git(
			"rev-parse",
			"--verify",
			"--quiet",
			`${safe}@{upstream}`,
		);
		if (tracked.code !== 0) {
			await git("branch", "-q", `--set-upstream-to=${from}`, safe);
		}
	}
	return head === commit ? { kind: "there" } : { kind: "moved", was: head };
}

/**
 * `word` as a shell reads one word: as it stands where it is plain,
 * else in single quotes, since a ref's name may hold `;`, `|`, a
 * backtick or `$(`, and what an answer names is run as it is read.
 */
function shellWord(word: string): string {
	return /^[A-Za-z0-9_@%+=:,./-]+$/.test(word)
		? word
		: `'${word.replaceAll("'", "'\\''")}'`;
}

/** The named paths git has nothing to add for, by why. */
interface NothingToAdd {
	/** Its removal is in the index already, as a `git mv` or `git rm` left it. */
	removed: string[];
	/** In none of the working tree, the index and the head commit. */
	nowhere: string[];
}

/**
 * Which of the paths an add was handed git has nothing to add for, or
 * nothing when git can't say of one of them.
 *
 * `git add` fails on every path it was handed when one of them matches
 * nothing in the working tree or the index, and names the first alone.
 * That is the old side of a rename and a file `git rm` took, whose
 * removal the index already holds, so a record naming one failed with
 * nothing wrong in the tree. So each path is asked of git apart, by
 * what it holds rather than by the words of its failure, which change
 * with its language.
 *
 * A path the index holds, or one new to it that git doesn't ignore, is
 * git's to add. Of the rest, one the head commit holds has its removal
 * staged, whether its file is gone or stays behind ignored. The head is
 * asked first, by the path as it is written, since a sparse index
 * leaves a removal outside its cone out of a diff asked by path; the
 * diff then answers for a pattern, with renames off, since the old side
 * of a rename is otherwise no removal. What is left is nowhere only
 * when nothing stands at it on disk: an empty folder, an ignored file
 * and a path beyond a link list no file and are git's to answer for.
 */
async function nothingToAdd(
	git: (...args: string[]) => Promise<ExecResult>,
	treePath: string,
	paths: readonly string[],
): Promise<NothingToAdd | undefined> {
	const found: NothingToAdd = { removed: [], nowhere: [] };
	for (const path of paths) {
		const held = await git(
			"ls-files",
			"--cached",
			"--others",
			"--exclude-standard",
			"--",
			path,
		);
		if (held.code !== 0) return undefined;
		if (held.stdout.trim() !== "") continue;
		// A head with no commit holds nothing, and fails the asking.
		const inHead = await git("ls-tree", "--name-only", "HEAD", "--", path);
		let removed = inHead.code === 0 && inHead.stdout.trim() !== "";
		if (!removed) {
			const removal = await git(
				"diff",
				"--cached",
				"--no-renames",
				"--diff-filter=D",
				"--name-only",
				"--",
				path,
			);
			if (removal.code !== 0) return undefined;
			removed = removal.stdout.trim() !== "";
		}
		if (removed) found.removed.push(path);
		else if (!(await standsOnDisk(treePath, path))) found.nowhere.push(path);
	}
	return found;
}

/**
 * Whether anything stands at a path of a tree, a link counted as itself.
 * Only a look that finds nothing there says no: one that fails any other
 * way leaves the path standing, so none is called nowhere on a guess.
 */
async function standsOnDisk(treePath: string, path: string): Promise<boolean> {
	try {
		await lstat(resolve(treePath, path));
		return true;
	} catch (error) {
		const code = error instanceof Error && "code" in error ? error.code : "";
		return code !== "ENOENT" && code !== "ENOTDIR";
	}
}

/**
 * What a record is told of paths named that are nowhere: which they
 * are, that the `others` named with them were left alone, and a way on.
 * The way names the tree and lists each new file, since a status asked
 * from a folder inside it spells paths from there, and one asked plainly
 * names a new folder and none of its files.
 */
function nowhereRefusal(
	treePath: string,
	nowhere: readonly string[],
	others: number,
): string {
	const quoted = nowhere.map((path) => JSON.stringify(path));
	const named =
		quoted.length === 1
			? quoted[0]
			: `${quoted.slice(0, -1).join(", ")} and ${quoted.at(-1)}`;
	const one = nowhere.length === 1;
	const rest =
		others === 0
			? ""
			: `, and the ${count(others, "other path")} named ` +
				verb(others, "was left as it was", "were left as they were");
	return (
		`No path was staged in ${displayPath(treePath)}: ${named} ` +
		`${one ? "is" : "are"} in none of its working tree, its index and ` +
		`its head commit, so git has no change of ${one ? "it" : "them"} to ` +
		`record${rest}. Name ${one ? "it" : "each"} as \`git -C ` +
		`${shellWord(treePath)} status --short --untracked-files=all\` ` +
		"spells it, or leave it out if it is not listed there, and record again."
	);
}

/** Write to a tree with plain git. */
export function createGitAuthor(deps: { exec: Exec }): WorkAuthor {
	return {
		async stage(treePath, paths) {
			const what = `Staging work in ${displayPath(treePath)}`;
			const git = (...args: string[]) =>
				deps.exec("git", ["-C", treePath, ...args]);
			if (!paths || paths.length === 0) {
				// A bare `git add` stages nothing and reports success, so
				// everything has to be asked for by name.
				await run(deps.exec, "git", ["-C", treePath, "add", "--all"], what);
				return;
			}
			const add = (named: readonly string[]) =>
				run(deps.exec, "git", ["-C", treePath, "add", "--", ...named], what);
			try {
				await add(paths);
			} catch (failure) {
				const gone = await nothingToAdd(git, treePath, paths);
				if (gone !== undefined && gone.nowhere.length > 0) {
					throw new Error(
						nowhereRefusal(
							treePath,
							gone.nowhere,
							paths.length - gone.nowhere.length,
						),
					);
				}
				// It failed on something else, or git couldn't say on what, so
				// the failure stands in git's words.
				if (gone === undefined || gone.removed.length === 0) throw failure;
				// A commit takes the whole index, so a removal it holds is
				// recorded with no add of its own; only the rest is staged.
				const rest = paths.filter((path) => !gone.removed.includes(path));
				if (rest.length > 0) await add(rest);
			}
		},

		async commit(treePath, message) {
			const subject = message.subject?.trim() ?? "";
			if (subject === "") {
				throw new Error(
					"A commit needs a subject: it is the line everybody reads " +
						"when deciding whether to read the rest.",
				);
			}
			const body = message.body?.trim();
			await run(
				deps.exec,
				"git",
				[
					"-C",
					treePath,
					"commit",
					"-m",
					subject,
					// Git knows how a body is separated from a subject.
					// Splicing a blank line in by hand is how that gets
					// done differently in two places.
					...(body ? ["-m", body] : []),
				],
				`Recording work in ${displayPath(treePath)}`,
			);
		},

		async branch(treePath, name, options) {
			const safe = safeBranchName(name);
			if (!safe) {
				throw new Error(
					`Not a usable branch name: ${JSON.stringify(name)}. Names ` +
						"carrying spaces, a leading dash, or git's reserved " +
						"shapes are refused rather than corrected, since " +
						"quietly renaming somebody's branch is worse than " +
						"declining to make it.",
				);
			}
			const fullName = fullRefRefusal(safe);
			if (fullName) throw new Error(fullName);
			let from: string | undefined;
			if (options?.from !== undefined) {
				from = safeBranchName(options.from);
				if (!from) {
					throw new Error(
						`Not a usable start point: ${JSON.stringify(options.from)}.`,
					);
				}
			}
			// Asked for origin/main, git makes a local origin/main beside
			// origin's own, and every later command naming it gets the local
			// one. The tree provider refuses that name too.
			const remote = await deps.exec("git", [
				"-C",
				treePath,
				"rev-parse",
				"--verify",
				"--quiet",
				`refs/remotes/${safe}`,
			]);
			if (remote.code === 0) {
				throw new Error(
					`${safe} is a remote's branch, and a local branch of that name ` +
						"would shadow it. Name the branch to work on, and give " +
						`${safe} as where it starts.`,
				);
			}
			// Git reads a start point twice: once for the files and the
			// index, and once more, by its name, for the branch. In a store
			// other sessions fetch into, a fetch between the two left a
			// branch at the new commit over an index at the old, and the
			// next commit undid 151 files of main (7 December;
			// stale-index.ts). So the start is read once, here, and git is
			// handed the commit. A start that names no commit goes to git
			// by its name, for git's own refusal; a read that failed any
			// other way makes no branch, since the name is what may move.
			const read =
				from === undefined
					? undefined
					: await deps.exec("git", [
							"-C",
							treePath,
							"rev-parse",
							"--verify",
							"--quiet",
							`${from}^{commit}`,
						]);
			const commit = read?.code === 0 ? read.stdout.trim() : "";
			if (
				read !== undefined &&
				commit === "" &&
				!(read.code === 1 && read.stdout.trim() === "")
			) {
				throw new Error(
					`Reading where ${from} stands in ${displayPath(treePath)} failed (git exit ${read.code}: ${read.stderr.trim() || "it said nothing"}). No branch was made.`,
				);
			}
			const start = commit !== "" ? commit : from;
			await run(
				deps.exec,
				"git",
				["-C", treePath, "checkout", "-b", safe, ...(start ? [start] : [])],
				`Making ${safe} in ${displayPath(treePath)}`,
			);
			if (commit === "" || from === undefined) return undefined;
			// The upstream a remote's branch, named long or short, would
			// have given, unless the repository says a new branch gets
			// none. Its other settings for this (always, inherit, simple)
			// are not followed: a remote's branch is tracked, nothing else.
			const git = (...args: string[]) =>
				deps.exec("git", ["-C", treePath, ...args]);
			const full = await git("rev-parse", "--symbolic-full-name", from);
			const upstream = full.code === 0 ? full.stdout.trim() : "";
			if (!upstream.startsWith("refs/remotes/")) return undefined;
			// Asked as a boolean, so git answers `false` for each of its
			// spellings of it (no, off, 0), and nothing for the rest.
			const setting = await git(
				"config",
				"--type=bool",
				"--get",
				"branch.autoSetupMerge",
			);
			if (setting.stdout.trim() === "false") return undefined;
			const set = await git(
				"branch",
				"-q",
				`--set-upstream-to=${upstream}`,
				safe,
			);
			return set.code === 0
				? undefined
				: `Its upstream couldn't be set to ${from} (${set.stderr.trim().split("\n")[0] || `git exit ${set.code}`}); \`git branch --set-upstream-to=${shellWord(from)} ${shellWord(safe)}\` sets it.`;
		},
	};
}
