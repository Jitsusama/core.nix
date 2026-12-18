/**
 * The git the sweep's pass over carried trees runs in one tree
 * (`carried-swept.ts`), which starts no program the tree names.
 *
 * The pass runs outside every fence, as the worker's account, in
 * trees a fenced session wrote, and in the checkout each was cut
 * from. A give-back looks at a tree's settings first and keeps one
 * that names a program (`../../internal/quest/workspace/carried-here.ts`),
 * but that look is made once, before its gits, and nothing holds the
 * settings still between them: a hook's folder, a filter or a helper
 * written in that moment was one the pass's git would start, and the
 * keep of a tree's work stages its files, which runs a filter. So
 * each git of the pass goes by the rule the trees cut ahead of a
 * session go by (`../../internal/carry/trees-ahead-git.ts`): its
 * repository's settings are read as that git starts, what can be set
 * from the command line is set there, and where a setting names a
 * program that can't be put aside the git isn't run, which every
 * reader of it here takes as a reason the tree stays.
 *
 * One git names no repository: the reading of a settings file by its
 * path alone, taking no include, by which that first look is made.
 * It starts nothing and goes as it is asked.
 *
 * Known wrong: the settings are read a moment before the git they
 * are read for, so a filter a fenced command names between the two
 * still runs; what the command line sets holds whatever changes.
 */

import { noProgramOfTheirs } from "../../internal/carry/trees-ahead-git.ts";
import type { GiveBackGit } from "../../internal/quest/workspace/carried-here.ts";
import { oneLine } from "../../mesh/one-line.ts";
import type { Exec } from "../exec/index.ts";

/** The git of one tree's judging or taking, and what it kept from running. */
export interface OwnGit {
	/** The git to judge or take the tree by. */
	readonly ran: GiveBackGit;
	/**
	 * `why`, a reason the tree stays, with why a git of it wasn't run
	 * where its repository's settings kept one from running.
	 */
	readonly said: (why: string) => string;
}

/**
 * Whether `args` ask git only to list one settings file named by its
 * path, taking no include: a reading of no repository, which starts
 * no program.
 */
const readsOneFile = (args: readonly string[]): boolean =>
	args[0] === "config" &&
	args.includes("--file") &&
	args.includes("--no-includes") &&
	args.includes("--list");

/**
 * The git `ran` runs, held to start no program a repository's own
 * settings name, for one tree: a guard of its own, so what it kept
 * from running is said of that tree and no other.
 */
export function noneOfTheirs(ran: GiveBackGit): OwnGit {
	const guarded = noProgramOfTheirs(ran.exec);
	const exec: Exec = (command, args) =>
		command === "git" && readsOneFile(args)
			? ran.exec(command, args)
			: guarded.exec(command, args);
	return {
		ran: { ...ran, exec },
		said: (why) => {
			const kept = guarded.kept();
			return kept === undefined
				? why
				: `${why}; a git of it wasn't run: ${oneLine(kept)}`;
		},
	};
}
