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
 * A checkout is judged one of four ways. It is `brought` where the
 * carry takes it whole: a checkout of its own, on a branch, with an
 * origin to clone from where it arrives. It is `apart` where no carry
 * takes it by its folder and the session goes as it always did: no
 * checkout's top, the home folder, a folder a room's shared trees
 * are reached through, in a hypha's scratch or in the work tool's
 * trees, each of which goes by
 * a road of its own or is the person's; a folder outside home, which
 * on a room is a checkout every session there shares, so each that
 * left would take a clone of it; a worktree linked to a checkout
 * elsewhere, or a submodule, which is a part of another's checkout
 * and where sessions a hypha's own tree was cut for are started, who
 * leave today and must still; one on no branch, as the tree road
 * passes such a tree over and says so; and any on a machine whose
 * work tool cuts its trees outside home, since a tree is named to
 * another machine from home. It is `refused` where it is a checkout
 * the carry would bring only in part, which keeps the session where
 * it is: a rebase, merge, cherry-pick, revert or bisect half done, a
 * submodule holding commits or changes of its own, another
 * repository lying in it unadded, no origin, or more than the share
 * carries in one file. And it is `unread` where git couldn't say.
 *
 * The worktrees linked to a checkout are counted and never read. They
 * are other folders, each carried by whichever session's record holds
 * it, and a checkout may have dozens, each with changes: read, one
 * question would take minutes, and refused for them, a session started
 * in such a checkout would never leave.
 *
 * The program that asks runs outside every fence, as the person, for
 * each idle session again and again, on folders a fenced command may
 * have written settings in. So the read starts no program the
 * checkout's own settings name and writes nothing: git is told to ask
 * no filesystem monitor, to look for hooks nowhere, to take no lock
 * and to fetch nothing, the repository is named whole so git looks
 * for none above it, and only what reads no file's contents is asked
 * (a branch, a commit, a setting, the objects no remote has, the
 * names of files never added), since a filter runs where contents are
 * read. What that costs: a file changed in a submodule and not staged
 * isn't seen, so a checkout holding one is judged brought, and that
 * change stays in the checkout on the machine it left, which no carry
 * removes. And the sizes are a reading before the fact: the objects
 * no remote has as they lie on disk, and the files never added, set
 * against what the share carries; the carry's own bundle and patch
 * are measured again as they are made, and refuse the same way.
 */

import { lstatSync, readdirSync, realpathSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, sep } from "node:path";
import {
	EXIT_TIMED_OUT,
	type Exec,
	type ExecResult,
	spawnExec,
} from "../../core/exec/index.ts";
import { codesShown } from "../../mesh/one-line.ts";
import { count } from "../../ui/count.ts";
import { isGone } from "../files/errno.ts";
import { ROOM_TREES_LINK } from "./arrival-place.ts";
import { SHARE_TAKES, sized } from "./log-copy.ts";
import { messageOf } from "./message.ts";
import { sparseOf } from "./sparse.ts";

/** How long one git may take to read a start folder. */
const START_READ_MS = 10_000;

/** How many submodules of a start folder are read; one with more is refused. */
const SUBMODULES_READ = 20;

/** The folders a start folder is judged against. */
export interface StartPlaces {
	readonly home: string;
	/** The folder the work tool cuts its trees in. */
	readonly trees: string;
	/** The folder every hypha's scratch lies in. */
	readonly scratches: string;
	/** The largest file the share takes; `SHARE_TAKES` unless a test names one. */
	readonly largest?: number;
}

/** What a session's own carry would do with the folder it was started in. */
export type StartFolder =
	| {
			readonly kind: "brought";
			/** The checkout, as the disk has it. */
			readonly folder: string;
			/** How many worktrees are linked to it, which stay unread. */
			readonly linked: number;
	  }
	| {
			/**
			 * `apart`: no carry takes it by its folder, and the session
			 * goes as it did. `refused`: a checkout the carry can't bring
			 * whole, which keeps the session here. `unread`: git couldn't
			 * say.
			 */
			readonly kind: "apart" | "refused" | "unread";
			readonly why: string;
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
	// folder that link lies in holds the checkouts they are cut from.
	const link = join(places.home, ...ROOM_TREES_LINK);
	for (const world of [dirname(link), link]) {
		const root = leadsTo(world);
		if (root !== undefined && within(real, root)) {
			return "It lies in the folder a room's shared trees are reached through, where a carry takes a tree by the work tool's record of it and never by a session's folder.";
		}
	}
	const scratches = leadsTo(places.scratches);
	if (scratches !== undefined && within(real, scratches)) {
		return "It lies in a hypha's scratch folder, which goes by that scratch's archive and not by a session's folder.";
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

/** How git ended a read it couldn't answer: how, and none of its words. */
function whyUnread(ran: ExecResult): string {
	return ran.code === EXIT_TIMED_OUT
		? `Git took longer than ${START_READ_MS / 1000} seconds reading it.`
		: `Git ended ${ran.code} reading it; what it said isn't passed on.`;
}

/** Git in one repository: what it said, or nothing where it quietly said no. */
type Asks = (...words: string[]) => Promise<string | undefined>;

/**
 * Git reading the repository whose folder is `dotGit` and whose files
 * lie in `tree`, as the note above says a read runs. It answers what
 * git said; nothing where git ended 1 and said nothing, as it does
 * for a setting that isn't set, a name that isn't there and a
 * comparison that found a difference; and throws `Unread` otherwise.
 */
function asking(exec: Exec, dotGit: string, tree: string): Asks {
	return async (...words) => {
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
		throw new Unread(whyUnread(ran));
	};
}

/** The names git listed, one ending each with a zero byte. */
function namesOf(listed: string | undefined): string[] {
	return (listed ?? "").split("\0").filter((name) => name !== "");
}

/** Where each submodule `asks`'s `.gitmodules` in `real` names lies, within it. */
async function submodulesOf(asks: Asks, real: string): Promise<string[]> {
	const file = join(real, ".gitmodules");
	if (!stands(file)) return [];
	const listed = await asks(
		"config",
		"--file",
		file,
		"-z",
		"--get-regexp",
		"^submodule\\..*\\.path$",
	);
	// Each is its key, a line break, and what it is set to.
	return namesOf(listed).map((one) => one.slice(one.indexOf("\n") + 1));
}

/**
 * Throws `Refused` where a submodule of the checkout at `real` holds
 * what no carry takes: a commit no remote has under any name, a
 * change staged, or a file never added. One never checked out holds
 * nothing. A submodule's own submodules aren't read.
 */
async function submodulesWhole(
	exec: Exec,
	asks: Asks,
	real: string,
): Promise<void> {
	const paths = await submodulesOf(asks, real);
	if (paths.length > SUBMODULES_READ) {
		throw new Refused(
			`It has ${paths.length} submodules, more than the ${SUBMODULES_READ} a carry reads, so what they hold can't be told.`,
		);
	}
	for (const path of paths) {
		const sub = join(real, path);
		const shown = codesShown(path);
		if (!within(sub, real) || sub === real) {
			throw new Refused(
				`Its submodule ${shown} is named outside it, so what it holds can't be told.`,
			);
		}
		if (!stands(join(sub, ".git"))) continue;
		const inner = asking(exec, join(sub, ".git"), sub);
		const ahead = Number(
			await inner("rev-list", "--count", "--all", "--not", "--remotes"),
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

/**
 * Throws `Refused` where the checkout at `real` holds more than the
 * share carries in one file, `largest`, by what can be told before a
 * bundle or a patch is made, or holds another repository never added,
 * which a patch names and can't carry.
 */
async function withinTheShare(
	asks: Asks,
	real: string,
	largest: number,
): Promise<void> {
	const ahead = Number(
		await asks(
			"rev-list",
			"--objects",
			"--disk-usage",
			"HEAD",
			"--not",
			"--remotes",
		),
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
	const nested = others.find((name) => name.endsWith("/"));
	if (nested !== undefined) {
		throw new Refused(
			`It holds another repository, ${codesShown(nested)}, never added and not ignored, which a patch names and can't carry: have git ignore it, or move it out, first.`,
		);
	}
	let added = 0;
	for (const name of others) {
		try {
			added += lstatSync(join(real, name)).size;
		} catch {
			// Gone since it was listed: it adds nothing.
		}
	}
	if (added > largest) {
		throw new Refused(
			`Its files never added take ${sized(added)}, over the ${sized(largest)} the share carries in one file: have git ignore what needn't go, or move it out, first.`,
		);
	}
}

/** How many worktrees git keeps linked to the repository whose folder is `dotGit`. */
function linkedTo(dotGit: string): number {
	try {
		return readdirSync(join(dotGit, "worktrees"), {
			withFileTypes: true,
		}).filter((entry) => entry.isDirectory()).length;
	} catch {
		// None was ever linked, or they can't be listed: none is said.
		return 0;
	}
}

/** The checkout at `real`, read by git: brought, or thrown as why not. */
async function checkoutRead(
	exec: Exec,
	real: string,
	dotGit: string,
	largest: number,
): Promise<StartFolder> {
	const asks = asking(exec, dotGit, real);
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
	if (
		((await asks("config", "--get", "remote.origin.url")) ?? "").trim() === ""
	) {
		throw new Refused(
			"It has no origin, so the other machine has nowhere to clone it from.",
		);
	}
	const sparse = await sparseOf(async (...words) =>
		(await asks(...words))?.trim(),
	);
	if (sparse !== undefined && "why" in sparse) throw new Refused(sparse.why);
	await submodulesWhole(exec, asks, real);
	await withinTheShare(asks, real, largest);
	return { kind: "brought", folder: real, linked: linkedTo(dotGit) };
}

/**
 * What a session's own carry would do with `folder`, the folder it was
 * started in, read through `exec` as the note above says. It never
 * throws: what can't be read is `unread`, with why.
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
		const dotGit = join(real, ".git");
		if (!stands(dotGit)) {
			return apart(
				"It is no git checkout's top, so there is no branch of it for a carry to take.",
			);
		}
		if (!lstatSync(dotGit).isDirectory()) {
			// Sessions started in a tree cut for a hypha stand in one,
			// and leave today: refused, each would be kept.
			return apart(
				"It is a worktree linked to a checkout elsewhere, or a submodule, on no record of the work tool's: a carry takes a checkout of its own by its folder, and never a part of another's.",
			);
		}
		const half = HALF_DONE.find(([file]) => stands(join(dotGit, file)));
		if (half !== undefined) {
			throw new Refused(
				`It can't go while ${half[1]} is half done in it, which no bundle or patch carries: finish it or abort it first.`,
			);
		}
		return await checkoutRead(
			exec,
			real,
			dotGit,
			places.largest ?? SHARE_TAKES,
		);
	} catch (error) {
		if (error instanceof Refused)
			return { kind: "refused", why: error.message };
		if (error instanceof Unread) return { kind: "unread", why: error.message };
		return { kind: "unread", why: `It couldn't be read: ${messageOf(error)}` };
	}
}
