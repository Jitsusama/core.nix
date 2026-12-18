/**
 * A commit bound for a public remote, read before it is made against
 * the list its machine tells for such commits
 * (`../workplace/public-commits.ts`), and refused for what the list
 * names: a line of its message, a line it adds, a path it adds or
 * changes. A weighed rule of the list refuses a line by how mixed the
 * value its pattern takes is (`entropyOf`), unless the value holds a
 * word the rule lets pass, which is how a guard's secret scan tells a
 * key from a word.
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
 * A file git calls binary, or an untracked one past a mebibyte or
 * reached by a link, is read by its path alone.
 *
 * A commit that concludes a merge has two parents, and a line or a
 * path is its own only where it is added against both. So where a
 * merge is under way, `MERGE_HEAD` in the tree's git folder naming
 * one commit, and a remote the machine says is public holds that
 * commit among the branches the tree keeps of it, what stands
 * unchanged in the tree taken in is not read: the remote holds each
 * such line, and the list may have gained a rule since it was
 * written. What the join writes or changes is read as in any commit.
 * A merge of more commits than one, of a commit no public remote is
 * seen to hold, or one a read of these fails on, is read against HEAD
 * alone, as a commit outside a merge is. So is one whose only holder
 * has a URL that isn't public, to fetch from or to push to, or a name
 * its branches can't be asked for by alone.
 *
 * That a remote holds a commit is the tree's own record, which
 * nothing here asks the remote to bear out: a fetch and a push write
 * those branches, and so can any command run in the tree. A machine
 * that guards its pushes reads there what such a record let by.
 *
 * A file left clashing, in a merge or outside one, is read as the
 * tree holds it where the commit stages it: git says what such a file
 * changes against its index in a form that names no line added.
 *
 * A commit half read is not made: a read git refuses, a file the
 * disk refuses or a folder that isn't there refuses the commit,
 * naming the read that failed. Only a list the machine's config
 * tried to tell and couldn't be read holds no commit, and the
 * commit's result says it went unread.
 *
 * Git runs what a repository's settings name: a file monitor, a
 * filter over a file it reads from the tree. No read here starts a
 * file monitor, and which remotes a folder pushes to and where its
 * top is are asked plainly, since git runs nothing to say them. What
 * the commit takes is asked of the reader the caller gives, which a
 * caller outside a fence holds to where no fenced command could have
 * written what git runs (`lib/internal/sandbox/tree-git.ts`); where
 * that reader refuses, the commit is refused as any half read.
 */

import { lstat, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { NO_FSMONITOR } from "../../core/work/history.ts";
import { readPlain } from "../../core/work/plain-file.ts";
import {
	type PublicCommits,
	toldPublicCommits,
	type WeighedCommitRule,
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

/** How much of what a failed read said a refusal repeats. */
const MOST_WHY = 600;

/** How git ends where the folder it is asked in is no repository. */
const NO_REPOSITORY = 128;

/** The largest untracked file whose lines are read. */
const MOST_UNTRACKED_BYTES = 1024 * 1024;

/** A commit as git names one whole, by either of its hashes. */
const COMMIT_ID = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/u;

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

/** One line `git remote -v` says: a remote's name, a URL of it, and whether it is pushed to or fetched from. */
interface RemoteUrl {
	readonly remote: string;
	readonly url: string;
	readonly pushes: boolean;
}

/** Each URL `said`, what `git remote -v` printed, names. A remote git fetches part of is named with its filter after. */
function remoteUrls(said: string): RemoteUrl[] {
	return said.split("\n").flatMap((line) => {
		const [, remote, url, use] =
			/^(\S+)\t(.+) \((fetch|push)\)(?: \[.*\])?$/u.exec(line) ?? [];
		return remote && url ? [{ remote, url, pushes: use === "push" }] : [];
	});
}

/** A remote's name git reads in `--remotes=` as that name: no pattern of its own, and no folder beneath another's. */
const PLAIN_REMOTE = /^[A-Za-z0-9._-]+$/u;

/**
 * Whether the branches the tree keeps of `remote` are asked for by
 * its name and are its alone: the name is plain, and none of `all`
 * keeps its own beneath it.
 */
const keepsItsOwn = (remote: string, all: readonly RemoteUrl[]): boolean =>
	PLAIN_REMOTE.test(remote) &&
	!all.some((other) => other.remote.startsWith(`${remote}/`));

/** Whether `name` is a remote `remotes` say is public. A name's case tells no two apart. */
function isPublic(name: string, remotes: readonly string[]): boolean {
	const lower = name.toLowerCase();
	return remotes.some((remote) => {
		// A remote the list writes with `.git` names the one without.
		const told = remote.toLowerCase().replace(/\.git$/u, "");
		return told.endsWith("/") ? lower.startsWith(told) : lower === told;
	});
}

/** A line without the carriage return it ends in, which is no part of its words. */
const bare = (line: string): string => line.replace(/\r$/u, "");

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
		// Any file's opening ends the one before it, a clashing file's
		// too, which git opens `diff --cc`: its hunks open `@@@` and are
		// not read here, nor as the lines of the file before.
		if (line.startsWith("diff --")) {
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
			added.push({ path, line: at, text: bare(line.slice(1)) });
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

/** A read git or the disk refused, in words a refusal says whole. */
class ReadFailed extends Error {}

/** What `read` says, or nothing where git refused it. */
const ifRead = <T>(read: Promise<T>): Promise<T | undefined> =>
	read.catch((error: unknown) => {
		if (error instanceof ReadFailed) return undefined;
		throw error;
	});

/**
 * What two readings of one tree both hold: the paths each names and
 * the lines each adds at the same place. Both read the same tree, so a
 * line stands at one number in both.
 */
function inBoth(one: Taken, other: Taken): Taken {
	const place = ({ path, line, text }: AddedLine) =>
		`${path}\0${line}\0${text}`;
	const paths = new Set(other.paths);
	const added = new Set(other.added.map(place));
	return {
		paths: one.paths.filter((path) => paths.has(path)),
		added: one.added.filter((line) => added.has(place(line))),
	};
}

/**
 * The commit a merge under way in `dir` takes in, where the commit
 * about to be made concludes it and one of `holders`, the public
 * remotes of the tree, holds that commit among the branches the tree
 * keeps of it. Nothing where no merge is under way, and nothing where
 * that can't be told: a mark that isn't a plain file, more commits
 * than one, what names no commit, or a commit no holder is seen to
 * hold.
 */
async function takenIn(
	git: (...args: string[]) => Promise<string>,
	dir: string,
	holders: readonly string[],
): Promise<string | undefined> {
	if (holders.length === 0) return undefined;
	const mark = await ifRead(git("rev-parse", "--git-path", "MERGE_HEAD"));
	if (mark === undefined) return undefined;
	// No file is no merge, and a link, a pipe or a file that won't read
	// is a merge unread: each leaves the commit read against HEAD alone.
	// Read without waiting, since a command in the tree chooses what
	// stands at the mark.
	const marked = readPlain(resolve(dir, mark.trim())) ?? "";
	const [commit, ...others] = marked.split("\n").filter(Boolean);
	if (commit === undefined || others.length > 0 || !COMMIT_ID.test(commit)) {
		return undefined;
	}
	// The first commit it reaches that no branch kept of a holder does.
	// Asked as a commit: git says nothing of a tree or a file named so,
	// as it says nothing of a commit a holder has.
	const beyond = await ifRead(
		git(
			"rev-list",
			"--max-count=1",
			`${commit}^{commit}`,
			"--not",
			...holders.map((remote) => `--remotes=${remote}`),
		),
	);
	return beyond?.trim() === "" ? commit : undefined;
}

/** Whether `error` says the file was not there. */
const gone = (error: unknown): boolean =>
	error instanceof Error && "code" in error && error.code === "ENOENT";

/**
 * An untracked file's lines. None where it is no file of its own, as
 * a link, which a commit takes as the path it names and never what
 * lies there; none where it is past the size read, judged before any
 * of it is read; none where it holds a NUL, or is gone since git
 * named it. Any other read that fails is a read that failed.
 */
async function linesOf(dir: string, path: string): Promise<AddedLine[]> {
	const at = join(dir, path);
	try {
		const is = await lstat(at);
		if (!is.isFile() || is.size > MOST_UNTRACKED_BYTES) return [];
		const held = await readFile(at);
		if (held.includes(0)) return [];
		return held
			.toString("utf8")
			.split("\n")
			.map((text, index) => ({ path, line: index + 1, text: bare(text) }));
	} catch (error) {
		if (gone(error)) return [];
		throw new ReadFailed(
			`the untracked file ${at} couldn't be read (${error instanceof Error ? error.message : String(error)})`,
		);
	}
}

/** What git says of `args` in `dir`, or the read that failed. */
async function asked(
	exec: Exec,
	dir: string,
	args: string[],
	more: string[] = [],
): Promise<string> {
	const said = await exec("git", [
		"-C",
		dir,
		...NO_FSMONITOR,
		...more,
		...args,
	]);
	if (said.code === 0) return said.stdout;
	const why = said.stderr.trim().replace(/\s+/gu, " ").slice(0, MOST_WHY);
	throw new ReadFailed(
		`\`git ${args.join(" ")}\` ended ${said.code} in ${dir}${why ? `, saying: ${why}` : ""}`,
	);
}

/**
 * What the commit takes of the tree whose top is `dir`. A read git
 * refuses, of what is staged or of what the commit stages as it is
 * made, is thrown as the read that failed: a commit half read is not
 * read. `holders` are the public remotes of the tree, by name: where the commit concludes a merge of what one holds, what
 * the tree taken in holds unchanged is no part of what it takes.
 */
async function taken(
	exec: Exec,
	dir: string,
	stages: readonly string[] | undefined,
	holders: readonly string[],
): Promise<Taken> {
	const git = (...args: string[]): Promise<string> =>
		asked(exec, dir, args, [
			"--no-optional-locks",
			"-c",
			"core.quotepath=false",
		]);
	const diff = async (...more: string[]): Promise<Taken> => {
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
		return { paths: named(paths), added: addedLines(lines) };
	};
	const joined = await takenIn(git, dir, holders);
	// A reading against HEAD, less what the commit taken in holds
	// unchanged; whole where that commit's reading fails.
	const own = async (
		read: (...against: string[]) => Promise<Taken>,
		...head: string[]
	): Promise<Taken> => {
		const ours = await read(...head);
		if (joined === undefined) return ours;
		const theirs = await ifRead(read(joined));
		return theirs === undefined ? ours : inBoth(ours, theirs);
	};
	const staged = await own((...against) => diff("--cached", ...against));
	if (stages === undefined) return staged;
	const spec = stages.length > 0 ? ["--", ...stages] : [];
	const unstaged = await diff(...spec);
	// A clashing file has no one entry in the index to be read against,
	// so what the tree holds of it is read against the commits
	// themselves, and its path counts only where that reading names it.
	// Each is asked for by its name as it is written, which git would
	// read as a pattern where it opens with a colon.
	const clashing = new Set(
		named(await git("diff", "--name-only", "-z", "--diff-filter=U", ...spec)),
	);
	const settled =
		clashing.size === 0
			? { paths: [], added: [] }
			: await own(
					(...against) =>
						diff(
							...against,
							"--",
							...[...clashing].map((path) => `:(literal)${path}`),
						),
					"HEAD",
				);
	const untracked = named(
		await git("ls-files", "--others", "--exclude-standard", "-z", ...spec),
	);
	// One at a time, so a tree of many holds one file in memory at once.
	const whole: AddedLine[] = [];
	for (const path of untracked) whole.push(...(await linesOf(dir, path)));
	return {
		paths: [
			...[...staged.paths, ...unstaged.paths].filter(
				(path) => !clashing.has(path),
			),
			...settled.paths,
			...untracked,
		],
		added: [...staged.added, ...unstaged.added, ...settled.added, ...whole],
	};
}

/**
 * How mixed `value` is: its Shannon entropy, in bits a character over
 * the characters it holds. A letter repeated weighs 0, and sixteen
 * characters each met once weigh 4.
 */
export function entropyOf(value: string): number {
	const counts = new Map<string, number>();
	let length = 0;
	for (const character of value) {
		counts.set(character, (counts.get(character) ?? 0) + 1);
		length += 1;
	}
	let bits = 0;
	for (const count of counts.values()) {
		bits -= (count / length) * Math.log2(count / length);
	}
	return bits;
}

/** Whether any match of `rule` in `line` takes a value it refuses. */
function weighsIn(
	{ text, entropy, unless, unlessHolds }: WeighedCommitRule,
	line: string,
) {
	for (const match of line.matchAll(text)) {
		// The first group to take part holds the value, as a scan that
		// names no group reads one; where none did, nothing is weighed.
		const value = match.slice(1).find((group) => group);
		if (value === undefined) continue;
		// Weighed first: few values reach the floor, and the words are many.
		if (entropyOf(value) < entropy || unless?.test(value)) continue;
		const lower = value.toLowerCase();
		if (!unlessHolds.some((word) => lower.includes(word))) return true;
	}
	return false;
}

/**
 * Where each rule of `refuse` matches the commit and each of
 * `weighed` refuses a line of it, said once each.
 */
function matches(
	{ refuse, weighed }: PublicCommits,
	message: string,
	{ paths, added }: Taken,
): string[] {
	const found = new Set<string>();
	const lines = message === "" ? [] : message.split("\n").map(bare);
	for (const rule of weighed) {
		lines.forEach((line, index) => {
			if (weighsIn(rule, line)) {
				found.add(`line ${index + 1} of the message, by the rule ${rule.rule}`);
			}
		});
		for (const line of added) {
			if (weighsIn(rule, line.text)) {
				found.add(`${line.path} line ${line.line}, by the rule ${rule.rule}`);
			}
		}
	}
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
 * `reads` runs the git that says what the commit takes, `exec`
 * itself unless the caller holds those reads to somewhere.
 */
export async function publicCommitObjection(
	exec: Exec,
	commit: CommitToRead,
	told: SettledKey<PublicCommits> = toldPublicCommits(),
	reads: Exec = exec,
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
				"This machine reads a commit bound for a public remote before it is made, and can't tell which folder this one runs in: a `cd` before it goes somewhere the call doesn't say outright. A variable is followed only where the call sets it to plain words first, by a command of its own, as `T=/the/whole/folder; cd \"$T\" && git commit` does. Name the folder plainly, as `git -C /the/whole/folder commit`, and commit again.",
		};
	}
	// A folder written with a substitution, or with a variable the call
	// doesn't set to plain words before the commit, is read as it is
	// written, and names no folder: the shell would run the commit
	// somewhere this reading never looked.
	const stands = await lstat(dir).then(
		(is) => is.isDirectory() || is.isSymbolicLink(),
		() => false,
	);
	if (!stands) {
		return {
			refusal: `This machine reads a commit bound for a public remote before it is made, and finds no folder at ${dir}, where this one is written to run. A variable in a folder's name is followed only where the call sets it to plain words before the commit, by a command of its own, as \`T=/the/whole/folder; git -C "$T" commit\` does; any other, and a substitution, is read as it is written. Write the folder out whole, as \`git -C /the/whole/folder commit\`, and commit again.`,
		};
	}
	// In no repository git ends 128 and names no remote, and the commit
	// fails there too.
	const remotes = await exec("git", [
		"-C",
		dir,
		...NO_FSMONITOR,
		"remote",
		"-v",
	]);
	if (remotes.code === NO_REPOSITORY) return undefined;
	if (remotes.code !== 0) {
		return {
			refusal: `This machine reads a commit bound for a public remote before it is made, and can't tell whether the one in ${dir} is: \`git remote -v\` ended ${remotes.code} there. Run it there to see what stops it, mend that and commit again.`,
		};
	}
	const urls = remoteUrls(remotes.stdout).map((told) => ({
		...told,
		name: remoteName(told.url),
	}));
	const open = urls.filter(
		({ name }) => name !== undefined && isPublic(name, list.remotes),
	);
	const bound = open.find(({ pushes }) => pushes)?.name;
	if (bound === undefined) return undefined;
	// A remote holds what the tree keeps of it only where each of its
	// URLs is public: a push moves those branches as a fetch does.
	const holders = [...new Set(open.map(({ remote }) => remote))].filter(
		(remote) =>
			keepsItsOwn(remote, urls) &&
			urls.every((url) => url.remote !== remote || open.includes(url)),
	);
	// Git names a diff's paths from the tree's top, and untracked files
	// from the folder it runs in, so all of it is asked at the top.
	let takes: Taken;
	try {
		const top = await asked(exec, dir, ["rev-parse", "--show-toplevel"]);
		takes = await taken(reads, top.trim(), commit.stages, holders);
	} catch (error) {
		if (!(error instanceof ReadFailed)) throw error;
		return {
			refusal: `This machine refuses the commit in ${dir}: it is bound for a public remote, ${bound}, and can't be read against the machine's list for such commits, since ${error.message}. Run that read there to see what stops it, mend that and commit again; a commit half read is not made.`,
		};
	}
	const found = matches(list, commit.message, takes);
	return found.length === 0
		? undefined
		: { refusal: refusal(dir, bound, found, commit.stages) };
}
