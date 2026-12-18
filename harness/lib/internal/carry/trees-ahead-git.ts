/**
 * The git a session's trees are cut ahead by (trees-ahead-cut.ts),
 * which starts no program a repository names.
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
 * Once the ask's time is up no git is started, and its settings
 * are not read either: that reading is made on this thread, ten
 * seconds at most apiece, and would run on past the stop.
 */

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
		return exec(command, [...aside.args, ...ITS_OWN_ALONE, ...args]);
	};
	return { exec: guarded, kept: () => kept };
}
