/**
 * The trees a carry brought to a hypha on this machine, and giving
 * one back as the hypha ends.
 *
 * An arrival files each tree it makes in the work tool's records as
 * the carry's own, held by the session that came and no process
 * (../../carry/arrival-holds.ts). No provider is registered for such a
 * record, so no sweep and no release took it, and the hypha's sealing
 * pruned only what the hypha cut here: a carried tree stood on the
 * machine it came to for good, which on a cloud machine is disk
 * nothing gave back.
 *
 * So a hypha's end asks after them, and the machine's sweep after
 * those no end came for (`../../../core/work/carried-swept.ts`),
 * which judges whose a tree is by its own rules and gives it back
 * through {@link givenBack}, a worktree only.
 * At a hypha's end: A tree is the hypha's where a
 * carry's record names one of its sessions, or stands at a folder the
 * hypha lists among its trees: a hypha keeps a session's record only
 * so long, and its list of trees for good. It is taken only where
 * every doubt is settled by this machine's own files and by git:
 *
 * - Every session the record names is the hypha's, or the hypha
 *   lists the folder. A session of another's on a folder the hypha
 *   doesn't list is that one's claim, which this hypha's end doesn't
 *   end.
 * - The record says which folder its arrival made, and that folder
 *   stands there still (../../carry/stands-as.ts). An arrival that
 *   fetched into a folder that stood before says none, and such a
 *   folder may be the person's own.
 * - Git reads a tree of its own there, with nothing uncommitted or
 *   never added, asked for outright since a setting can hide a
 *   never-added file from a status and from git's own look before it
 *   removes a tree, and
 *   no commit its HEAD reaches that no remote-tracking ref does. A
 *   repository of its own is held to the same for every ref under
 *   `refs` (its branches and tags, and what a release or a history
 *   guard kept under `refs/pi-aside/` and `refs/kept-aside`), and to
 *   no stash and no worktree cut from it, since those go with it; a
 *   worktree's branch and stash, and every other ref, stay in the
 *   checkout it was cut from, and it is held to the same for the
 *   refs git keeps for it alone (`refs/worktree/`, `refs/bisect/`,
 *   `refs/rewritten/`).
 * - It holds nothing a status passes by: nothing git is part way
 *   through in its own git folder (a rebase, a merge, a pick, a
 *   revert, a bisect), no files a history guard moved aside there,
 *   no file standing that git is told to pass over, and none git is
 *   told to assume unchanged; nor is it locked against removal.
 *   `git worktree remove`, unforced, took
 *   a tree holding a commit only `refs/worktree/` held and an edit
 *   to a file assumed unchanged (run on git 2.56, 18 December 2026).
 *
 * Git runs what a tree's settings name: a filter, as it compares a
 * file. Where the commands of the session that ends the hypha run
 * inside a fence, that session can write a clone's settings, so its
 * git is run there too, inside that fence, as an arrival's is
 * (../../carry/fenced-run.ts, by `./carried-git.ts`): what the
 * settings name then has what
 * the session's commands had, and no more. What such a run says is a
 * stranger's words, compared and counted and never passed on. A tree
 * whose git the fence won't run, or whose fence can't be started,
 * stands. Where no fence is laid the session wrote its trees by its
 * own hand, and git runs as the person. Another session's fenced
 * command may still have written a tree's settings, so there a tree
 * that could have git run a program as it is read stands as well:
 * one whose own settings name a filter, a monitor, a folder of hooks,
 * a file of more settings or a remote git fetches from as it reads,
 * whose folder of hooks holds a program, whose git folder is a link,
 * or that holds a tree within it, whose settings git would read too.
 * That is asked of the settings from outside the tree, running none
 * of what they name.
 *
 * It goes as what it is: a worktree by `git worktree remove` in its
 * checkout, unforced, and a repository of its own removed whole. Its
 * record is forgotten once its folder is gone. Anything short of that
 * leaves the tree and its record as they were, with why.
 *
 * The machine's sweep asks one thing more (`./carried-kept.ts`): a
 * worktree whose sessions have ended and that holds work its remote
 * lacks would otherwise stand for good, since nobody is left to push
 * it. Its changes nobody committed, its files never added and the
 * commits its HEAD reaches are put aside first as one commit under
 * `refs/pi-aside/` in the repository it was cut from, read back
 * there before the tree is touched. The tree is then looked at once
 * more, since nothing holds it still meanwhile: its HEAD where it
 * stood, its index holding what the keep holds, no file unlike that
 * index or never added. Only then is it removed, unforced where the
 * keep holds no file of it, so git's own look stands, and told to
 * be where it does, since git reads such a tree as changed, its
 * work staged in it. Where the work can't be kept so, doesn't read
 * back, the tree moved since or git won't remove it, the tree
 * stands with its index as it was and nothing is forced. A commit only a ref git
 * keeps for the tree alone holds, a file git is told to assume
 * unchanged and anything under way are held by no such commit, so
 * they keep the tree as before. A hypha's end asks no keep: its
 * session is there to push the work.
 *
 * Known wrong: what git ignores in the tree goes with it unsaid, as
 * at a release of a tree the hypha cut. A remote-tracking ref is the
 * tree's own word of what a remote holds, so a ref written by hand
 * lets its commits go, and a branch a remote has dropped since the
 * tree's last fetch reads as held. A commit only the log of its HEAD
 * remembers goes with it. A repository whose removal fails part way
 * is left part removed, said so, with its record. A tree of a
 * repository too large for one command to list its index stands, as
 * does one with a file marked assumed unchanged that nobody wrote
 * to. Only this machine's records are read, so a tree left on a
 * machine its session was carried on from stands there until that
 * machine's own hypha ends or its sweep finds it nobody's. A tree
 * whose work was put aside and that then stood has that work kept
 * twice once a later pass takes it, each ref for its own days.
 */

import { existsSync, lstatSync, readdirSync, realpathSync } from "node:fs";
import { join } from "node:path";
import {
	EXIT_ABORTED,
	EXIT_TIMED_OUT,
	type Exec,
} from "../../../core/exec/index.ts";
import type { HeldTree } from "../../../core/work/broker.ts";
import { createTreeMemory } from "../../../core/work/memory.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { count, verb } from "../../../ui/count.ts";
import { arrivedOf } from "../../carry/arrival-holds.ts";
import { passedOver } from "../../carry/changes.ts";
import { messageOf } from "../../carry/message.ts";
import { standsAs } from "../../carry/stands-as.ts";
import { removeTreeOff } from "../../files/remove-tree.ts";
import { MOVED_ASIDE } from "../../room/lane-aside-keep.ts";
import { CARRIED, treeRecordDir } from "../../work-records.ts";
import {
	type KeepFirst,
	type Kept,
	keptFirst,
	movedSince,
} from "./carried-kept.ts";
import { gitFolders } from "./git-folders.ts";

/** How long one git call may take as a carried tree is judged or removed. */
export const GIVE_BACK_GIT_MS = 60_000;

/**
 * The git a carried tree is judged and given back by: a hypha's end
 * runs the one `./carried-git.ts` makes for its session, and the
 * machine's sweep its own, as the person.
 */
export interface GiveBackGit {
	readonly exec: Exec;
	/** Whether it runs inside the fence of the session that ends the hypha. */
	readonly fenced: boolean;
}

/** A tree a carry brought that names a session of the hypha's. */
export interface CarriedHere {
	readonly path: string;
	/** Why it isn't the hypha's alone, where its record names another's session. */
	readonly others?: string;
}

/** The carry's own records in `dir`, or none where they can't be read. */
function carried(dir: string): HeldTree[] {
	try {
		return createTreeMemory(dir)
			.recall()
			.filter((tree) => tree.providerId === CARRIED);
	} catch {
		// Unread, so no tree is known to be a carry's, and none is taken.
		return [];
	}
}

/**
 * The trees a carry brought to this machine that are a hypha's: those
 * whose records name one of `sessions`, its own, and those standing
 * at one of `listed`, the folders its list of trees names here, each
 * once by its folder.
 */
export function carriedTo(
	sessions: readonly string[],
	listed: readonly string[] = [],
	dir: string = treeRecordDir(),
): CarriedHere[] {
	const ours = new Set(sessions);
	const lists = new Set(listed.map(real));
	const found = new Map<string, CarriedHere>();
	for (const { path, sessions: named = [] } of carried(dir)) {
		const claimed = lists.has(real(path));
		if (!claimed && !named.some((one) => ours.has(one))) continue;
		const other = claimed ? undefined : named.find((one) => !ours.has(one));
		const others =
			other === undefined
				? found.get(path)?.others
				: `its record names a session that isn't this hypha's, ${oneLine(other)}`;
		found.set(path, { path, ...(others === undefined ? {} : { others }) });
	}
	return [...found.values()];
}

/** Where `path` really stands, or `path` where that can't be asked. */
function real(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// Compared as written.
		return path;
	}
}

/** Whether the tree at `path` is a repository of its own, not a worktree. */
function ownsItsGit(path: string): boolean {
	try {
		return lstatSync(join(path, ".git")).isDirectory();
	} catch {
		// Nothing there to look at: git has answered for it already.
		return false;
	}
}

/** What more a give-back is held to than the header's checks. */
export interface GiveBackMore {
	/**
	 * Leave a repository of its own standing, said: for a taker nobody
	 * watches, which removes nothing whole (`lib/core/work/carried-swept.ts`).
	 */
	readonly linkedOnly?: boolean;
	/**
	 * Put a worktree's work aside first where it holds work its remote
	 * lacks, rather than leave it standing for that: for the same
	 * taker, whose trees' sessions have ended and will push nothing
	 * more. Left out, such a tree stands, as at a hypha's end.
	 */
	readonly keepFirst?: KeepFirst;
}

/** How a carried tree would fare were it asked back: why it stands, or how it goes. */
export type Fare =
	| { readonly stands: string }
	| {
			/** The work it holds that is put aside first, where it holds any. */
			readonly holds?: string;
	  };

/** Why a repository of its own stands where only a worktree may go. */
const OWN_STANDS =
	"it is a repository of its own, not a worktree, which only its hypha's sealing removes whole";

/** A carried tree every check let go: how it is removed. */
interface Going {
	readonly own: boolean;
	readonly said: Said;
	readonly git: (...args: string[]) => ReturnType<Exec>;
	readonly by: string;
	/**
	 * The work a worktree holds that its remote lacks and a keep holds
	 * whole: changes nobody committed, files never added, commits its
	 * HEAD reaches. Said only where a keep was on offer and nothing
	 * else was found to stop the tree.
	 */
	readonly holds?: string;
}

/**
 * How the carried tree at `path` would fare were it asked back by
 * the git `ran` runs: why it stands, or that the header's every
 * check holds, with the work it holds where `keeps` says a
 * worktree's work is put aside first. It changes nothing.
 */
export async function wouldFare(
	path: string,
	ran: GiveBackGit,
	dir: string = treeRecordDir(),
	keeps = false,
): Promise<Fare> {
	const found = await judged(path, ran, dir, keeps);
	if (typeof found === "string") return { stands: found };
	return found.holds === undefined ? {} : { holds: found.holds };
}

/**
 * Why the carried tree at `path` would stand were it asked back by
 * the git `ran` runs, or nothing where the header's every check
 * holds. It changes nothing. With `whole`, a repository of its own
 * is asked what keeps one from going whole as well, as a hypha's
 * sealing asks before it removes one.
 */
export async function wouldStand(
	path: string,
	ran: GiveBackGit,
	dir: string = treeRecordDir(),
	whole = false,
): Promise<string | undefined> {
	const found = await judged(path, ran, dir);
	if (typeof found === "string") return found;
	return whole && found.own ? keptWhole(found.said, found.by) : undefined;
}

/**
 * What would be lost with the tree at `path`, carried here or not,
 * as the git `ran` runs reads it by the header's rules, changing
 * nothing: why a giving back would leave it, but for what its record
 * says, or nothing where it holds no work. A preview of a hypha's
 * end says it of each tree.
 */
export async function workHeld(
	path: string,
	ran: GiveBackGit,
): Promise<string | undefined> {
	const found = await judged(path, ran, undefined);
	return typeof found === "string" ? found : undefined;
}

/**
 * Gives the carried tree at `path` back, where the header's every
 * check holds and `more` keeps nothing, by the git `ran` runs:
 * answers nothing once its folder is gone and its record forgotten,
 * and otherwise why it stands, changing nothing but where the removal
 * itself failed part way. A tree that stands once its work was put
 * aside has its index put back as it was, and the ref that keeps
 * that work stays.
 */
export async function givenBack(
	path: string,
	ran: GiveBackGit,
	dir: string = treeRecordDir(),
	more: GiveBackMore = {},
): Promise<string | undefined> {
	const found = await judged(path, ran, dir, more.keepFirst !== undefined);
	if (typeof found === "string") return found;
	const { own, said, git, by, holds } = found;
	if (own && more.linkedOnly === true) return OWN_STANDS;
	let kept: Kept | undefined;
	if (holds !== undefined && more.keepFirst !== undefined) {
		const put = await keptFirst(path, ran.exec, more.keepFirst);
		if (typeof put === "string") return put;
		kept = put;
	}
	// A keep that holds a file of the tree left it staged, so git
	// reads the tree as changed and takes it only told to; one that
	// holds commits alone left it clean, and git's own look stands.
	const forced = kept !== undefined && kept.files > 0;
	let why: string | undefined;
	try {
		// Nothing held the tree still as its work was kept: what was
		// written to it meanwhile is in no keep, so it stands.
		why = kept === undefined ? undefined : await movedSince(git, kept);
		why ??= await (own
			? removedWhole(path, said, by)
			: uncut(path, said, git, by, forced));
	} catch (error) {
		if (kept === undefined) throw error;
		why = `its removal failed: ${oneLine(messageOf(error))}`;
	}
	if (why !== undefined) return kept === undefined ? why : kept.stands(why);
	createTreeMemory(dir).forget(path);
	return undefined;
}

/**
 * The header's checks of the carried tree at `path`, by the git `ran`
 * runs: why it stands, or how it goes. With no `dir` its record is
 * not asked after, as of a tree no carry brought. Where `keeps`
 * says a keep is on offer, a worktree's work that one would hold
 * whole is no reason to stand, and is answered as what it holds.
 */
async function judged(
	path: string,
	ran: GiveBackGit,
	dir: string | undefined,
	keeps = false,
): Promise<Going | string> {
	const { exec, fenced } = ran;
	const by = fenced ? "git, run inside this session's fence," : "git";
	const records =
		dir === undefined ? [] : carried(dir).filter((tree) => tree.path === path);
	const stands = standsAs(path);
	const made = records.some((tree) => {
		const { stood } = arrivedOf(tree);
		return stood !== undefined && stood === stands;
	});
	if (dir !== undefined && !made) {
		return "its record doesn't say an arrival made the folder that stands there";
	}
	if (!fenced) {
		const named = await runsAProgram(path, exec);
		if (named) return named;
	}
	// A fenced command may have written the tree's settings: the monitor
	// they name is never run, and the rest only inside that fence.
	const git = (...args: string[]) =>
		exec("git", [
			// The folder first: the sweep's git is run only where its
			// words open by naming the repository it runs in.
			"-C",
			path,
			// A read takes no lock a session at work in the tree waits on,
			// and writes no index, whose own time a keep reads for whether
			// the tree lay still.
			"--no-optional-locks",
			"-c",
			"core.fsmonitor=false",
			...args,
		]);
	const said = async (...args: string[]) => {
		const result = await git(...args);
		return result.code === 0 ? result.stdout.trim() : undefined;
	};
	const top = await said("rev-parse", "--show-toplevel");
	if (top === undefined || real(top) !== real(path)) {
		return fenced
			? "this session's fence wouldn't run git in it, or git read no tree of its own there"
			: "git reads no tree of its own there";
	}
	// Never-added files and a tree within it are asked for outright:
	// a setting of the checkout's or the person's own can hide either
	// from a status, and from git's own look before it removes a tree.
	const changed = await said(
		"status",
		"--porcelain",
		"--untracked-files=normal",
		"--ignore-submodules=none",
	);
	if (changed === undefined) return `${by} couldn't say what it holds`;
	const own = ownsItsGit(path);
	// A repository of its own goes whole, refs and all, so no keep in
	// it would outlast it: its work keeps it, whatever is on offer.
	const kept = keeps && !own;
	if (changed !== "" && !kept) return UNCOMMITTED;
	const counted = async (...refs: string[]): Promise<number> => {
		const ahead = await said("rev-list", "--count", ...refs);
		return ahead === undefined ? Number.NaN : Number.parseInt(ahead, 10);
	};
	const unsaid = `${by} couldn't say whether its commits are on a remote`;
	const unpushed = await counted(
		"HEAD",
		...(own ? WHOLE_REFS : TREES_REFS),
		"--not",
		"--remotes",
	);
	if (Number.isNaN(unpushed)) return unsaid;
	const ahead =
		unpushed > 0
			? `${count(unpushed, "commit")} on it ${verb(unpushed, "is", "are")} on no remote`
			: undefined;
	if (ahead !== undefined) {
		if (!kept) return ahead;
		// A keep is a commit above its HEAD, so it holds what its HEAD
		// reaches, and nothing only a ref git keeps for the tree alone does.
		const reached = await counted("HEAD", "--not", "--remotes");
		if (Number.isNaN(reached)) return unsaid;
		if (reached !== unpushed) {
			return `${ahead}, and a ref git keeps for this tree alone holds one its HEAD doesn't reach, which no keep of its work would hold`;
		}
	}
	const unseen = await heldUnseen(path, exec, git, by);
	if (unseen !== undefined) return unseen;
	const holds =
		changed === ""
			? ahead
			: ahead === undefined
				? UNCOMMITTED
				: `${UNCOMMITTED}, and ${ahead}`;
	return { own, said, git, by, ...(holds === undefined ? {} : { holds }) };
}

/** Why a tree with changes nobody committed, or files never added, stands. */
const UNCOMMITTED = "it holds uncommitted work";

/**
 * The refs that go with a repository removed whole, beside its head:
 * every one under `refs` but its stash, which is asked after apart.
 * So its tags and notes, and what a release or a history guard kept
 * there (`refs/pi-aside/`, `refs/kept-aside`), as much as its
 * branches.
 */
const WHOLE_REFS = ["--exclude=refs/stash", "--all"];

/**
 * The refs git keeps for one worktree alone, in its own git folder,
 * which go with it: a bisect's, a rebase's and whatever was written
 * under `refs/worktree/`. Every other ref lies in the checkout that
 * cut it and stays there.
 */
const TREES_REFS = [
	"--glob=refs/worktree/",
	"--glob=refs/bisect/",
	"--glob=refs/rewritten/",
];

/**
 * What stands in a tree's own git folder while git is part way
 * through something there, each lost with the tree, and the folder a
 * history guard moves never-added files into, which no status reads.
 */
const UNDER_WAY = [
	"rebase-merge",
	"rebase-apply",
	"MERGE_HEAD",
	"CHERRY_PICK_HEAD",
	"REVERT_HEAD",
	"BISECT_LOG",
	MOVED_ASIDE,
];

/** Whether anything stands at `path`, a link as itself. */
function standsAt(path: string): boolean {
	try {
		lstatSync(path);
		return true;
	} catch {
		// Nothing there, or its folder can't be looked in: the checks
		// before this one read that folder already.
		return false;
	}
}

/**
 * Why the tree at `path` holds what neither a status nor a count of
 * its commits says, or nothing: something git is part way through,
 * files a history guard moved aside, a file that stands though git
 * is told to pass it over, or one git is told to assume unchanged.
 * `git worktree remove`, unforced, takes a tree holding any of them
 * (run on git 2.56, 18 December 2026): it asks a status, and a
 * status shows none.
 */
async function heldUnseen(
	path: string,
	exec: Exec,
	git: (...args: string[]) => ReturnType<Exec>,
	by: string,
): Promise<string | undefined> {
	const folders = gitFolders(path);
	if (!folders || folders === "unread") {
		return "its git folder couldn't be read to say what is under way in it";
	}
	const begun = UNDER_WAY.find((name) => standsAt(join(folders.own, name)));
	if (begun !== undefined) {
		return `its git folder holds ${begun}: something is under way in it, or files were moved aside there`;
	}
	if (standsAt(join(folders.own, "locked"))) {
		return "it is locked against removal, by `git worktree lock`";
	}
	// The monitor a tree's settings name is never run, here as above:
	// told after the folder each git names first, which a taker that
	// reads a repository's settings before its git goes by.
	const over = await passedOver((command, args) => {
		const [first, folder, ...rest] = args;
		return exec(
			command,
			command === "git" && first === "-C" && folder !== undefined
				? ["-C", folder, "-c", "core.fsmonitor=false", ...rest]
				: args,
		);
	}, path);
	if (over !== undefined) {
		return "a file stands in it that git is told to pass over, or git couldn't list which it is, so no status says whether it was written to";
	}
	const listed = await git("ls-files", "-v", "-z");
	if (listed.code !== 0) {
		return `${by} couldn't list what it is told to assume unchanged`;
	}
	// A small letter marks a file git assumes unchanged.
	if (listed.stdout.split("\0").some((entry) => /^[a-z] /u.test(entry))) {
		return "git is told to assume a file of it unchanged, so no status says whether it was written to";
	}
	return undefined;
}

type Said = (...args: string[]) => Promise<string | undefined>;

/**
 * The settings that could have git run a program as a seal reads a
 * tree. A clone that holds part of its history fetches the rest as
 * it is read, by whatever program its remote's settings name.
 */
const RUNS_A_PROGRAM =
	/^(filter\..*\.(clean|smudge|process)|core\.(fsmonitor|hookspath)|include\..*|includeif\..*|remote\..*\.(promisor|partialclonefilter)|extensions\.partialclone)$/;

/** A setting's value that says off, as git reads one. */
const OFF = /^(false|no|off|0)$/i;

/** Why a tree that holds a tree within it stands. */
const HOLDS_A_TREE =
	"it holds a tree within it, whose own settings git would read as the seal reads this one";

/**
 * The hooks git runs with no commit, checkout, fetch or push asked of
 * it: as it writes the index a status has refreshed, and as it moves
 * a ref. A hook for a commit is run by none of a seal's reads.
 */
const READ_HOOKS = new Set(["post-index-change", "reference-transaction"]);

/** The hooks in the folder at `dir` that a seal's reads could run. */
function hooksIn(dir: string): string[] {
	try {
		return (
			readdirSync(dir)
				// A disk that folds letters has git find one written in capitals.
				.filter((name) => READ_HOOKS.has(name.toLowerCase()))
				.sort()
		);
	} catch {
		// No folder of hooks stands there, so it holds none.
		return [];
	}
}

/**
 * Why git isn't run as the person in the tree at `path`: what there
 * could have it run a program as the seal reads the tree, or nothing
 * where nothing there could. `exec` lists each file of settings as
 * git reads it, from outside the tree, following none to another.
 */
async function runsAProgram(
	path: string,
	exec: Exec,
): Promise<string | undefined> {
	const folders = gitFolders(path);
	// The check that follows says git reads no tree there.
	if (!folders) return undefined;
	if (folders === "unread") {
		return "its git folder is a link, or names none, so nothing says which settings git would read there";
	}
	const { own, shared } = folders;
	const files = new Set([
		join(shared, "config"),
		join(shared, "config.worktree"),
		join(own, "config.worktree"),
	]);
	for (const file of files) {
		if (!existsSync(file)) continue;
		const listed = await exec("git", [
			"config",
			"--file",
			file,
			"--no-includes",
			"--null",
			"--list",
		]);
		if (listed.code !== 0) {
			return "git couldn't list its own settings, so nothing says whether they'd have it run a program";
		}
		// Each is a name, a line's end, its value; no name holds a line's end.
		for (const entry of listed.stdout.split("\0")) {
			const [name = "", ...value] = entry.split("\n");
			const key = name.toLowerCase();
			if (key.startsWith("submodule.")) return HOLDS_A_TREE;
			// A monitor said to be off names no program.
			if (key === "core.fsmonitor" && OFF.test(value.join("\n"))) continue;
			if (RUNS_A_PROGRAM.test(key)) {
				return `its own settings could have git run a program as the seal reads it, by ${oneLine(key).slice(0, 80)}`;
			}
		}
	}
	if (
		existsSync(join(path, ".gitmodules")) ||
		existsSync(join(shared, "modules"))
	) {
		return HOLDS_A_TREE;
	}
	const hook = hooksIn(join(shared, "hooks"))[0];
	return hook === undefined
		? undefined
		: `its folder of hooks holds a program git could run as the seal reads it, ${oneLine(hook).slice(0, 80)}`;
}

/**
 * Removes the repository at `path` whole, where it holds no stash and
 * no worktree is cut from it; answers why it stands, or nothing once
 * it is gone. `by` names the git that was asked.
 */
async function removedWhole(
	path: string,
	said: Said,
	by: string,
): Promise<string | undefined> {
	const kept = await keptWhole(said, by);
	if (kept !== undefined) return kept;
	try {
		await removeTreeOff(path);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `it couldn't be removed whole, and what is left of it holds nothing unpushed: ${oneLine(why)}`;
	}
	return undefined;
}

/**
 * Why a repository that holds no work is still kept whole: it holds a
 * stash, or another worktree is cut from it, or git couldn't say.
 * Nothing where it may go. `by` names the git that was asked.
 */
async function keptWhole(said: Said, by: string): Promise<string | undefined> {
	const stash = await said("stash", "list");
	if (stash === undefined) return `${by} couldn't say whether it holds a stash`;
	if (stash !== "") return "it holds a stash";
	const trees = await said("worktree", "list", "--porcelain");
	if (trees === undefined) {
		return `${by} couldn't say which worktrees are cut from it`;
	}
	if (trees.split("\n").filter((l) => l.startsWith("worktree ")).length > 1) {
		return "another worktree is cut from it";
	}
	return undefined;
}

/**
 * Removes the worktree at `path` from the checkout it was cut from,
 * leaving its branch there; answers why it stands, or nothing once
 * it is gone. Unforced, but where `forced` says a keep of its work
 * holds a file of it: git then reads the tree as changed, that work
 * staged in it, and takes it only told to. `by` names the git that
 * was asked.
 */
async function uncut(
	path: string,
	said: Said,
	git: (...args: string[]) => ReturnType<Exec>,
	by: string,
	forced = false,
): Promise<string | undefined> {
	const common = await said(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (common === undefined) return `${by} couldn't say which checkout cut it`;
	const gone = await git(
		"--git-dir",
		common,
		"worktree",
		"remove",
		...(forced ? ["--force"] : []),
		path,
	);
	if (gone.code === 0) return undefined;
	// A run inside a fence says nothing of why it failed.
	const words = oneLine(gone.stderr || gone.stdout);
	const why = words ? `: ${words}` : "";
	// Git refuses before it touches a tree; one stopped had begun.
	return gone.code === EXIT_TIMED_OUT || gone.code === EXIT_ABORTED
		? `${by} was stopped as it removed the worktree, so files of it may be gone, and what a status says it holds from now on may be that removal's doing${why}`
		: `${by} wouldn't remove the worktree${why}`;
}
