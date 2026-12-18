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
 * --null --get-regexp` of the format's version, everything under
 * `extensions`, and `core.worktree` and `core.bare`. The door opens
 * only where that ends well, names a format, and each format and
 * extension is among {@link LET_BY}; nothing here parses the file.
 * For a linked tree the file is its store's, since that is the one
 * git reads for the tree, its `commondir` must say exactly `../..`,
 * and its entry in the store must name the tree back, where it stood
 * or where it lies now. A reading that fails, a link where git
 * writes a file or a folder, and anything else keep it shut, and a
 * folder with a shut repository in it stays aside.
 *
 * `core.worktree` has git read another folder's files as the
 * repository's own: a status of such a repository lists that
 * folder's changes and none of its own (run on git 2.56, 18 December
 * 2026), so its own would go unkept and unsaid. The door opens only
 * where it is unset or names the repository's own folder, as a
 * submodule's does, and where `core.bare` agrees with the files:
 * unset or true for a repository with no files of its own, unset or
 * false for any other. Under `extensions.worktreeConfig` git reads
 * both from the tree's own `config.worktree` too, over the store's,
 * and applies them to a linked tree, which it otherwise holds to
 * neither; so that file is asked the same way where it stands, and
 * must name no format or extension.
 *
 * A tree linked to a store that lies in the same folder names that
 * store by the path the folder stood at, which the move aside ended:
 * no git reads the tree where it lies now, and none will until the
 * folder is given back. The door says so apart, since a folder with
 * one never goes by its days.
 *
 * Known wrong: the settings are read once, before the repository's
 * gits, so one written between that reading and a git is not seen.
 * On a cloud room a session's commands run with no fence unless the
 * session is a strict one, so this stops a line laid and left, never
 * a session that keeps writing one over its own work.
 */

import { lstatSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, join, resolve } from "node:path";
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

/** The setting that names the folder git reads a repository's files in. */
const WORKTREE = "core.worktree";

/** The setting that says a repository has no files of its own. */
const BARE = "core.bare";

/** The setting under which git reads a tree's own settings file too. */
const TREES_OWN = "extensions.worktreeconfig";

/**
 * The names git is asked for: the format's version, everything under
 * extensions, and where it reads the repository's files.
 */
const ASKED =
	"^(core\\.repositoryformatversion|core\\.worktree|core\\.bare|extensions\\..*)$";

/**
 * How the door's words open for a tree linked to a store that lay in
 * the same folder: the one kind no pass will ever read, which a pass
 * counts apart by these words (`lanes-pass.ts`).
 */
export const LINKED_WITHIN =
	"it is a tree linked to a store that lay in the same folder";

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
function readAs(
	at: string,
	named: readonly string[],
	stood: string | undefined,
): Door {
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
		const spelled = seen.isFile()
			? /^gitdir: (.+)$/.exec(lineAt(dotGit) ?? "")?.[1]
			: undefined;
		if (
			stood !== undefined &&
			spelled?.startsWith(`${stood}/`) === true &&
			seenAt(spelled) === undefined
		) {
			return {
				shut: `${LINKED_WITHIN}, and its .git names that store where the folder stood (${oneLine(spelled)}), so no git reads it where it lies now and no pass after this one will: only giving the folder back has it read again`,
			};
		}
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
 * What git's own reading of the settings file at `config` says of
 * the names {@link ASKED}, each a name and its value, asked through
 * `inNone`; or why it couldn't be read. A file that names none ends
 * git 1 with nothing said.
 */
async function settingsAt(
	inNone: Exec,
	config: string,
): Promise<readonly (readonly [string, string])[] | { readonly shut: string }> {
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
	const none = said.code === 1 && `${said.stdout}${said.stderr}` === "";
	if (said.code !== 0 && !none) {
		return {
			shut: `git couldn't read its settings at ${config} (${oneLine(said.stderr) || `git exited ${said.code}`})`,
		};
	}
	return said.stdout
		.split("\0")
		.slice(0, -1)
		.map((entry): readonly [string, string] => {
			const [name = "", ...rest] = entry.split("\n");
			return [name, rest.join("\n")];
		});
}

/**
 * Why the folder git reads the files of the repository `read` in
 * isn't its own at `at`, by what its settings say of `core.worktree`
 * and `core.bare`, or nothing. Git takes a `core.worktree` that is
 * no whole path from the repository's git folder.
 */
function filesElsewhere(
	at: string,
	read: DoorOpen,
	said: ReadonlyMap<string, string>,
): string | undefined {
	const bare = said.get(BARE);
	if (bare !== undefined && bare !== "true" && bare !== "false") {
		return `its settings say ${oneLine(`${BARE} ${bare}`)}, which is neither true nor false`;
	}
	if (bare !== undefined && (bare === "true") !== read.bare) {
		return `its settings say ${BARE} ${bare}, and its files say otherwise`;
	}
	const tree = said.get(WORKTREE);
	if (tree === undefined) return undefined;
	const named = isAbsolute(tree) ? tree : resolve(read.gitDir, tree);
	if (
		read.bare ||
		seenAt(named) === undefined ||
		realpathSync(named) !== realpathSync(at)
	) {
		return `its settings say ${oneLine(`${WORKTREE} ${tree}`)}, which has git read another folder's files as its own`;
	}
	return undefined;
}

/**
 * Whether a git of the sweep may read the repository at `at`, and
 * how git reads it: where its files lead ({@link readAs}) and what
 * git's own reading of its settings file says of its format, its
 * extensions and where its files lie, asked through `inNone`, which
 * runs git in no repository. `named` are the `.git` paths a linked
 * tree's entry in its store may name, and `stood` the folder the
 * folder set aside stood at. It never throws.
 */
export async function doorOf(
	inNone: Exec,
	at: string,
	named: readonly string[],
	stood?: string,
): Promise<Door> {
	try {
		const read = readAs(at, named, stood);
		if ("shut" in read) return read;
		const config = join(read.store, "config");
		const entries = await settingsAt(inNone, config);
		if ("shut" in entries) return entries;
		const said = new Map<string, string>();
		for (const [name, value] of entries) {
			const files = name === WORKTREE || name === BARE;
			if (
				!files &&
				(!Object.hasOwn(LET_BY, name) || LET_BY[name]?.includes(value) !== true)
			) {
				return {
					shut: `its settings at ${config} say ${oneLine(`${name} ${value}`)}, under which no git of the sweep reads a repository`,
				};
			}
			said.set(name, value);
		}
		if (!said.has("core.repositoryformatversion")) {
			return {
				shut: `git's reading of its settings at ${config} named no format`,
			};
		}
		const own = join(read.gitDir, "config.worktree");
		const treesOwn = said.has(TREES_OWN);
		if (treesOwn && seenAt(own) !== undefined) {
			const more = await settingsAt(inNone, own);
			if ("shut" in more) return more;
			for (const [name, value] of more) {
				if (name !== WORKTREE && name !== BARE) {
					return {
						shut: `its tree's own settings at ${own} say ${oneLine(`${name} ${value}`)}, which only a store's settings may name`,
					};
				}
				said.set(name, value);
			}
		}
		// Git holds a linked tree to neither setting unless it reads the tree's own.
		const elsewhere =
			read.linked && !treesOwn ? undefined : filesElsewhere(at, read, said);
		return elsewhere === undefined ? read : { shut: elsewhere };
	} catch (error) {
		return {
			shut: `how git reads it couldn't be told (${oneLine(messageOf(error))})`,
		};
	}
}
