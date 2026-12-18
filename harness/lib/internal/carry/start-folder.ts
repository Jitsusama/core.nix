/**
 * Whether a session's own carry would bring the checkout it was
 * started in, read where that checkout stands.
 *
 * A session a person starts in a plain git checkout holds that folder
 * on no record of the work tool's, so its carry took nothing of it
 * and the session arrived in its hypha's scratch, its branch, the
 * commits no remote has and its changes left behind. The carry now
 * takes such a checkout by its folder (start-taken.ts), through the
 * bundle and the patch a tree goes by, and this is what judges one:
 * for the carry itself, before anything is staged, and for
 * `pi-carry brings` (brings.ts), which whatever moves idle sessions
 * off a machine asks before it orders a carry.
 *
 * The checkout judged is the one the folder lies in: its top, at the
 * folder or above it and below home. It is judged one of six ways.
 * It is `brought` where it holds work of its own and the carry takes
 * it whole: a commit no remote has, a change, or a file never added,
 * on a branch, with an origin to clone from where it arrives. It is
 * `clean` where it holds none of those, so the session goes without
 * it and leaves nothing behind: a clone of it for every session moved
 * would be a tree on the other machine that nothing lets go. It is
 * `apart` where no carry takes it by its folder and the session goes
 * as it always did: in no checkout, the home folder, a folder a
 * room's shared trees are reached through or in the work tool's
 * trees, each of which goes by a road of its own or is the
 * person's; a folder outside home, which on a room is a checkout
 * every session there shares; a worktree linked to a
 * checkout elsewhere, or a submodule, which is a part of another's
 * checkout and where sessions a hypha's own tree was cut for are
 * started, who leave today and must still; one on no branch, as the
 * tree road passes such a tree over and says so; and any on a machine
 * whose work tool cuts its trees outside home, since a tree is named
 * to another machine from home. It is `fenced` where it is a checkout
 * of its own whose git folder the fence doesn't keep read-only, as
 * below: nothing more is read of it here. It is `refused` where it is a
 * checkout the carry would bring only in part, which keeps the
 * session where it is: a rebase, merge, cherry-pick, revert or bisect
 * half done, a repository inside it holding commits or changes of its
 * own or settings a fenced command can write, another repository
 * lying in it unadded, no origin, or more than the share carries in
 * one file. And it is `unread` where git couldn't say.
 *
 * The carry that follows a `brought` runs git in the checkout outside
 * every fence, as the person, and reads its files' contents as it
 * takes its changes: a filter or a monitor its own settings name is a
 * program that git starts. The fence keeps those settings read-only
 * only for a repository in the folders under home it guards (`src`
 * and those the person names), so only such a checkout is read and
 * taken so. In one anywhere else, a clone in a hypha's scratch among
 * them, a fenced command could have chosen a program for the carry
 * to run, so no git of this process is started in it: it is `fenced`,
 * and its session's carry reads and takes it by a pi-carry run
 * inside that session's fence (start-fenced.ts), which reads it with
 * {@link checkoutRead} as it is read here. A repository inside the
 * checkout that the index names is entered by the git that takes
 * the changes
 * whatever it is told, so one whose git folder lies in the work tree,
 * where a fenced command writes, refuses the checkout; a submodule as
 * git makes one keeps its git folder in the checkout's own.
 *
 * The worktrees linked to a checkout are counted and never read. They
 * are other folders, each carried by whichever session's record holds
 * it, and a checkout may have dozens, each with changes: read, one
 * question would take minutes, and refused for them, a session started
 * in such a checkout would never leave. One lying inside the checkout
 * and never added is named, so the patch of its changes leaves it out.
 *
 * Told when the session asked for began, a file never added counts
 * only where it was made or changed since (older-files.ts): an older
 * one is the person's, named for the patch to leave out, and set
 * against nothing the share carries, unless the commit checked out
 * holds it, as it does one the session moved. Whoever asks of a folder and no
 * session is told no start, and every such file counts.
 *
 * The program that asks runs for each idle session again and again.
 * So the read writes nothing and is bounded: git is told to ask no
 * filesystem monitor, to look for hooks nowhere, to take no lock and
 * to fetch nothing, the repository is named whole so git looks for
 * none above it, each git has a time and so has the read as a whole.
 * In a repository inside the checkout only what reads no file's
 * contents is asked, since its settings aren't the fence's to keep;
 * so a file changed in one and not staged isn't seen, and that change
 * stays in the checkout on the machine it left, which no carry
 * removes. And the sizes are a reading before the fact: the objects
 * no remote has as they lie on disk, and the files never added, set
 * against what the share carries; the carry's own bundle and patch
 * are measured again as they are made, and refuse the same way.
 */

import {
	lstatSync,
	readdirSync,
	readFileSync,
	realpathSync,
	statSync,
} from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import {
	EXIT_TIMED_OUT,
	type Exec,
	type ExecResult,
	spawnExec,
} from "../../core/exec/index.ts";
import { plainQuotes } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { guardsGitFolder } from "../fence/fence.ts";
import { isGone } from "../files/errno.ts";
import { roomTreesLink } from "./arrival-place.ts";
import type { Kept, ReadsCredentials } from "./credential-files.ts";
import { HELPER_ORIGIN, helperIn } from "./handover.ts";
import { SHARE_TAKES, sized } from "./log-copy.ts";
import { messageOf } from "./message.ts";
import { lying, type Went } from "./never-added.ts";
import {
	type Began,
	byAge,
	lostAgain,
	named,
	OLDER_MOST,
	type Older,
} from "./older-files.ts";
import { sparseOf } from "./sparse.ts";
import { type Left, leftClean } from "./start-left.ts";

/** How long one git may take to read a start folder. */
const START_READ_MS = 10_000;

/** How long the whole read of a start folder may take. */
const START_READ_WHOLE_MS = 60_000;

/** How many repositories inside a start folder are read; one with more is refused. */
const SUBMODULES_READ = 20;

/** The folders a start folder is judged against. */
export interface StartPlaces {
	readonly home: string;
	/** The folder the work tool cuts its trees in. */
	readonly trees: string;
	/** The largest file the share takes; `SHARE_TAKES` unless a test names one. */
	readonly largest?: number;
	/** When the session asked for began; left out where a folder is asked of and no session. */
	readonly began?: Began;
	/** Reads each file never added that would go for a credential (credential-files.ts); left out where no carry is made, and on a room. */
	readonly reads?: ReadsCredentials;
	/** Told each file never added that goes, with its bytes. */
	readonly went?: (files: readonly Went[]) => void;
}

/** What a session's own carry would do with the folder it was started in. */
export type StartFolder =
	| {
			readonly kind: "brought";
			/** The checkout's top, as the disk has it. */
			readonly folder: string;
			/** How many worktrees are linked to it, which stay unread. */
			readonly linked: number;
			/** Those lying inside it and never added, as git names each from its top: its patch leaves them out. */
			readonly inside: readonly string[];
			/** How many files in it were never added, which go in its patch. */
			readonly added: number;
			/** Those never added that stay for their age; absent where none does. */
			readonly older?: Older;
			/** Those that would go and stay as read for a credential, or unread; absent where none does. */
			readonly kept?: Kept;
	  }
	| {
			/**
			 * A checkout of its own whose git settings a fenced command
			 * can write, so no git is started in it here: only a read
			 * made inside its session's fence says more.
			 */
			readonly kind: "fenced";
			/** The checkout's top, as the disk has it. */
			readonly folder: string;
	  }
	| {
			/**
			 * `clean`: a checkout holding nothing of its own, so the
			 * session goes without it and leaves nothing behind. `apart`:
			 * no carry takes it by its folder, and the session goes as it
			 * did. `refused`: a checkout the carry can't bring whole,
			 * which keeps the session here. `unread`: git couldn't say.
			 */
			readonly kind: "clean" | "apart" | "refused" | "unread";
			readonly why: string;
			/**
			 * Of a `clean` checkout holding files never added that stay,
			 * for their age or as read for a credential: its top and
			 * those files, for its session to be told of.
			 */
			readonly left?: Left;
	  };

/**
 * What is said, after what stays of a checkout, of the `linked`
 * worktrees linked to it; nothing where it has none.
 */
export function linkedSaid(linked: number): string {
	return linked === 0
		? ""
		: `, and so ${linked === 1 ? "does" : "do"} the ${count(linked, "worktree")} linked to it, which no carry of it reads or takes`;
}

/** What is said, after a checkout's changes, of the `added` files in it never added; nothing where it has none. */
export function addedSaid(added: number): string {
	return added === 0 ? "" : `, ${count(added, "file")} never added among them,`;
}

/** Git as a start folder's read runs it: bounded, taking no lock, fetching nothing. */
export function startReads(): Exec {
	return spawnExec({
		timeoutMs: START_READ_MS,
		env: { GIT_OPTIONAL_LOCKS: "0", GIT_NO_LAZY_FETCH: "1" },
	});
}

/** A read git couldn't answer, with why. */
class Unread extends Error {}

/** A checkout the carry can't bring whole, with why. */
class Refused extends Error {}

/** Whether `path` is `folder` or lies beneath it. */
function within(path: string, folder: string): boolean {
	const inside = relative(folder, path);
	return !(
		inside === ".." ||
		inside.startsWith(`..${sep}`) ||
		isAbsolute(inside)
	);
}

/** The folder `path` leads to, or nothing where none stands there. */
function leadsTo(path: string): string | undefined {
	try {
		return realpathSync(path);
	} catch {
		// Gone or out of reach: it leads nowhere that can be told.
		return undefined;
	}
}

/**
 * Why no carry takes `real` by its folder for where it lies, or
 * nothing where it lies in none of the places that go another way.
 */
function liesApart(real: string, places: StartPlaces): string | undefined {
	const home = leadsTo(places.home);
	if (home !== undefined && within(home, real)) {
		return "It is the home folder, or holds it, whose files are the person's own and no carry's to take.";
	}
	// A room's trees are reached from home through a link, and the
	// folder its first part names holds the checkouts they are cut
	// from, as the carry's own roots have it (`checkoutRoots`).
	const [first, ...rest] = roomTreesLink() ?? [];
	const through =
		first === undefined
			? []
			: [join(places.home, first), join(places.home, first, ...rest)];
	for (const reached of through) {
		const root = leadsTo(reached);
		if (root !== undefined && within(real, root)) {
			return "It lies in the folder a room's shared trees are reached through, where a carry takes a tree by the work tool's record of it and never by a session's folder.";
		}
	}
	const trees = leadsTo(places.trees);
	if (trees !== undefined && within(real, trees)) {
		return "It lies in the work tool's trees, where a carry takes a tree by the record of it and never by a session's folder.";
	}
	if (home !== undefined && !within(real, home)) {
		return "It lies outside the home folder, where a machine keeps what its sessions share, and no one session's carry takes that by its folder.";
	}
	if (!within(places.trees, places.home)) {
		return "The work tool cuts its trees outside the home folder here, and a tree is named to another machine from home, so there is no place to name for it.";
	}
	return undefined;
}

/** What git leaves in its folder while each of these is half done. */
const HALF_DONE: readonly (readonly [file: string, what: string])[] = [
	["rebase-merge", "a rebase"],
	["rebase-apply", "a rebase"],
	["MERGE_HEAD", "a merge"],
	["CHERRY_PICK_HEAD", "a cherry-pick"],
	["REVERT_HEAD", "a revert"],
	["BISECT_LOG", "a bisect"],
];

/** Whether something stands at `path`; a path that can't be looked at counts as standing. */
function stands(path: string): boolean {
	try {
		lstatSync(path);
		return true;
	} catch (error) {
		return !isGone(error);
	}
}

/**
 * The top of the checkout `real` lies in: the nearest folder holding a
 * `.git`, at `real` or above it and below `home`; nothing where there
 * is none. With no `home` to stop at, only `real` itself is looked at.
 */
function topOf(real: string, home: string | undefined): string | undefined {
	let at = real;
	for (;;) {
		if (stands(join(at, ".git"))) return at;
		const up = dirname(at);
		if (up === at || home === undefined || up === home || !within(up, home)) {
			return undefined;
		}
		at = up;
	}
}

/** Git in one repository: what it said, or nothing where it quietly said no. */
type Asks = (...words: string[]) => Promise<string | undefined>;

/**
 * Git reading the repository whose folder is `dotGit` and whose files
 * lie in `tree`, as the note above says a read runs, until `until`.
 * It answers what git said; nothing where git ended 1 and said
 * nothing, as it does for a setting that isn't set, a name that isn't
 * there and a comparison that found a difference; and throws `Unread`
 * otherwise, saying which git, with `where` for a repository inside
 * the checkout, and none of git's words.
 */
function asking(
	exec: Exec,
	dotGit: string,
	tree: string,
	until: number,
	where = "",
): Asks {
	return async (...words) => {
		const asked = `git ${words[0] ?? ""}${where}`;
		if (Date.now() > until) {
			throw new Unread(
				`Reading it took longer than ${START_READ_WHOLE_MS / 1000} seconds in all, before ${asked}.`,
			);
		}
		const ran = await exec("git", [
			"--no-pager",
			"--no-optional-locks",
			"-c",
			"core.fsmonitor=false",
			"-c",
			"core.hooksPath=/dev/null",
			`--git-dir=${dotGit}`,
			`--work-tree=${tree}`,
			...words,
		]);
		if (ran.code === 0) return ran.stdout;
		if (ran.code === 1 && ran.stderr.trim() === "") return undefined;
		throw new Unread(whyUnread(ran, asked));
	};
}

/** How git ended a read it couldn't answer: how, and none of its words. */
function whyUnread(ran: ExecResult, asked: string): string {
	return ran.code === EXIT_TIMED_OUT
		? `Git took longer than ${START_READ_MS / 1000} seconds reading it (${asked}).`
		: `Git ended ${ran.code} reading it (${asked}); what it said isn't passed on.`;
}

/** The number git answered `asked` with; `Unread` where it gave none. */
function numberSaid(said: string | undefined, asked: string): number {
	const text = (said ?? "").trim();
	const number = text === "" ? Number.NaN : Number(text);
	if (!Number.isFinite(number)) {
		throw new Unread(`Git gave no number for ${asked}.`);
	}
	return number;
}

/** The names git listed, one ending each with a zero byte. */
function namesOf(listed: string | undefined): string[] {
	return (listed ?? "").split("\0").filter((name) => name !== "");
}

/**
 * Where each repository the index of `asks`'s checkout names inside
 * it lies. The index is asked, and not `.gitmodules`, which is a file
 * in the work tree that names only what it is written to name.
 */
async function gitlinksOf(asks: Asks): Promise<string[]> {
	const listed = await asks("ls-files", "--stage", "-z");
	return namesOf(listed).flatMap((entry) => {
		// Each is its mode, its object and its stage, a tab, and its path.
		const tab = entry.indexOf("\t");
		return entry.startsWith("160000 ") && tab > 0 ? [entry.slice(tab + 1)] : [];
	});
}

/**
 * The folder the file at `gitFile` names as a repository's git folder
 * (`gitdir: …`), as the disk has it; nothing where it is no such
 * file, or names none that stands.
 */
function ledTo(gitFile: string): string | undefined {
	try {
		const file = lstatSync(gitFile);
		// One line and a path: more is no file git wrote.
		if (!file.isFile() || file.size > 8192) return undefined;
		const led = /^gitdir: (.+)$/m.exec(readFileSync(gitFile, "utf8"))?.[1];
		if (led === undefined) return undefined;
		return realpathSync(resolve(dirname(gitFile), led.trim()));
	} catch {
		// Gone, a folder, or out of reach: it leads nowhere that can be told.
		return undefined;
	}
}

/**
 * Throws `Refused` where a repository the index of the checkout at
 * `real` names inside it holds what no carry takes: a git folder of
 * its own outside the checkout's, whose settings a fenced command can
 * write and the carry's git would read; a commit no remote has; a
 * change staged; or a file never added. One never checked out holds
 * nothing. A repository inside one of those isn't read.
 */
async function submodulesWhole(
	exec: Exec,
	asks: Asks,
	real: string,
	dotGit: string,
	until: number,
): Promise<void> {
	const paths = await gitlinksOf(asks);
	if (paths.length > SUBMODULES_READ) {
		throw new Refused(
			`It has ${paths.length} submodules, more than the ${SUBMODULES_READ} a carry reads, so what they hold can't be told.`,
		);
	}
	for (const path of paths) {
		const sub = join(real, path);
		const shown = named(path);
		if (!within(sub, real) || sub === real) {
			throw new Refused(
				`Its submodule ${shown} is named outside it, so what it holds can't be told.`,
			);
		}
		if (!stands(join(sub, ".git"))) continue;
		const led = ledTo(join(sub, ".git"));
		if (led === undefined || !within(led, dotGit)) {
			throw new Refused(
				`It holds a repository of its own at ${shown} whose git folder lies outside the checkout's own, where a sandboxed command can write its settings, and the git that takes a checkout's changes enters each one its index names: take it out of the index, or make it a submodule as git makes one, first.`,
			);
		}
		const inner = asking(
			exec,
			join(sub, ".git"),
			sub,
			until,
			` in its submodule ${shown}`,
		);
		// Its branches and where it stands: a tag or a stash no remote
		// branch reaches is nothing a push from there would cure.
		const ahead = numberSaid(
			await inner(
				"rev-list",
				"--count",
				"HEAD",
				"--branches",
				"--not",
				"--remotes",
			),
			`the commits of ${shown} no remote has`,
		);
		if (ahead > 0) {
			throw new Refused(
				`Its submodule ${shown} holds ${count(ahead, "commit")} no remote has, which no carry takes: push ${ahead === 1 ? "it" : "them"} from there first.`,
			);
		}
		const staged = await inner(
			"diff-index",
			"--cached",
			"--quiet",
			"--ignore-submodules=all",
			"HEAD",
		);
		const others = await inner(
			"ls-files",
			"--others",
			"--exclude-standard",
			"--directory",
			"--no-empty-directory",
			"-z",
		);
		if (staged === undefined || namesOf(others).length > 0) {
			throw new Refused(
				`Its submodule ${shown} holds a change staged or a file never added, which no carry takes: commit and push it from there, or take it out, first.`,
			);
		}
	}
}

/** What a checkout holds of its own that isn't committed and pushed. */
interface Held {
	/** Whether a commit no remote has, or a file never added, is among it. */
	readonly any: boolean;
	/** How many files in it were never added and go. */
	readonly added: number;
	/** The worktrees linked to it lying inside it and never added. */
	readonly inside: readonly string[];
	/** The files never added that stay for their age; absent where none does. */
	readonly older?: Older;
	/** Those that would go and stay as `reads` says; absent where none does. */
	readonly kept?: Kept;
}

/**
 * What the checkout at `real` holds that no remote has and no commit
 * holds, by what can be told before a bundle or a patch is made.
 * Throws `Refused` where that is more than the share carries in one
 * file, `largest`, or where it holds another repository never added,
 * which a patch names and can't carry. A worktree linked to this very
 * checkout that lies inside it is no such repository: it stays, as
 * every linked worktree does, and is named for the patch to leave out.
 * So is a file never added that is older than `began`, which counts
 * toward nothing; more of those than a patch leaves out by name
 * refuses it. And so is one that would go and that `places.reads`
 * keeps back.
 */
async function heldWithin(
	asks: Asks,
	real: string,
	dotGit: string,
	largest: number,
	places: Pick<StartPlaces, "began" | "reads" | "went">,
): Promise<Held> {
	const { began } = places;
	const ahead = numberSaid(
		await asks(
			"rev-list",
			"--objects",
			"--disk-usage",
			"HEAD",
			"--not",
			"--remotes",
		),
		"the size of its commits no remote has",
	);
	if (ahead > largest) {
		throw new Refused(
			`Its commits no remote has take ${sized(ahead)} here, over the ${sized(largest)} the share carries in one file: push them first.`,
		);
	}
	const others = namesOf(
		await asks("ls-files", "--others", "--exclude-standard", "-z"),
	);
	// Git names a repository lying in it as a folder, and never looks inside.
	const folders = others.filter((name) => name.endsWith("/"));
	const linked = join(dotGit, "worktrees");
	const inside = folders.filter((name) => {
		const led = ledTo(join(real, name, ".git"));
		return led !== undefined && led !== linked && within(led, linked);
	});
	const nested = folders.find((name) => !inside.includes(name));
	if (nested !== undefined) {
		throw new Refused(
			`It holds another repository, ${named(nested)}, never added and not ignored, which a patch names and can't carry: have git ignore it, or move it out, first.`,
		);
	}
	const weighed = byAge(
		real,
		others.filter((name) => !name.endsWith("/")),
		began,
	);
	const [unnamed] = weighed.unnamed;
	if (unnamed !== undefined) {
		throw new Refused(
			`It holds a file never added whose name is no text, read here as "${plainQuotes(named(unnamed))}", which a carry can neither weigh against its session's start nor leave out by name: name it anew, or move it out, first.`,
		);
	}
	if (weighed.older.length > OLDER_MOST) {
		throw new Refused(
			`It holds ${count(weighed.older.length, "file")} never added that ${began === "unknown" ? "can't be weighed, since nothing says when its session began" : "lay there before its session began"}, more than the ${OLDER_MOST} a carry leaves out by name: have git ignore them, or move them out, first.`,
		);
	}
	const back = await lostAgain(asks, real, weighed.older, largest);
	// As each lies before it is read, which its patch holds it to.
	const lay = lying(real, [...weighed.going, ...back]);
	const kept = await places.reads?.(real, weighed.going);
	const stays = new Set(kept?.names);
	const went = lay.filter((one) => !stays.has(one.name));
	const files = went.map((one) => one.name);
	const older = weighed.older.filter((name) => !back.has(name));
	if (older.length + stays.size > OLDER_MOST) {
		throw new Refused(
			`It holds ${count(older.length + stays.size, "file")} never added that stay, for their age, as read for a credential or as unread for one${kept?.why === undefined ? "" : ` (${kept.why})`}, more than the ${OLDER_MOST} a carry leaves out by name: have git ignore them, or move them out, first.`,
		);
	}
	const added = went.reduce((sum, one) => sum + one.bytes, 0);
	if (added > largest) {
		throw new Refused(
			`Its files never added take ${sized(added)}, over the ${sized(largest)} the share carries in one file: have git ignore what needn't go, or move it out, first.`,
		);
	}
	places.went?.(went);
	return {
		any: ahead > 0 || files.length > 0,
		added: files.length,
		inside,
		...(older.length === 0 || began === undefined
			? {}
			: { older: { count: older.length, names: older, since: began } }),
		...(kept === undefined ? {} : { kept }),
	};
}

/** How many worktrees git keeps linked to the repository whose folder is `dotGit`, by its folder's listing: no git is asked. */
export function linkedTo(dotGit: string): number {
	try {
		return readdirSync(join(dotGit, "worktrees"), {
			withFileTypes: true,
		}).filter((entry) => entry.isDirectory()).length;
	} catch {
		// None was ever linked, or they can't be listed: none is said.
		return 0;
	}
}

/** The checkout at `real`, read by git: brought, clean, or thrown as why not. */
async function gitRead(
	exec: Exec,
	real: string,
	dotGit: string,
	largest: number,
	places: Pick<StartPlaces, "began" | "reads" | "went">,
): Promise<StartFolder> {
	const until = Date.now() + START_READ_WHOLE_MS;
	const asks = asking(exec, dotGit, real, until);
	if ((await asks("symbolic-ref", "-q", "--short", "HEAD")) === undefined) {
		return {
			kind: "apart",
			why: "It is on no branch, so no carry takes it by its folder: its commits would have nowhere to go. Put it on a branch first.",
		};
	}
	if (
		(await asks("rev-parse", "-q", "--verify", "HEAD^{commit}")) === undefined
	) {
		throw new Refused(
			"It has no commit yet, so there is no branch of it to carry.",
		);
	}
	if (((await asks("config", "--get", "core.worktree")) ?? "").trim() !== "") {
		throw new Refused(
			"Its settings name another folder as its work tree (core.worktree), so git would read that folder's files as its own: unset that setting first.",
		);
	}
	const origin = (await asks("config", "--get", "remote.origin.url")) ?? "";
	if (origin.trim() === "") {
		throw new Refused(
			"It has no origin, so the other machine has nowhere to clone it from.",
		);
	}
	if (helperIn({ origin: origin.trim() }) !== undefined) {
		throw new Refused(HELPER_ORIGIN);
	}
	const sparse = await sparseOf(async (...words) =>
		(await asks(...words))?.trim(),
	);
	if (sparse !== undefined && "why" in sparse) throw new Refused(sparse.why);
	await submodulesWhole(exec, asks, real, dotGit, until);
	// The read for a credential has a clock of its own, and spends
	// none of git's: what it took is given back to what follows it.
	let took = 0;
	const reads: ReadsCredentials | undefined =
		places.reads &&
		(async (top, names) => {
			const from = Date.now();
			const kept = await places.reads?.(top, names);
			took = Date.now() - from;
			return kept;
		});
	const held = await heldWithin(asks, real, dotGit, largest, {
		...places,
		...(reads === undefined ? {} : { reads }),
	});
	// Staged or not; a repository inside is asked only where it stands,
	// so no git is started in one.
	const changed =
		(await asking(exec, dotGit, real, until + took)(
			"diff-index",
			"--quiet",
			"--ignore-submodules=dirty",
			"HEAD",
		)) === undefined;
	if (!held.any && !changed) {
		return {
			kind: "clean",
			...(leftClean(real, held.older, held.kept) ?? {
				why: "It holds nothing of its own: a remote has every commit of its branch, and no file in it is changed or new.",
			}),
		};
	}
	return {
		kind: "brought",
		folder: real,
		linked: linkedTo(dotGit),
		inside: held.inside,
		added: held.added,
		...(held.older === undefined ? {} : { older: held.older }),
		...(held.kept === undefined ? {} : { kept: held.kept }),
	};
}

/** `thrown` by a read, as what it says of the checkout: refused or unread, with why. */
function thrownAs(thrown: unknown): StartFolder {
	if (thrown instanceof Refused) {
		return { kind: "refused", why: thrown.message };
	}
	if (thrown instanceof Unread) return { kind: "unread", why: thrown.message };
	return { kind: "unread", why: `It couldn't be read: ${messageOf(thrown)}` };
}

/** Throws `Refused` where something is half done in the repository whose folder is `dotGit`. */
function noneHalfDone(dotGit: string): void {
	const half = HALF_DONE.find(([file]) => stands(join(dotGit, file)));
	if (half !== undefined) {
		throw new Refused(
			`It can't go while ${half[1]} is half done in it, which no bundle or patch carries: finish it or abort it first.`,
		);
	}
}

/**
 * What a carry would do with the checkout of its own whose top is
 * `top`, read through `exec` as the note above says and wherever it
 * lies: for whoever has judged where it lies, which is this file's
 * own read of a checkout the fence keeps and the read of any other
 * made inside a session's fence (fenced-forms.ts). Told when the
 * session asked for began, in `places`, it weighs each file never
 * added against it. It never throws.
 */
export async function checkoutRead(
	exec: Exec,
	top: string,
	largest: number = SHARE_TAKES,
	places: Pick<StartPlaces, "began" | "reads" | "went"> = {},
): Promise<StartFolder> {
	try {
		const dotGit = join(top, ".git");
		if (!lstatSync(dotGit).isDirectory()) {
			return { kind: "apart", why: "It is no checkout of its own." };
		}
		noneHalfDone(dotGit);
		return await gitRead(exec, top, dotGit, largest, places);
	} catch (error) {
		return thrownAs(error);
	}
}

/**
 * What a session's own carry would do with the checkout `folder`, the
 * folder it was started in, lies in, read through `exec` as the note
 * above says. It never throws: what can't be read is `unread`, with
 * why.
 */
export async function startFolderRead(
	exec: Exec,
	folder: string,
	places: StartPlaces,
): Promise<StartFolder> {
	const real = leadsTo(folder);
	const apart = (why: string): StartFolder => ({ kind: "apart", why });
	if (real === undefined) return apart("Nothing stands there.");
	try {
		if (!statSync(real).isDirectory()) return apart("It is no folder.");
		const lies = liesApart(real, places);
		if (lies !== undefined) return apart(lies);
		const home = leadsTo(places.home);
		const top = topOf(real, home);
		if (top === undefined) {
			return apart(
				"It lies in no git checkout, so there is no branch of it for a carry to take.",
			);
		}
		const dotGit = join(top, ".git");
		if (within(real, dotGit)) {
			return apart("It lies in a checkout's own git folder, where no work is.");
		}
		if (!lstatSync(dotGit).isDirectory()) {
			// Sessions started in a tree cut for a hypha stand in one,
			// and leave today: refused, each would be kept.
			return apart(
				"It is a worktree linked to a checkout elsewhere, or a submodule, on no record of the work tool's: a carry takes a checkout of its own by its folder, and never a part of another's.",
			);
		}
		if (!guardsGitFolder(dotGit, home ?? places.home)) {
			// Told here, with no git, so that whoever asks before a carry
			// is ordered hears of it without a session's fence to read in.
			noneHalfDone(dotGit);
			return { kind: "fenced", folder: top };
		}
		return await checkoutRead(exec, top, places.largest, places);
	} catch (error) {
		return thrownAs(error);
	}
}
