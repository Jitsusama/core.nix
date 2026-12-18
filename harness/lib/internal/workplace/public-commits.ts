/**
 * What a machine refuses in a commit bound for a public remote, as its
 * config tells it:
 *
 *     "sections": { "workplace": { "publicCommits": {
 *       "remotes": ["HOST/OWNER/", "HOST/OWNER/NAME"],
 *       "refuse": [
 *         { "rule": "NAME", "text": "PATTERN", "anyCase": true },
 *         { "rule": "NAME", "path": "PATTERN" }
 *       ],
 *       "weighed": [
 *         { "rule": "NAME", "text": "PATTERN WITH (A GROUP)",
 *           "entropy": 3.5, "unless": "PATTERN", "anyCase": true }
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
 * `weighed` is a second list, for what a pattern alone can't say. A
 * guard's secret scan takes a value beside a word naming a key for a
 * key only where the value is as mixed as one: a pattern that took
 * every such value would refuse plain lines by the hundred. A weighed
 * rule's `text` holds a capture group and is run over each line of
 * the message and each line added, for its every match, left to
 * right with none over another: the rule refuses the line where the
 * first group of a match to take part holds `entropy` or more,
 * Shannon bits a character over the group's characters, a number over
 * 0 and at most 8. A match none of whose groups took part passes, and
 * so does one whose group `unless` matches, a pattern run over the
 * group alone, in the rule's case, or whose group holds one of
 * `unlessHolds`, a list of words of three characters or more, told
 * apart by no case: a scan keeps
 * such a list, of the words a made-up value holds and a key doesn't,
 * over a thousand long, and a rule without it refuses the lines the
 * scan lets by. A line is weighed alone, so a
 * value on the line after its word is not, and a match that passes
 * takes the characters it matched from the one after it: a pattern is
 * written to take one value. A weighed rule names no `path`, and a
 * rule of `refuse` no `entropy`, `unless` or `unlessHolds`: either is
 * a list out of shape. The rules sit in a list
 * of their own, and not as keys of a rule of `refuse`, because a
 * harness from before this list reads a rule's pattern alone and
 * would refuse every line it took; such a harness passes `weighed`
 * over whole and refuses as it did. A machine that tells no `weighed`
 * weighs nothing, and a rule's name is one of a kind across both
 * lists.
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

/** One weighed rule of the list, its patterns compiled. */
export interface WeighedCommitRule {
	/** What a refusal says the rule by. */
	readonly rule: string;
	/** Run over each line for its every match, whose first group to take part is weighed. */
	readonly text: RegExp;
	/** The fewest Shannon bits a character the group holds to be refused. */
	readonly entropy: number;
	/** Run over the group alone: one it matches passes. */
	readonly unless?: RegExp;
	/** Words in lower case: a group holding one, in any case, passes. */
	readonly unlessHolds: readonly string[];
}

/** What a machine tells of commits bound for a public remote. */
export interface PublicCommits {
	/** The remotes that are public, each a host and a path. */
	readonly remotes: readonly string[];
	readonly refuse: readonly PublicCommitRule[];
	/** The rules that weigh what they match, none where none is told. */
	readonly weighed: readonly WeighedCommitRule[];
}

/** How many remotes a machine names at most. */
const MOST_REMOTES = 32;

/** How many rules a list holds at most, and how many weighed ones. */
const MOST_RULES = 64;

/** How long a pattern may be. */
const MOST_PATTERN = 500;

/** The most bits a character a floor may ask: a byte's worth. */
const MOST_ENTROPY = 8;

/** How many words a weighed rule lets a value pass by, at most. */
const MOST_WORDS = 4096;

/** How long such a word may be. */
const MOST_WORD = 64;

/** How short: a shorter one is in nearly every value. */
const LEAST_WORD = 3;

/** A remote: a host in lower case, then its path's parts. */
const REMOTE =
	/^(?=.{1,200}$)[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?(?:\/[A-Za-z0-9._-]+)+\/?$/u;

/** A rule's name: put whole into a refusal a model reads. */
const RULE_NAME = /^[a-z0-9][a-z0-9-]{0,39}$/u;

/** The shape in words, as every sentence about it says. */
const PUBLIC_COMMITS_RULE = `an object holding remotes, a list of at most ${MOST_REMOTES} remotes, each a host in lower case and a path with no scheme or user, a ".git" at its end dropped, one ending in "/" naming every repository under it, and refuse, a list of at most ${MOST_RULES} rules, no two of one name, each holding rule, a name of at most 40 lower-case letters, digits and hyphens, and text, path or both, each a JavaScript regular expression of at most ${MOST_PATTERN} characters, and, where its case is not to tell, anyCase set true; and, where a value is to be weighed, weighed, a list of at most ${MOST_RULES} rules named as no other rule of either list is, each holding rule, text, such an expression with a capture group, entropy, a number over 0 and at most ${MOST_ENTROPY}, and, where some values pass, unless, such an expression, and unlessHolds, a list of at most ${MOST_WORDS} words of ${LEAST_WORD} to ${MOST_WORD} characters, with anyCase as the others, and no path, as a rule of refuse holds no entropy, unless or unlessHolds`;

/** The keys a rule holds. */
const RULE_KEYS = ["rule", "text", "path", "anyCase"];

/** The keys a weighed rule holds. */
const WEIGHED_KEYS = [
	"rule",
	"text",
	"entropy",
	"unless",
	"unlessHolds",
	"anyCase",
];

/** Whether an object names one of `keys` spelt another way. */
function slipped(value: Record<string, unknown>, keys: string[]): boolean {
	return Object.keys(value).some((key) =>
		keys.some((known) => meant(known, key)),
	);
}

/**
 * `value` compiled, or nothing where it is no pattern in the shape
 * read: for its every match where `every`, else for whether it matches.
 */
function compiled(
	value: unknown,
	anyCase: boolean,
	every = false,
): RegExp | undefined {
	if (typeof value !== "string" || value === "") return undefined;
	if (value.length > MOST_PATTERN) return undefined;
	try {
		return new RegExp(value, `${every ? "g" : ""}${anyCase ? "i" : ""}`);
	} catch {
		// A pattern JavaScript can't compile is a rule out of shape.
		return undefined;
	}
}

/** One rule as it is written, or nothing where it isn't in the shape read. */
function ruleIn(row: unknown): PublicCommitRule | undefined {
	if (!isRecord(row) || slipped(row, RULE_KEYS)) return undefined;
	// A rule that names a floor or what passes, however spelt, was meant
	// to weigh, and read by its pattern alone would refuse every line the
	// pattern took.
	const weighs = ["entropy", "unless", "unlessHolds"];
	if (weighs.some((key) => key in row) || slipped(row, weighs)) {
		return undefined;
	}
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

/** How many capture groups `pattern` holds. */
function groupsIn(pattern: RegExp): number {
	// With an empty branch beside it, it matches nothing's every group.
	const empty = new RegExp(`${pattern.source}|`, "").exec("");
	return (empty?.length ?? 1) - 1;
}

/** Whether `value` is the words a weighed rule lets a value pass by. */
function isWords(value: unknown): value is string[] {
	return (
		Array.isArray(value) &&
		value.length <= MOST_WORDS &&
		value.every(
			(word) =>
				typeof word === "string" &&
				word.length >= LEAST_WORD &&
				word.length <= MOST_WORD,
		)
	);
}

/** One weighed rule as written, or nothing where it isn't in the shape read. */
function weighedIn(row: unknown): WeighedCommitRule | undefined {
	if (!isRecord(row) || slipped(row, WEIGHED_KEYS)) return undefined;
	// No path is weighed, so a rule naming one would read as if it did.
	if ("path" in row) return undefined;
	const { rule, text, entropy, unless, unlessHolds = [], anyCase } = row;
	if (typeof rule !== "string" || !RULE_NAME.test(rule)) return undefined;
	if (anyCase !== undefined && typeof anyCase !== "boolean") return undefined;
	if (!isWords(unlessHolds)) return undefined;
	if (typeof entropy !== "number") return undefined;
	if (!(entropy > 0 && entropy <= MOST_ENTROPY)) return undefined;
	const reads = compiled(text, anyCase === true, true);
	if (reads === undefined || groupsIn(reads) === 0) return undefined;
	const passes =
		unless === undefined ? undefined : compiled(unless, anyCase === true);
	if (unless !== undefined && passes === undefined) return undefined;
	return {
		rule,
		text: reads,
		entropy,
		...(passes ? { unless: passes } : {}),
		unlessHolds: unlessHolds.map((word) => word.toLowerCase()),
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
	if (!isRecord(told) || slipped(told, ["remotes", "refuse", "weighed"])) {
		return { ok: false };
	}
	const { remotes, refuse, weighed = [] } = told;
	if (!Array.isArray(remotes) || remotes.length > MOST_REMOTES) {
		return { ok: false };
	}
	if (!Array.isArray(refuse) || refuse.length > MOST_RULES) {
		return { ok: false };
	}
	const isRemote = (remote: unknown): remote is string =>
		typeof remote === "string" && REMOTE.test(remote);
	if (!Array.isArray(weighed) || weighed.length > MOST_RULES) {
		return { ok: false };
	}
	const rules = refuse.map(ruleIn);
	const weighs = weighed.map(weighedIn);
	const names = new Set([...rules, ...weighs].map((rule) => rule?.rule));
	if (!remotes.every(isRemote) || names.size !== rules.length + weighs.length) {
		return { ok: false };
	}
	const whole = rules.filter((rule) => rule !== undefined);
	const weighedWhole = weighs.filter((rule) => rule !== undefined);
	return whole.length === rules.length && weighedWhole.length === weighs.length
		? { ok: true, value: { remotes, refuse: whole, weighed: weighedWhole } }
		: { ok: false };
}

/** The list `loaded` settles: told, untold, or unread and how. */
export function settledPublicCommits(
	loaded: ConfigLoadResult,
): SettledKey<PublicCommits> {
	return settledOne(loaded, publicCommitsIn);
}

/**
 * The list the home folder's own config tells now: the home's own
 * config, whatever config home this pi was started with, and only
 * where no link leads it out of the home's settings. A test suite
 * reads a home folder of its own, made empty for the run
 * (`tests/setup/xdg-sandbox.ts`), so it meets no list the machine it
 * runs on tells.
 */
export function toldPublicCommits(
	home: string = homedir(),
): SettledKey<PublicCommits> {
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
