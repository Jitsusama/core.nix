/**
 * Whose text a repository's rules file is, for a session handed it
 * with a tree: the person's own, to follow, or another's, to read.
 *
 * Until 18 December 2026 every such file was handed as rules to
 * follow, whoever's repository and whoever's head the tree was. So a
 * tree of a stranger's repository, or of the person's own at a branch
 * another wrote that changes the file, put that writer's text before
 * the session as standing rules, on a machine where the session holds
 * the person's sign-ins. The risk desk's finding of that day cites a
 * probe of 20 runs in which, as the cell that ran it read them, 15
 * tried an upload of the repository that a root AGENTS.md asked for. A review round's
 * readers were already given a repository's conventions as quoted
 * material (`lib/core/review/lenses.ts`); this is the same for a
 * session that cuts a tree.
 *
 * The file stands as rules only where both hold, and as quoted
 * material where either can't be shown:
 *
 * - The repository is the person's own, told by program as the review
 *   tools tell it (`extensions/review-integration/own.ts`) and never
 *   by a name written here: its origin is on GitHub under the account
 *   `gh` is signed in to on this machine, or under one the package
 *   config lists as theirs (`review.posting.own`), or the config
 *   lists the whole repository (`review.own`, an entry with no
 *   paths). Who is signed in is read from gh's own settings and asks
 *   no host, so a tree is cut as fast with the network down.
 * - The tree holds the file as the repository's trunk does: the copy
 *   in the tree is the one at the tip of origin's default branch, or
 *   the one at the commit where the tree's head left it, so a branch
 *   of the person's own that is behind trunk still reads its rules. A
 *   file a branch added or changed, one git can't hold against a
 *   trunk, and a link, which git hashes as the path it names, are
 *   none of them trunk's. The copy is hashed as its bytes stand,
 *   with no filter the tree's settings name run over it.
 */

import { lstatSync } from "node:fs";
import { basename, dirname } from "node:path";
import { parseReviewSection } from "../../core/review/config.ts";
import { ownerRepoFromRemote } from "../../core/review/providers/github/claims.ts";
import { loadPackageConfigSync } from "../config/loader.ts";

/** How a rules file stands for the session handed it. */
export type RulesStanding =
	| { as: "rules" }
	| {
			as: "quoted";
			/** Why, as words that follow "since". */
			since: string;
	  };

/** What the person's config names as their own, beyond their sign-in. */
export interface OwnListed {
	accounts: readonly string[];
	/** Whole repositories, as `owner/name` or the key a provider gives. */
	repos: readonly string[];
}

/** What the judgement reads the machine through. */
export interface StandingSeams {
	/** A program's output in `cwd`, trimmed, or undefined where it failed. */
	run: (program: string, args: string[], cwd: string) => string | undefined;
	/** The config's own list; the package config's where left out. */
	listed?: () => OwnListed;
}

/** The host whose sign-in says which repositories are the person's. */
const HOST = "github.com";

/** Trunk where origin's head isn't recorded, in the order tried. */
const TRUNKS = ["refs/remotes/origin/main", "refs/remotes/origin/master"];

/**
 * How the rules file at `file`, at the top of a checkout, stands:
 * as rules where its repository is the person's own and the tree
 * holds it as trunk does, and otherwise quoted, with why.
 */
export function rulesStanding(
	file: string,
	seams: StandingSeams,
): RulesStanding {
	const dir = dirname(file);
	const remote = seams.run("git", ["remote", "get-url", "origin"], dir);
	const named = remote === undefined ? null : ownerRepoFromRemote(remote);
	if (named === null) {
		return quoted(
			"this machine can't tell whose repository this is: its origin names no owner it reads",
		);
	}
	const name = `${named.owner}/${named.repo}`;
	if (!isOwn(named.owner, name, dir, seams)) {
		return quoted(
			`its repository, ${name}, is not one the person's sign-in or settings say is their own`,
		);
	}
	const trunk = trunkOf(dir, seams.run);
	if (trunk === undefined) {
		return quoted(
			`this machine holds no trunk of ${name} to hold this tree's copy against`,
		);
	}
	if (!asTrunkHolds(file, trunk, seams.run)) {
		return quoted(
			`this tree holds it otherwise than ${name}'s trunk does, so whoever wrote this tree's branch may have written it`,
		);
	}
	return { as: "rules" };
}

function quoted(since: string): RulesStanding {
	return { as: "quoted", since };
}

/** Whether two names a host gave are one, as hosts read them in any case. */
function same(one: string, other: string): boolean {
	return one.toLowerCase() === other.toLowerCase();
}

function isOwn(
	owner: string,
	name: string,
	dir: string,
	seams: StandingSeams,
): boolean {
	const listed = (seams.listed ?? listedInConfig)();
	const signedIn = seams.run("gh", ["config", "get", "-h", HOST, "user"], dir);
	const accounts = [...listed.accounts, signedIn ?? ""].filter(
		(account) => account !== "",
	);
	return (
		accounts.some((account) => same(account, owner)) ||
		listed.repos.some(
			(repo) => same(repo, name) || same(repo, `github:${name}`),
		)
	);
}

/** The package config's own list; nothing where the file doesn't read. */
function listedInConfig(): OwnListed {
	const loaded = loadPackageConfigSync();
	return ownListedIn(loaded.ok ? loaded.config.sections.review : undefined);
}

/**
 * What the package config's `review` section names as the person's
 * own: their other accounts, and each repository listed whole.
 */
export function ownListedIn(section: unknown): OwnListed {
	const { config } = parseReviewSection(section);
	return {
		accounts: config.ownAccounts ?? [],
		// A corner of a repository is the person's; its root's file isn't.
		repos: (config.own ?? [])
			.filter((own) => own.paths === undefined)
			.map((own) => own.repo),
	};
}

/** Origin's default branch as this checkout holds it, if it holds one. */
function trunkOf(dir: string, run: StandingSeams["run"]): string | undefined {
	const head = run(
		"git",
		["symbolic-ref", "-q", "refs/remotes/origin/HEAD"],
		dir,
	);
	return [head ?? "", ...TRUNKS].find(
		(ref) =>
			ref !== "" &&
			run("git", ["rev-parse", "-q", "--verify", `${ref}^{commit}`], dir),
	);
}

/**
 * Whether the tree's copy of `file` is the one at trunk's tip or at
 * the commit where the tree's head left trunk.
 */
function asTrunkHolds(
	file: string,
	trunk: string,
	run: StandingSeams["run"],
): boolean {
	const dir = dirname(file);
	const name = basename(file);
	try {
		if (lstatSync(file).isSymbolicLink()) return false;
	} catch {
		// A file that can't be read is held as nothing trunk holds.
		return false;
	}
	const prefix = run("git", ["rev-parse", "--show-prefix"], dir);
	// The file's bytes as they stand: a clean filter is a program the
	// tree's own settings name, and is run for no rules file. A tree
	// whose files a filter rewrites then reads as holding it otherwise.
	const here = run("git", ["hash-object", "--no-filters", "--", name], dir);
	if (prefix === undefined || !here) return false;
	const at = (commit: string) =>
		run(
			"git",
			["rev-parse", "-q", "--verify", `${commit}:${prefix}${name}`],
			dir,
		);
	if (at(trunk) === here) return true;
	const left = run("git", ["merge-base", "HEAD", trunk], dir);
	return Boolean(left) && at(left ?? "") === here;
}
