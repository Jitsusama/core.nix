/**
 * What a machine refuses in a commit bound for a public remote, as its
 * config tells it:
 *
 *     "sections": { "workplace": { "publicCommits": {
 *       "remotes": ["HOST/OWNER/", "HOST/OWNER/NAME"],
 *       "refuse": [
 *         { "rule": "NAME", "text": "PATTERN", "anyCase": true },
 *         { "rule": "NAME", "path": "PATTERN" }
 *       ]
 *     } } }
 *
 * Some machines push through a guard that refuses a commit for what it
 * says: a name only a place of work knows, a file that place alone
 * keeps. Refused at the push, the commit is mended only by rewording
 * commits already signed. The package holds no such name, so the
 * machine tells both halves here: which remotes are public, and what a
 * commit bound for one may not hold. `../guardian/public-commit.ts`
 * reads a commit against it before the commit is made.
 *
 * `remotes` is the fact that a remote is public, declared so that
 * nothing asks the network as a commit is made. Each names a remote
 * as its host, in lower case, and its path: one ending in `/` is every
 * repository under it, any other one repository, with no scheme, user
 * or `.git`, so one row covers every way a remote's URL is spelt.
 *
 * `refuse` is the list. A rule's `text` is a pattern run over each
 * line of the message and each line the commit adds, alone, so `^` and
 * `$` are that line's ends; its `path` is one run over each path the
 * commit adds or changes, whole from the repository's top. Both are
 * JavaScript regular expressions with no flag but `i`, which `anyCase`
 * sets for the rule. A rule holds either or both, and its `rule` is
 * the name a refusal says it by, so it names nothing a refusal may not
 * say.
 *
 * It is read from the home folder's own config alone (`own-config.ts`),
 * which no fenced command writes, so none moves the list or the
 * remotes it holds to. It is settled as the section's other keys are
 * (`workplace.ts`): on its own, and a key spelt another way refused
 * rather than passed over. A machine told nothing has no list, and
 * nothing of a commit changes there. One whose config tried to tell a
 * list and can't be read reads no commit against it, and says so on
 * each commit's result in the fixed words here: a list that can't be
 * read is the person's to mend, and holding every commit for it would
 * hold work no rule was read to refuse.
 */

import { homedir } from "node:os";
import type { ConfigLoadResult } from "../config/loader.ts";
import { processGlobal } from "../process/process-global.ts";
import { isRecord } from "../record.ts";
import { ownConfig } from "./own-config.ts";
import {
	type KeyRead,
	type KeyUnread,
	meant,
	type SettledKey,
	settledOne,
	whyKeyUnread,
} from "./workplace.ts";

/** The key the list is told by. */
export const PUBLIC_COMMITS_KEY = "publicCommits";

/** One rule of the list, its patterns compiled. */
export interface PublicCommitRule {
	/** What a refusal says the rule by. */
	readonly rule: string;
	/** Run over each line of the message and each line added. */
	readonly text?: RegExp;
	/** Run over each path added or changed. */
	readonly path?: RegExp;
}

/** What a machine tells of commits bound for a public remote. */
export interface PublicCommits {
	/** The remotes that are public, each a host and a path. */
	readonly remotes: readonly string[];
	readonly refuse: readonly PublicCommitRule[];
}

/** How many remotes a machine names at most. */
const MOST_REMOTES = 32;

/** How many rules a list holds at most. */
const MOST_RULES = 64;

/** How long a pattern may be. */
const MOST_PATTERN = 500;

/** A remote: a host in lower case, then its path's parts. */
const REMOTE =
	/^(?=.{1,200}$)[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?(?:\/[A-Za-z0-9._-]+)+\/?$/u;

/** A rule's name: put whole into a refusal a model reads. */
const RULE_NAME = /^[a-z0-9][a-z0-9-]{0,39}$/u;

/** The shape in words, as every sentence about it says. */
const PUBLIC_COMMITS_RULE = `an object holding remotes, a list of at most ${MOST_REMOTES} remotes, each a host in lower case and a path with no scheme or user, a ".git" at its end dropped, one ending in "/" naming every repository under it, and refuse, a list of at most ${MOST_RULES} rules, no two of one name, each holding rule, a name of at most 40 lower-case letters, digits and hyphens, and text, path or both, each a JavaScript regular expression of at most ${MOST_PATTERN} characters, and, where its case is not to tell, anyCase set true`;

/** The keys a rule holds. */
const RULE_KEYS = ["rule", "text", "path", "anyCase"];

/** Whether an object names one of `keys` spelt another way. */
function slipped(value: Record<string, unknown>, keys: string[]): boolean {
	return Object.keys(value).some((key) =>
		keys.some((known) => meant(known, key)),
	);
}

/** `value` compiled, or nothing where it is no pattern in the shape read. */
function compiled(value: unknown, anyCase: boolean): RegExp | undefined {
	if (typeof value !== "string" || value === "") return undefined;
	if (value.length > MOST_PATTERN) return undefined;
	try {
		return new RegExp(value, anyCase ? "i" : "");
	} catch {
		// A pattern JavaScript can't compile is a rule out of shape.
		return undefined;
	}
}

/** One rule as it is written, or nothing where it isn't in the shape read. */
function ruleIn(row: unknown): PublicCommitRule | undefined {
	if (!isRecord(row) || slipped(row, RULE_KEYS)) return undefined;
	const { rule, text, path, anyCase } = row;
	if (typeof rule !== "string" || !RULE_NAME.test(rule)) return undefined;
	if (anyCase !== undefined && typeof anyCase !== "boolean") return undefined;
	if (text === undefined && path === undefined) return undefined;
	const reads = {
		text: text === undefined ? undefined : compiled(text, anyCase === true),
		path: path === undefined ? undefined : compiled(path, anyCase === true),
	};
	if (text !== undefined && reads.text === undefined) return undefined;
	if (path !== undefined && reads.path === undefined) return undefined;
	return {
		rule,
		...(reads.text ? { text: reads.text } : {}),
		...(reads.path ? { path: reads.path } : {}),
	};
}

/** `publicCommits` as `section` tells it, untold where it names none. */
function publicCommitsIn(
	section: Record<string, unknown>,
): KeyRead<PublicCommits> {
	const also = (key: string) =>
		meant(PUBLIC_COMMITS_KEY, key) ||
		key === "publicCommit" ||
		meant("publicCommit", key);
	if (Object.keys(section).some(also)) return { ok: false };
	const told = section[PUBLIC_COMMITS_KEY];
	if (told === undefined) return { ok: true, value: undefined };
	if (!isRecord(told) || slipped(told, ["remotes", "refuse"])) {
		return { ok: false };
	}
	const { remotes, refuse } = told;
	if (!Array.isArray(remotes) || remotes.length > MOST_REMOTES) {
		return { ok: false };
	}
	if (!Array.isArray(refuse) || refuse.length > MOST_RULES) {
		return { ok: false };
	}
	const isRemote = (remote: unknown): remote is string =>
		typeof remote === "string" && REMOTE.test(remote);
	const rules = refuse.map(ruleIn);
	const names = new Set(rules.map((rule) => rule?.rule));
	if (!remotes.every(isRemote) || names.size !== rules.length) {
		return { ok: false };
	}
	const whole = rules.filter((rule) => rule !== undefined);
	return whole.length === rules.length
		? { ok: true, value: { remotes, refuse: whole } }
		: { ok: false };
}

/**
 * The slot of the process a test suite's setup names its own home
 * folder in, which is then read as telling no list whatever the
 * machine's config tells: a suite commits in made-up repositories on
 * machines that hold a list, and is the same suite on each. A home
 * folder a case makes still tells its own. Nothing but a suite's setup
 * writes the slot.
 */
export const PUBLIC_COMMITS_HELD = "public-commits-held";

/** The home folder a suite holds, where one holds any. */
const heldHome = (): string | undefined =>
	processGlobal(PUBLIC_COMMITS_HELD, (): { home?: string } => ({})).home;

/** The list `loaded` settles: told, untold, or unread and how. */
export function settledPublicCommits(
	loaded: ConfigLoadResult,
): SettledKey<PublicCommits> {
	return settledOne(loaded, publicCommitsIn);
}

/**
 * The list the home folder's own config tells now: the home's own
 * config, whatever config home this pi was started with, and only
 * where no link leads it out of the home's settings. A test suite's
 * own home folder tells none ({@link PUBLIC_COMMITS_HELD}).
 */
export function toldPublicCommits(
	home: string = homedir(),
): SettledKey<PublicCommits> {
	if (heldHome() === home) return {};
	return settledPublicCommits(ownConfig(home));
}

/**
 * Why the config left its list unread, in fixed words a model may
 * read: what failed and what would mend it, with nothing of the
 * config's own text.
 */
export function whyNoPublicCommits(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, PUBLIC_COMMITS_KEY, PUBLIC_COMMITS_RULE, config);
}
