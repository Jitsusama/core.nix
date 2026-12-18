/**
 * The git a session's trees are cut ahead by (trees-ahead-cut.ts),
 * which starts no program a repository names. The sweep's pass over
 * carried trees runs its git by it too
 * (../../core/work/carried-own-git.ts).
 *
 * On a cloud machine the cut runs outside every fence, as the
 * worker's account, on three names any fenced session there can
 * send (trees-ahead-asked.ts), in a checkout the machine keeps for
 * every session. So nothing rests on who can write that checkout's
 * hooks and settings: each git is told to take none of them, the
 * way pi's git is told in a repository a sandbox writes
 * (../sandbox/own-settings.ts). A hook, a filter or a driver the
 * repository's own settings name is put back to the machine's or
 * turned off, and where one can't be, that git isn't run and the
 * tree is left to its arrival, saying why. A program a setting
 * names by a whole path counts as one a fenced command could have
 * written, wherever the setting lies, unless it lies in the Nix
 * store, which nothing writes once it is built. The machine's own
 * programs are named there, and a cut needs one of them: the helper
 * that gives git its login as it fetches the commits a tree stands
 * on, without which a private origin gives none and each tree that
 * lacks a commit is left to its arrival.
 *
 * The settings are read before each git, not once a cut, so what
 * a git starts by is what stood as it started. And no git of it
 * goes into a repository within the one it was sent to, whatever
 * the machine's settings say of that: a tree is cut with the files
 * of its own commit and no other repository's.
 *
 * A fetch carries that login to wherever the repository's settings
 * lead it, and only programs are put aside. So a fetch isn't run in
 * a repository whose own settings say where one goes or what it
 * trusts: a proxy, a certificate setting, an address written for
 * another. The machine's own stand, and so does the address of the
 * remote, which is the one the tree's place was judged by.
 *
 * Once the ask's time is up no git is started, and its settings
 * are not read either: that reading is made on this thread, ten
 * seconds at most apiece, and would run on past the stop.
 */

import { spawnSync } from "node:child_process";
import { normalize } from "node:path";
import {
	callSignal,
	type Exec,
	type ExecResult,
} from "../../core/exec/index.ts";
import { ownSettingsAside } from "../sandbox/own-settings.ts";

/** Where Nix keeps what it built, which no command writes afterwards. */
const STORE = "/nix/store/";

/**
 * Whether the program at `path`, named whole by a setting, is one a
 * fenced command could have written: any but one in the Nix store,
 * read without the parts that would lead out of it again.
 */
const theirsToWrite = (path: string) => !normalize(path).startsWith(STORE);

/** How long the reading of what leads a repository's fetch may take. */
const READ_MS = 10_000;

/** The scopes of settings a repository holds itself. */
const ITS_OWN = new Set(["local", "worktree"]);

/** A setting that says where a fetch goes or what it trusts on the way. */
const LEADS_A_FETCH = /^(?:http\.|url\.|remote\..*\.proxy)/u;

/**
 * The git a git's `words` ask for, past what names its repository:
 * the first that is neither an option nor an option's value.
 */
function askedFor(words: readonly string[]): string | undefined {
	for (let at = 0; at < words.length; at++) {
		const word = words[at] ?? "";
		if (word === "-c" || word === "-C") at++;
		else if (!word.startsWith("-")) return word;
	}
	return undefined;
}

/**
 * Why a fetch isn't run in the repository `named` names, `top` in a
 * sentence: the first of its own settings that leads a fetch, or
 * that they couldn't be read; nothing where none does.
 */
function leadsItsFetch(
	top: string,
	named: readonly string[],
): string | undefined {
	const read = spawnSync(
		"git",
		[
			"--no-pager",
			"-c",
			"core.fsmonitor=false",
			...named,
			"config",
			"--list",
			"--show-scope",
			"-z",
		],
		{ timeout: READ_MS, stdio: ["ignore", "pipe", "ignore"] },
	);
	if (read.status !== 0) {
		return `${top}'s settings couldn't be read before a fetch that carries the machine's login, so it wasn't run.`;
	}
	// Each setting is its scope, then its name and its value on two lines.
	const parts = String(read.stdout).split("\0");
	for (let at = 0; at + 1 < parts.length; at += 2) {
		const key = (parts[at + 1] ?? "").split("\n", 1)[0] ?? "";
		if (ITS_OWN.has(parts[at] ?? "") && LEADS_A_FETCH.test(key)) {
			return `${top}'s own settings say where a fetch goes or what it trusts (${key}), and a cut's fetch carries the machine's login, so it wasn't run.`;
		}
	}
	return undefined;
}

/** What keeps a checkout out of the repositories a commit names within it. */
const ITS_OWN_ALONE = ["-c", "submodule.recurse=false"];

/** A git that wasn't run, and why. */
const notRun = (stderr: string): ExecResult => ({
	code: 1,
	stdout: "",
	stderr,
});

/**
 * What names the repository to git in `args`, a git's words: its
 * folder, and the words that name it; nothing where they open with
 * neither `-C` and a folder nor `--git-dir=`.
 */
function repositoryIn(
	args: readonly string[],
): { readonly top: string; readonly named: readonly string[] } | undefined {
	const [first, second] = args;
	if (first === "-C" && second !== undefined) {
		return { top: second, named: [first, second] };
	}
	if (first?.startsWith("--git-dir=")) {
		return { top: first.slice("--git-dir=".length), named: [first] };
	}
	return undefined;
}

/** The git trees are cut ahead by, and what it kept from running. */
export interface AheadGit {
	/** Runs a git with its repository's settings put aside. */
	readonly exec: Exec;
	/**
	 * Why a repository's settings kept a git from running, the first
	 * that did; nothing where none did. What asked for that git reads
	 * only that it failed, and may say another reason for it.
	 */
	readonly kept: () => string | undefined;
}

/**
 * `exec`, through which only git runs, each with the settings of
 * the repository it names put aside; what can't be run so answers
 * as a git that failed, saying why.
 */
export function noProgramOfTheirs(exec: Exec): AheadGit {
	let kept: string | undefined;
	const guarded: Exec = async (command, args) => {
		if (command !== "git") {
			return notRun(
				`Only git cuts a tree ahead, so ${command} wasn't run for it.`,
			);
		}
		const repository = repositoryIn(args);
		if (repository === undefined) {
			return notRun(
				"A git that cuts a tree ahead names its repository first, so this one wasn't run.",
			);
		}
		if (callSignal()?.aborted) {
			return notRun("The ask's time was up, so this git wasn't started.");
		}
		const aside = ownSettingsAside(repository.top, repository.named, {
			written: theirsToWrite,
		});
		if ("refused" in aside) {
			kept ??= aside.refused;
			return notRun(aside.refused);
		}
		if (askedFor(args.slice(repository.named.length)) === "fetch") {
			const led = leadsItsFetch(repository.top, repository.named);
			if (led !== undefined) {
				kept ??= led;
				return notRun(led);
			}
		}
		return exec(command, [...aside.args, ...ITS_OWN_ALONE, ...args]);
	};
	return { exec: guarded, kept: () => kept };
}
