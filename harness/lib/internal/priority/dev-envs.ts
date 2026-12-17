/**
 * A dev environment as a step runs it: a told builder's verb that
 * builds one (`lib/internal/workplace/heavy.ts`), or Nix's `develop`,
 * `print-dev-env` and `shell`. Built on the desktop, its Nix daemon
 * sends the build to a lent builder with its inputs, about 580 MB over
 * the home line for one on 4 December (K205V7, WCJQSG 3c1bf535). It is
 * read word by word, never by a pattern that could backtrack, and each
 * doubt reads as a dev environment built here, since over-refusing is
 * the safe way for this guard to fail (1OGSE7, 4 December).
 */

import { nameOf, wrappedPrograms } from "./wrapped-program.ts";

/**
 * A flake named by where it is, a path or a reference such as
 * `github:o/r`, which builds the same wherever the shell stands.
 */
export const NAMED_ELSEWHERE =
	/^(?:(?:github|gitlab|sourcehut|flake|https?|git\+(?:https?|ssh)|tarball\+https?|file\+https?):|[A-Za-z][\w-]*(?:#|$)|(?:path:|git\+file:(?:\/\/)?)?(?:\/|~|\$HOME\b|\$\{HOME\}))/;

/** Nix, which runs a dev environment on any machine. */
const NIX = "nix";

/** The verbs by which each told builder builds a dev environment, by its name. */
type Environments = ReadonlyMap<string, ReadonlySet<string>>;

/** A machine told no builder of dev environments. */
const NIX_ALONE: Environments = new Map();

/** Nix's verbs into a dev environment. */
const NIX_DEV_VERBS: ReadonlySet<string> = new Set([
	"develop",
	"print-dev-env",
	"shell",
]);

/** Nix's options that take no word of their own. */
const NIX_FLAGS: ReadonlySet<string> = new Set([
	"--commit-lock-file",
	"--debug",
	"--dry-run",
	"--ignore-environment",
	"--impure",
	"--json",
	"--keep-going",
	"--no-registries",
	"--no-update-lock-file",
	"--no-write-lock-file",
	"--offline",
	"--print-build-logs",
	"--pure-eval",
	"--quiet",
	"--rebuild",
	"--recreate-lock-file",
	"--refresh",
	"--show-trace",
	"--verbose",
	"-L",
	"-i",
	"-v",
	"-vv",
	"-vvv",
]);

/**
 * Nix's options that take words of their own, by how many, so a
 * `--override-input nixpkgs github:o/r` or a `--profile /tmp/p` is not
 * read as the flake built. An option in neither list leaves the words
 * after it in doubt.
 */
const OPTION_WORDS: ReadonlyMap<string, number> = new Map([
	["--arg", 2],
	["--argstr", 2],
	["--option", 2],
	["--override-flake", 2],
	["--override-input", 2],
	["--redirect", 2],
	["--set-env-var", 2],
	["-s", 2],
	["--eval-store", 1],
	["--expr", 1],
	["--include", 1],
	["--inputs-from", 1],
	["--keep", 1],
	["--log-format", 1],
	["--output-lock-file", 1],
	["--phase", 1],
	["--profile", 1],
	["--reference-lock-file", 1],
	["--store", 1],
	["--system", 1],
	["--unset", 1],
	["--update-input", 1],
	["-I", 1],
	["-k", 1],
	["-u", 1],
]);

/** A dev environment a step runs. */
interface DevEnv {
	/**
	 * Its own words, before what it runs (`-c`), which may name a heavy
	 * checkout's flake from outside it; none for a told builder's, which
	 * builds the one of the folder it stands in.
	 */
	readonly own?: string;
	/** Whether it builds the flake where the shell stands. */
	readonly here: boolean;
}

/** Whether a word asks only how its program is called. */
function asksHelp(word: string): boolean {
	return word === "--help" || word === "-h";
}

/**
 * The dev environment `program` runs, or nothing: its first program,
 * past assignments and a lone `--` (what the queue leaves of `env --`),
 * or each program that runs one past a wrapper, before any program
 * that sends work away. The programs that run one are Nix and the
 * told builders `environments` names with their verbs: past a wrapper,
 * the first of them is read as the program run (`wrapped-program.ts`),
 * so one run under `/usr/bin/timeout -s KILL 600` or `env -C dir`
 * counts. One a wrapper's option names, as a folder whose last part is
 * its name, is refused too; that is the doubt read as a build.
 */
export function devEnvOf(
	program: string,
	environments: Environments = NIX_ALONE,
): DevEnv | undefined {
	const programs = new Set([NIX, ...environments.keys()]);
	for (const words of wrappedPrograms(program, programs)) {
		const env = devEnvRun(words, environments);
		if (env !== undefined) return env;
	}
	return undefined;
}

/** The dev environment `words` run, from their program on. */
function devEnvRun(
	words: readonly string[],
	environments: Environments,
): DevEnv | undefined {
	const rest = words.slice(1);
	const name = nameOf(words[0]);
	const verbs = name === undefined ? undefined : environments.get(name);
	// Nix's own are read whatever a config tells of a builder so named.
	const told = verbs === undefined ? undefined : toldDevEnv(rest, verbs);
	if (told !== undefined) return told;
	return name === NIX ? nixDevEnv(rest) : undefined;
}

/**
 * A told builder given `rest`, past its options: a dev environment
 * when its verb is one of `verbs`, built where the shell stands.
 */
function toldDevEnv(
	rest: readonly string[],
	verbs: ReadonlySet<string>,
): DevEnv | undefined {
	const verb = rest.find((word) => !word.startsWith("-"));
	if (verb === undefined || !verbs.has(verb) || rest.some(asksHelp)) {
		return undefined;
	}
	return { here: true };
}

/**
 * `nix` given `rest`: a dev environment when its verb, past Nix's own
 * options of up to two words each, is one of {@link NIX_DEV_VERBS}. Its
 * own words end at `-c` or `--command` after the verb, so a wrapper's
 * `-c` and the program it runs are never its own.
 */
function nixDevEnv(rest: readonly string[]): DevEnv | undefined {
	let verb = -1;
	let values = 0;
	for (const [index, word] of rest.entries()) {
		if (word.startsWith("-")) {
			values = NIX_FLAGS.has(word) || word.includes("=") ? 0 : 2;
		} else if (NIX_DEV_VERBS.has(word)) {
			verb = index;
			break;
		} else if (values === 0) {
			return undefined;
		} else {
			values -= 1;
		}
	}
	if (verb < 0) return undefined;
	const after = rest.slice(verb + 1);
	const runs = after.findIndex((word) => word === "-c" || word === "--command");
	const own = runs < 0 ? after : after.slice(0, runs);
	if (own.some(asksHelp)) return undefined;
	return { own: own.join(" "), here: flakeHere(own) };
}

/** A word without the quotes around it. */
function unquoted(word: string): string {
	return word.replace(/^['"]|['"]$/g, "");
}

/**
 * Whether a Nix dev environment's own words build the flake where the
 * shell stands: naming none, or one not named by its place
 * ({@link NAMED_ELSEWHERE}). An option's words ({@link OPTION_WORDS})
 * name no flake; with `-f` the file named is what builds, and the words
 * after it are its attributes. After an option in neither list, its
 * words may be values or flakes, so it reads as here.
 */
function flakeHere(own: readonly string[]): boolean {
	const named: string[] = [];
	let doubt = false;
	for (let at = 0; at < own.length; at++) {
		const word = own[at] ?? "";
		if (!word.startsWith("-")) {
			named.push(unquoted(word));
		} else if (word === "-f" || word === "--file") {
			return !NAMED_ELSEWHERE.test(unquoted(own[at + 1] ?? ""));
		} else if (!(NIX_FLAGS.has(word) || word.includes("="))) {
			const takes = OPTION_WORDS.get(word);
			if (takes === undefined) doubt = true;
			at += takes ?? 0;
		}
	}
	return (
		named.length === 0 ||
		doubt ||
		named.some((word) => !NAMED_ELSEWHERE.test(word))
	);
}
