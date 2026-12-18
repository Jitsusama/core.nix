/**
 * Destructive git command detection: the decision core behind
 * history-guardian's confirmation gate.
 *
 * Unlike the content gates (prose, section, title), this has no
 * block-once-relent-on-repeat state machine: a `git reset --hard`
 * is exactly as destructive the fifth time it is attempted as the
 * first, so there is nothing here for a GateDeps signature store to
 * do. Detection runs fresh on every command.
 *
 * Getting a human's actual allow/block/redirect decision needs a
 * host's own confirmation UI (pi's modal, Claude Code's native
 * permission prompt) and stays adapter-local, along with how each
 * host renders the match into what its UI shows. This is only the
 * pure "is this command one of the ones we warn about" question,
 * plus what to do instead: an irrecoverable match carries a remedy
 * a host can hand back, and a rewrite where the safe form means the
 * same thing and needs no judgement.
 *
 * Git's upkeep words are read here too, apart from those patterns:
 * whether one loses anything turns on the repository it runs in,
 * which only a host reading the disk can say.
 */

import { tokenize } from "../../../command/tokenize.ts";
import type { SimpleCommand, Word } from "../../../command/types.ts";
import { unquote } from "../../../shell/index.ts";
import { gitSubcommandWord } from "./commit-shell.ts";

/** How dangerous a destructive git operation is. */
export type Severity = "irrecoverable" | "risky";

/** A regex pattern that matches a destructive git command. */
export interface DestructivePattern {
	pattern: RegExp;
	severity: Severity;
	description: string;
	/** What to run instead, said to whoever issued the command. */
	remedy?: string;
	/** The safe form, when it is mechanical. */
	rewrite?: (command: string) => string;
	/**
	 * What a host can set aside before the command runs so that nothing
	 * is lost to it: the uncommitted work in tracked files, the tips
	 * of the branches it deletes, or the untracked files it removes.
	 * Absent where the command has a safe form to run in its place.
	 */
	keeps?: Kept;
}

/** What can be set aside ahead of a command that throws it away. */
export type Kept = "work" | "branches" | "untracked";

/**
 * Known destructive git patterns, ordered from most specific to
 * most general so narrower matches win (e.g. --force-with-lease,
 * risky, must precede the general --force pattern, irrecoverable).
 */
export const DESTRUCTIVE_PATTERNS: DestructivePattern[] = [
	// Risky: recoverable via reflog or other means
	{
		pattern: /\bgit\s+push\b[^|;]*--force-with-lease\b/,
		severity: "risky",
		description:
			"Force push with lease: safer than --force but still rewrites remote history.",
	},
	{
		pattern: /\bgit\s+stash\s+drop\b/,
		severity: "risky",
		description:
			"Drops a stash entry. Recoverable via git reflog for ~30 days.",
	},
	{
		pattern: /\bgit\s+rebase\b/,
		severity: "risky",
		description: "Rewrites commit history. Recoverable via git reflog.",
	},

	// Irrecoverable: data loss likely
	{
		pattern: /\bgit\s+reset\s+--hard\b/,
		severity: "irrecoverable",
		description: "Permanently discards all uncommitted changes.",
		remedy:
			"Use `git reset --keep`, which refuses rather than discarding local changes, or commit them on a branch first (work's record) so they can come back.",
		keeps: "work",
	},
	{
		pattern: /\bgit\s+clean\b[^|;&]*?\s(?:-[a-zA-Z]*f|--force\b)/,
		severity: "irrecoverable",
		description: "Permanently deletes untracked files.",
		remedy:
			"Run `git clean -n` with the same flags to list what would go, then remove only those paths, or move them into $TMPDIR to set them aside.",
		keeps: "untracked",
	},
	{
		pattern: /\bgit\s+push\b[^|;]*(?:--force\b|-f\b)/,
		severity: "irrecoverable",
		description:
			"Force push overwrites remote history: commits may be permanently lost.",
		remedy:
			"Use `--force-with-lease`, which refuses when the remote has moved since you last fetched.",
		rewrite: leasedPush,
	},
	{
		pattern: /\bgit\s+branch\s+-D\b/,
		severity: "irrecoverable",
		description: "Force-deletes branch regardless of merge status.",
		remedy:
			"Use `git branch -d`, which deletes only a merged branch. If it refuses, the branch holds unmerged commits: say so rather than forcing it.",
		keeps: "branches",
	},
	{
		pattern: /\bgit\s+checkout\s+--\s+\./,
		severity: "irrecoverable",
		description: "Discards all uncommitted changes to tracked files.",
		remedy:
			"Restore only the paths you mean to, or commit the changes on a branch first (work's record) so they can come back.",
		keeps: "work",
	},
];

/** The push itself, up to whatever ends its command. */
const PUSH_SEGMENT = /\bgit\s+push\b[^|;&]*/;

/** A bare force flag as its own word, not a lease and not part of a name. */
const BARE_FORCE = /(^|\s)(?:--force|-f)(?=\s|$)/g;

/** A force push with the bare flag swapped for a lease. */
function leasedPush(command: string): string {
	return command.replace(PUSH_SEGMENT, (push) =>
		push.replace(BARE_FORCE, "$1--force-with-lease"),
	);
}

/**
 * An option of git's own, written before its verb: `-C` and `-c` with
 * the word each takes, a long one that takes its word after a space
 * or an equals sign, and any other.
 */
const GIT_OPTION =
	/(?:-[Cc]\s+\S+|--(?:git-dir|work-tree|namespace|super-prefix|config-env|attr-source)(?:=\S*|\s+\S+)|--?[A-Za-z][\w-]*(?:=\S*)?)/;

/**
 * The words of git's that drop objects from a store, or start the
 * upkeep that does: a gc, a prune, a repack, maintenance run now or
 * set to run, reflog entries expired, and a multi-pack index's packs
 * expired or repacked. `prune` comes before `prune-packed` and still
 * yields to it, since neither may be followed by more of a word.
 */
const UPKEEP_WORDS =
	/(gc|prune|prune-packed|repack|maintenance\s+(?:run|start|register)|reflog\s+expire|multi-pack-index(?:\s+-\S+)*\s+(?:expire|repack))/;

/** A git command whose verb, past git's own options, is one of them. */
const STORE_UPKEEP = new RegExp(
	`\\bgit(?:\\s+${GIT_OPTION.source})*\\s+${UPKEEP_WORDS.source}(?![\\w.-])`,
);

/**
 * The upkeep `command` runs on a git store, by the words git knows it
 * by (`git gc`, `git maintenance run`), or null where it runs none.
 *
 * In a clone that keeps no linked trees these lose nothing its own
 * refs name. In a store several trees share they can drop objects
 * another tree or a clone leaning on the store still reads, so a host
 * that finds one asks next where it would run. `command` is one
 * command with its quoted data taken out, as the patterns above read.
 */
export function detectStoreUpkeep(command: string): string | null {
	const words = STORE_UPKEEP.exec(command)?.[1];
	if (words === undefined) return null;
	return `git ${words.replace(/\s+-\S+/g, "").replace(/\s+/g, " ")}`;
}

/** Git verbs that can fetch a history with a boundary. */
const FETCHES = new Set(["fetch", "fetch-pack", "pull", "clone", "submodule"]);

/** Options that request a boundary, not --unshallow or --reject-shallow. */
const SHALLOW =
	/^--(?:depth|deepen|shallow-since|shallow-exclude|shallow-submodules|update-shallow)(?:=|$)/;

/** One git command that asks for shallow history. */
export interface ShallowAsk {
	/** The verb it fetches by: fetch, pull, clone and their kin. */
	readonly verb: string;
	/** The words after the verb, as the line writes them. */
	readonly args: readonly Word[];
}

/**
 * What one command of a line asks git for, where that is shallow
 * history, or null. Look past a wrapper such as timeout and git's
 * own global options. Read each argument on its own so a quoted flag
 * still counts but a quoted example doesn't, and stop at the end of
 * options.
 */
export function shallowAsk(step: SimpleCommand): ShallowAsk | null {
	const start = step.argv.findIndex((word) => /(?:^|[(/])git$/.test(word.text));
	if (start < 0) return null;
	const argv = step.argv.slice(start).map((word, index) => ({
		...word,
		text: index === 0 ? "git" : unquote(word.text),
	}));
	const verb = gitSubcommandWord({ ...step, argv });
	if (!verb || !FETCHES.has(verb.text)) return null;
	const after = argv.indexOf(verb) + 1;
	const args = argv.slice(after);
	if (verb.text === "submodule" && !args.some((arg) => arg.text === "update"))
		return null;
	for (const word of args) {
		if (word.text === "--" || word.text.startsWith("#")) break;
		if (SHALLOW.test(word.text))
			return { verb: verb.text, args: step.argv.slice(start + after) };
	}
	return null;
}

/** Whether any command on a line asks git for shallow history. */
export function asksShallow(command: string): boolean {
	return tokenize(command).commands.some((step) => shallowAsk(step) !== null);
}

/** A command matched against the destructive patterns. */
export interface DestructiveMatch {
	command: string;
	severity: Severity;
	description: string;
	/** What to run instead. Present on every irrecoverable match. */
	remedy?: string;
	/** The whole command in its safe form, when that is mechanical. */
	rewrite?: string;
	/** What can be set aside before it runs, when anything can. */
	keeps?: Kept;
}

/**
 * Match a command against the known destructive patterns, returning
 * the first (most specific) match, or null when nothing matches.
 */
export function detectDestructiveCommand(
	command: string,
): DestructiveMatch | null {
	for (const found of DESTRUCTIVE_PATTERNS) {
		if (!found.pattern.test(command)) continue;
		const match: DestructiveMatch = {
			command,
			severity: found.severity,
			description: found.description,
		};
		if (found.remedy) match.remedy = found.remedy;
		if (found.rewrite) match.rewrite = found.rewrite(command);
		if (found.keeps) match.keeps = found.keeps;
		return match;
	}
	return null;
}
