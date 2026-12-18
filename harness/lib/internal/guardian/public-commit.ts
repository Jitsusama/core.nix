/**
 * A commit bound for a public remote, read before it is made against
 * the list its machine tells for such commits
 * (`../workplace/public-commits.ts`), and refused for what the list
 * names: a line of its message, a line it adds, a path it adds or
 * changes.
 *
 * A machine that guards its pushes refuses such a commit there, where
 * it is mended only by rewording commits already signed. Read here, it
 * is mended by rewording a line or leaving a path out. Both roads into
 * a repository ask this: the commit guardian, for a commit typed into
 * a shell, and `work record`.
 *
 * Whether a remote is public is the machine's to declare, so nothing
 * here asks the network: a commit is bound for a public remote where
 * any remote its checkout pushes to is one the machine names. A
 * machine that tells no list has no git asked of it at all.
 *
 * What is read is what the commit takes. One made of what is staged
 * has the index read: each path it adds or changes, and each line it
 * adds, a new file's every line among them. One that stages as it is
 * made, as `git commit -a`, a `git add` before it in the same call or
 * a record, has every change in the tree read beside the index,
 * untracked files too, since the index doesn't yet hold what it will;
 * its refusal says so, and that staging first has only the index read.
 * A file git calls binary, or an untracked one past a mebibyte, is
 * read by its path alone.
 */

import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import {
	type PublicCommitRule,
	type PublicCommits,
	toldPublicCommits,
	whyNoPublicCommits,
} from "../workplace/public-commits.ts";
import type { SettledKey } from "../workplace/workplace.ts";

/** A commit about to be made. */
export interface CommitToRead {
	/** The tree it is made in; absent where that can't be told. */
	readonly dir: string | undefined;
	readonly message: string;
	/**
	 * The pathspecs whose every change it stages as it is made, none
	 * naming the whole tree. Left out, it takes what is staged.
	 */
	readonly stages?: readonly string[];
}

/** What is said of a commit: its refusal, or that it went unread. */
export type PublicCommitObjection =
	| { readonly refusal: string }
	| { readonly unread: string };

/** One line a commit adds. */
interface AddedLine {
	readonly path: string;
	readonly line: number;
	readonly text: string;
}

/** How many matches a refusal lists before the rest are counted. */
const MATCHES_SHOWN = 10;

/** The largest untracked file whose lines are read. */
const MOST_UNTRACKED_BYTES = 1024 * 1024;

/**
 * A remote as a machine's list names one: its host in lower case and
 * its path, whatever scheme, user, port or `.git` its URL is spelt
 * with. Nothing for a local path, which is no remote to be public.
 */
export function remoteName(url: string): string | undefined {
	const spelt = url
		.trim()
		.replace(/\/+$/u, "")
		.replace(/\.git$/u, "");
	if (/^file:/iu.test(spelt)) return undefined;
	// With a scheme, then as `host:path`, which a path of folders alone
	// never reads as.
	const parts = spelt.includes("://")
		? /^[a-z][a-z0-9+.-]*:\/\/(?:[^@/]+@)?([^/:]+)(?::\d+)?\/+(.+)$/iu.exec(
				spelt,
			)
		: /^(?:[^@/]+@)?([^/:]+):\/*(.+)$/u.exec(spelt);
	const [, host, path] = parts ?? [];
	return host && path ? `${host.toLowerCase()}/${path}` : undefined;
}

/** Whether `name` is a remote `remotes` say is public. A name's case tells no two apart. */
function isPublic(name: string, remotes: readonly string[]): boolean {
	const lower = name.toLowerCase();
	return remotes.some((remote) => {
		const told = remote.toLowerCase();
		return told.endsWith("/") ? lower.startsWith(told) : lower === told;
	});
}

/**
 * The lines a diff adds, each with its file and its number there. The
 * diff is git's with no context and the prefixes `a/` and `b/`.
 */
export function addedLines(diff: string): AddedLine[] {
	const added: AddedLine[] = [];
	let path: string | undefined;
	let at = 0;
	let inHunk = false;
	for (const line of diff.split("\n")) {
		if (line.startsWith("diff --git ")) {
			path = undefined;
			inHunk = false;
		} else if (!inHunk && line.startsWith("+++ ")) {
			// Git ends a path that holds a space with a tab, and quotes one
			// that holds a quote or a control character.
			const named = line.slice(4).replace(/\t$/u, "").replace(/^"|"$/gu, "");
			path = named.startsWith("b/") ? named.slice(2) : undefined;
		} else if (line.startsWith("@@ ")) {
			const start = /^@@ -\d+(?:,\d+)? \+(\d+)/u.exec(line);
			at = start ? Number(start[1]) : 0;
			inHunk = true;
		} else if (inHunk && path !== undefined && line.startsWith("+")) {
			added.push({ path, line: at, text: line.slice(1) });
			at++;
		}
	}
	return added;
}

/** What a commit takes: its paths and the lines it adds. */
interface Taken {
	readonly paths: readonly string[];
	readonly added: readonly AddedLine[];
}

/** The names git ends with a NUL each. */
const named = (said: string): string[] => said.split("\0").filter(Boolean);

/** An untracked file's lines, or none where it is binary, large or gone. */
async function linesOf(dir: string, path: string): Promise<AddedLine[]> {
	try {
		const held = await readFile(join(dir, path));
		if (held.length > MOST_UNTRACKED_BYTES || held.includes(0)) return [];
		return held
			.toString("utf8")
			.split("\n")
			.map((text, index) => ({ path, line: index + 1, text }));
	} catch {
		// A file gone since git named it adds no line to a commit.
		return [];
	}
}

/**
 * What the commit takes of the tree whose top is `dir`, or nothing
 * where git can't say what is staged there.
 */
async function taken(
	exec: Exec,
	dir: string,
	stages: readonly string[] | undefined,
): Promise<Taken | undefined> {
	const git = async (...args: string[]): Promise<string | undefined> => {
		const said = await exec("git", [
			"-C",
			dir,
			"--no-optional-locks",
			"-c",
			"core.quotepath=false",
			...args,
		]);
		return said.code === 0 ? said.stdout : undefined;
	};
	const diff = async (...more: string[]): Promise<Taken | undefined> => {
		const paths = await git(
			"diff",
			"--name-only",
			"-z",
			"--diff-filter=d",
			...more,
		);
		const lines = await git(
			"diff",
			"-U0",
			"--no-color",
			"--no-ext-diff",
			"--no-textconv",
			"--src-prefix=a/",
			"--dst-prefix=b/",
			...more,
		);
		if (paths === undefined || lines === undefined) return undefined;
		return { paths: named(paths), added: addedLines(lines) };
	};
	const staged = await diff("--cached");
	if (staged === undefined || stages === undefined) return staged;
	const spec = stages.length > 0 ? ["--", ...stages] : [];
	const unstaged = await diff(...spec);
	const untracked = named(
		(await git("ls-files", "--others", "--exclude-standard", "-z", ...spec)) ??
			"",
	);
	const whole = await Promise.all(untracked.map((path) => linesOf(dir, path)));
	return {
		paths: [...staged.paths, ...(unstaged?.paths ?? []), ...untracked],
		added: [...staged.added, ...(unstaged?.added ?? []), ...whole.flat()],
	};
}

/** Where each rule of `refuse` matches the commit, said once each. */
function matches(
	refuse: readonly PublicCommitRule[],
	message: string,
	{ paths, added }: Taken,
): string[] {
	const found = new Set<string>();
	const lines = message === "" ? [] : message.split("\n");
	for (const { rule, text, path } of refuse) {
		if (text) {
			lines.forEach((line, index) => {
				if (text.test(line)) {
					found.add(`line ${index + 1} of the message, by the rule ${rule}`);
				}
			});
			for (const line of added) {
				if (text.test(line.text)) {
					found.add(`${line.path} line ${line.line}, by the rule ${rule}`);
				}
			}
		}
		for (const name of path ? paths : []) {
			if (path?.test(name)) found.add(`the path ${name}, by the rule ${rule}`);
		}
	}
	return [...found];
}

/** The refusal of a commit in `dir` bound for `remote`, for `found`. */
function refusal(
	dir: string,
	remote: string,
	found: readonly string[],
	stages: readonly string[] | undefined,
): string {
	const more = found.length - MATCHES_SHOWN;
	return [
		`This machine refuses the commit in ${dir}: it is bound for a public remote, ${remote}, and holds what the machine's list for such commits names:`,
		...found.slice(0, MATCHES_SHOWN).map((match) => `- ${match}`),
		...(more > 0 ? [`- and ${more} more`] : []),
		...(stages === undefined
			? []
			: [
					`The commit stages as it is made, so every change in ${stages.length > 0 ? "the paths it names" : "the tree"} was read beside what is staged. A commit of what a call before it staged has only that read.`,
				]),
		`Here it is mended by rewording a line or leaving a path out; once pushed, only by rewording commits already signed. Reword each line named, in the message or in its file, and leave each path named out of the commit (git -C ${dir} restore --staged -- PATH unstages one), then commit again.`,
	].join("\n");
}

/**
 * What is said of `commit` before it is made: its refusal where it is
 * bound for a public remote and holds what the machine's list names,
 * that it went unread where the machine's config tried to tell a list
 * and couldn't be read, and nothing otherwise. `told` is the list as
 * the machine's config settles it, unless the home folder's own.
 */
export async function publicCommitObjection(
	exec: Exec,
	commit: CommitToRead,
	told: SettledKey<PublicCommits> = toldPublicCommits(),
): Promise<PublicCommitObjection | undefined> {
	if (told.unread !== undefined) {
		return {
			unread: `This machine's list for commits bound for a public remote couldn't be read, so this commit was not read against it: ${whyNoPublicCommits(told.unread)}. The config is the person's to mend: tell them, where this commit is bound for a public remote.`,
		};
	}
	const list = told.value;
	if (list === undefined) return undefined;
	const { dir } = commit;
	if (dir === undefined) {
		return {
			refusal:
				"This machine reads a commit bound for a public remote before it is made, and can't tell which folder this one runs in. Name the folder plainly, as `git -C FOLDER commit`, and commit again.",
		};
	}
	// In no repository git names no remote, and the commit fails there
	// too. A remote git fetches part of is named with its filter after.
	const remotes = await exec("git", ["-C", dir, "remote", "-v"]);
	if (remotes.code !== 0) return undefined;
	const bound = remotes.stdout
		.split("\n")
		.map((line) => /^\S+\t(.+) \(push\)(?: \[.*\])?$/u.exec(line)?.[1])
		.map((url) => (url === undefined ? undefined : remoteName(url)))
		.find((name) => name !== undefined && isPublic(name, list.remotes));
	if (bound === undefined) return undefined;
	// Git names a diff's paths from the tree's top, and untracked files
	// from the folder it runs in, so all of it is asked at the top.
	const top = await exec("git", ["-C", dir, "rev-parse", "--show-toplevel"]);
	const takes =
		top.code === 0
			? await taken(exec, top.stdout.trim(), commit.stages)
			: undefined;
	if (takes === undefined) {
		return {
			unread: `Git didn't say what the commit in ${dir} takes, so it was not read against this machine's list for commits bound for a public remote, as ${bound} is. Read what it holds against what such a remote may be sent before it is pushed.`,
		};
	}
	const found = matches(list.refuse, commit.message, takes);
	return found.length === 0
		? undefined
		: { refusal: refusal(dir, bound, found, commit.stages) };
}
