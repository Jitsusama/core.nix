/**
 * The door a repository in a folder set aside is held to before any
 * git of the sweep reads it.
 *
 * A repository's own settings say where git reads its refs: a line
 * `extensions.refStorage = files:///other.git` in them has every git
 * that reads the repository take its branches and its head from
 * another folder, while git still calls the format `files` (run on
 * git 2.56, 18 December 2026). A linked tree's `commondir` does the
 * same with a path, and a file of that name in a repository's own
 * git folder moves its refs, settings and objects. A sweep that
 * asked such a repository what it holds would be told of another's,
 * and the folder would go with work nobody kept.
 *
 * So the repository is read as git would read it, by its files
 * alone, and its settings by git's own reading of the one file, in
 * no repository: `git config --file <its config> --no-includes
 * --null --get-regexp` of the format's version and everything under
 * `extensions`. The door opens only where that ends well, names at
 * least one, and each is among {@link LET_BY}; nothing here parses
 * the file. For a linked tree the file is its store's, since that is
 * the one git reads for the tree, its `commondir` must say exactly
 * `../..`, and its entry in the store must name the tree back, where
 * it stood or where it lies now. A reading that fails, a link where
 * git writes a file or a folder, and anything else keep it shut, and
 * a folder with a shut repository in it stays aside.
 *
 * Known wrong: the settings are read once, before the repository's
 * gits, so one written between that reading and a git is not seen.
 * On a cloud room a session's commands run with no fence unless the
 * session is a strict one, so this stops a line laid and left, never
 * a session that keeps writing one over its own work.
 */

import { lstatSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { readPlain } from "../../core/work/plain-file.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { messageOf } from "../carry/message.ts";
import { ledTo } from "../sandbox/nested-gits.ts";

/**
 * What git's reading of a repository's settings may say of its
 * format and its extensions, each by the one value let by: none of
 * them has git read a ref, a setting or an object from another
 * place. `preciousobjects` only keeps git from pruning, and a room's
 * own store says it.
 */
const LET_BY: Readonly<Record<string, readonly string[]>> = {
	"core.repositoryformatversion": ["0", "1"],
	"extensions.worktreeconfig": ["true"],
	"extensions.refstorage": ["files"],
	"extensions.objectformat": ["sha1"],
	"extensions.preciousobjects": ["true"],
};

/** The names git is asked for: the format's version and everything under extensions. */
const ASKED = "^(core\\.repositoryformatversion|extensions\\..*)$";

/** What a linked tree's `commondir` says, as git writes it. */
const TO_STORE = "../..";

/** How git reads a repository the door let by. */
export interface DoorOpen {
	/** Its git folder. */
	readonly gitDir: string;
	/** The folder its settings, refs and objects lie in: its git folder, or its store's. */
	readonly store: string;
	/** That it is a tree linked to a store elsewhere, which keeps its branches, tags and stash. */
	readonly linked: boolean;
	/** That it has no files of its own to change. */
	readonly bare: boolean;
}

/** A repository as the door found it: let by, or why no git reads it. */
export type Door = DoorOpen | { readonly shut: string };

/** What stands at `path`, its link not followed; nothing where nothing does. */
const seenAt = (path: string) => lstatSync(path, { throwIfNoEntry: false });

/** The text of the plain file at `path` less the newline git ends it with. */
const lineAt = (path: string): string | undefined =>
	readPlain(path)?.replace(/\n$/, "");

/**
 * Where git reads the repository at `at` from, by its files: its own
 * git folder, or the store a linked tree's `.git` file and
 * `commondir` lead to, the tree named back by its entry there among
 * `named`; or why it can't be told.
 */
function readAs(at: string, named: readonly string[]): Door {
	const dotGit = join(at, ".git");
	const seen = seenAt(dotGit);
	if (seen?.isSymbolicLink()) return { shut: "its .git is a link" };
	if (seen === undefined || seen.isDirectory()) {
		const gitDir = seen === undefined ? at : dotGit;
		if (seenAt(join(gitDir, "commondir")) !== undefined) {
			return {
				shut: `its git folder holds a commondir, which moves its refs, settings and objects (${join(gitDir, "commondir")})`,
			};
		}
		return {
			gitDir,
			store: gitDir,
			linked: false,
			bare: seen === undefined,
		};
	}
	const gitDir = seen.isFile() ? ledTo(at) : undefined;
	if (gitDir === undefined || !seenAt(gitDir)?.isDirectory()) {
		return {
			shut: "its .git is no file as git writes one, or leads to no git folder",
		};
	}
	if (seenAt(join(gitDir, "commondir")) === undefined) {
		return { gitDir, store: gitDir, linked: false, bare: false };
	}
	if (lineAt(join(gitDir, "commondir")) !== TO_STORE) {
		return {
			shut: `the commondir of its git folder ${gitDir} doesn't say exactly ${TO_STORE}`,
		};
	}
	const back = lineAt(join(gitDir, "gitdir"));
	if (back === undefined || !named.includes(back)) {
		return {
			shut: `its entry in its store, ${join(gitDir, "gitdir")}, doesn't name it back`,
		};
	}
	return {
		gitDir,
		store: dirname(dirname(gitDir)),
		linked: true,
		bare: false,
	};
}

/**
 * Whether a git of the sweep may read the repository at `at`, and
 * how git reads it: where its files lead ({@link readAs}) and what
 * git's own reading of its settings file says of its format and
 * extensions, asked through `inNone`, which runs git in no
 * repository. `named` are the `.git` paths a linked tree's entry in
 * its store may name. It never throws.
 */
export async function doorOf(
	inNone: Exec,
	at: string,
	named: readonly string[],
): Promise<Door> {
	try {
		const read = readAs(at, named);
		if ("shut" in read) return read;
		const config = join(read.store, "config");
		if (seenAt(config)?.isFile() !== true) {
			return { shut: `its settings at ${config} are no plain file` };
		}
		const said = await inNone("git", [
			"config",
			"--file",
			config,
			"--no-includes",
			"--null",
			"--get-regexp",
			ASKED,
		]);
		const entries = said.stdout.split("\0").slice(0, -1);
		if (said.code !== 0 || entries.length === 0) {
			return {
				shut: `git's reading of its settings at ${config} named no format (${oneLine(said.stderr) || `git exited ${said.code}`})`,
			};
		}
		for (const entry of entries) {
			const [name = "", ...rest] = entry.split("\n");
			const value = rest.join("\n");
			if (
				!Object.hasOwn(LET_BY, name) ||
				LET_BY[name]?.includes(value) !== true
			) {
				return {
					shut: `its settings at ${config} say ${oneLine(`${name} ${value}`)}, under which no git of the sweep reads a repository`,
				};
			}
		}
		return read;
	} catch (error) {
		return {
			shut: `how git reads it couldn't be told (${oneLine(messageOf(error))})`,
		};
	}
}
