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
 * So a hypha's end asks after them. A tree is the hypha's where a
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
 * - Git reads a tree of its own there, with nothing uncommitted, and
 *   no commit its HEAD reaches that no remote-tracking ref does. A
 *   repository of its own is held to the same for every branch, and
 *   to no stash and no worktree cut from it, since those go with it;
 *   a worktree's branch and stash stay in the checkout it was cut
 *   from.
 *
 * Git runs what a tree's settings name: a filter, as it compares a
 * file. Where the commands of the session that ends the hypha run
 * inside a fence, that session can write a clone's settings, so its
 * git is run there too, inside that fence, as an arrival's is
 * (../../carry/fenced-run.ts): what the settings name then has what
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
 * Known wrong: what git ignores in the tree goes with it unsaid, as
 * at a release of a tree the hypha cut. A remote-tracking ref is the
 * tree's own word of what a remote holds, so a ref written by hand
 * lets its commits go. A repository whose removal fails part way is
 * left part removed, said so, with its record. Only this machine's
 * records are read, so a tree left on a machine its session was
 * carried on from stands there until that machine's own hypha ends.
 */

import {
	existsSync,
	lstatSync,
	readdirSync,
	readFileSync,
	realpathSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { type Exec, spawnExec } from "../../../core/exec/index.ts";
import type { FenceOf, SessionPlace } from "../../../core/quest/state.ts";
import type { HeldTree } from "../../../core/work/broker.ts";
import { createTreeMemory } from "../../../core/work/memory.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { count, verb } from "../../../ui/count.ts";
import { arrivedOf } from "../../carry/arrival-holds.ts";
import { fencedFor, fenceLaid } from "../../carry/fenced-run.ts";
import { messageOf } from "../../carry/message.ts";
import { standsAs } from "../../carry/stands-as.ts";
import { removeTreeOff } from "../../files/remove-tree.ts";
import { sandboxFor } from "../../sandbox/sandbox.ts";
import { quoted } from "../../sandbox/sandbox-shell.ts";
import { shellHere } from "../../shell/shell-here.ts";
import { CARRIED, treeRecordDir } from "../../work-records.ts";

/** How long one git call may take as a carried tree is judged or removed. */
export const GIVE_BACK_GIT_MS = 60_000;

/**
 * The most that is taken of what one git run inside a fence writes:
 * a tree that goes has a status that says nothing, and the rest say
 * a line or a few.
 */
const GIVE_BACK_SAID_BYTES = 1_048_576;

/** The git a hypha's end runs in a carried tree. */
export interface GiveBackGit {
	readonly exec: Exec;
	/** Whether it runs inside the fence of the session that ends the hypha. */
	readonly fenced: boolean;
}

/**
 * The git the session at `place` runs in a carried tree as it ends
 * its hypha: inside the fence `fence` lays for its commands, or as
 * the person where none is laid. Answers why no git can be run where
 * a fence is laid and can't be started, or where no session is known
 * to ask one for. Stopped as `ending` aborts.
 */
export async function gitToGiveBack(
	place: SessionPlace | undefined,
	ending?: AbortSignal,
	fence?: FenceOf,
): Promise<GiveBackGit | string> {
	const plain = (): GiveBackGit => ({
		exec: spawnExec({
			timeoutMs: GIVE_BACK_GIT_MS,
			...(ending ? { signal: ending } : {}),
		}),
		fenced: false,
	});
	if (!place) {
		return fence === undefined && !fenceLaid(sandboxFor())
			? plain()
			: "its git is run inside a session's fence, and the seal couldn't say which session ends the hypha";
	}
	let runs: Awaited<ReturnType<FenceOf>>;
	try {
		runs = await (fence ?? ((at) => fencedFor(at, sandboxFor(), shellHere)))(
			place,
		);
	} catch (error) {
		return `its git is run inside this session's fence, which couldn't be started: ${oneLine(messageOf(error))}`;
	}
	if (!runs) return plain();
	const { said } = runs;
	return {
		fenced: true,
		exec: async (command, args) => {
			const ran = await said([command, ...args].map(quoted).join(" "), {
				size: GIVE_BACK_SAID_BYTES,
				clockMs: GIVE_BACK_GIT_MS,
				...(ending ? { ending } : {}),
			});
			// Its standard error is read by nobody (fenced-run.ts).
			return { code: ran.code, stdout: ran.said, stderr: "" };
		},
	};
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

/** How a seal's git is said, by where `ran` runs it. */
const saidBy = (ran: GiveBackGit) =>
	ran.fenced ? "git, run inside this session's fence," : "git";

/**
 * Git in the tree at `path`, run by `exec`, and what one call of it
 * says where it succeeds. A fenced command may have written the
 * tree's settings: the monitor they name is never run, and the rest
 * only inside that fence.
 */
function gitIn(path: string, exec: Exec) {
	const git = (...args: string[]) =>
		exec("git", [
			// A read takes no lock a session at work in the tree waits on.
			"--no-optional-locks",
			"-C",
			path,
			"-c",
			"core.fsmonitor=false",
			...args,
		]);
	const said: Said = async (...args) => {
		const result = await git(...args);
		return result.code === 0 ? result.stdout.trim() : undefined;
	};
	return { git, said };
}

/**
 * What would be lost with the tree at `path`, as the git `ran` runs
 * reads it by the header's rules, changing nothing: that it holds
 * uncommitted work, or commits no remote has, or why git couldn't be
 * run or couldn't say. Nothing where git reads a tree of its own there
 * that holds neither. A giving back judges by it, and a preview of a
 * hypha's end says it of each tree.
 */
export async function workHeld(
	path: string,
	ran: GiveBackGit,
): Promise<string | undefined> {
	const { exec, fenced } = ran;
	const by = saidBy(ran);
	if (!fenced) {
		const named = await runsAProgram(path, exec);
		if (named) return named;
	}
	const { said } = gitIn(path, exec);
	const top = await said("rev-parse", "--show-toplevel");
	if (top === undefined || real(top) !== real(path)) {
		return fenced
			? "this session's fence wouldn't run git in it, or git read no tree of its own there"
			: "git reads no tree of its own there";
	}
	const changed = await said("status", "--porcelain");
	if (changed === undefined) return `${by} couldn't say what it holds`;
	if (changed !== "") return "it holds uncommitted work";
	const own = ownsItsGit(path);
	const ahead = await said(
		"rev-list",
		"--count",
		"HEAD",
		...(own ? ["--branches"] : []),
		"--not",
		"--remotes",
	);
	const unpushed =
		ahead === undefined ? Number.NaN : Number.parseInt(ahead, 10);
	if (Number.isNaN(unpushed)) {
		return `${by} couldn't say whether its commits are on a remote`;
	}
	if (unpushed > 0) {
		return `${count(unpushed, "commit")} on it ${verb(unpushed, "is", "are")} on no remote`;
	}
	return undefined;
}

/**
 * Gives the carried tree at `path` back, where the header's every
 * check holds, by the git `ran` runs: answers nothing once its folder
 * is gone and its record forgotten, and otherwise why it stands,
 * changing nothing but where the removal itself failed part way. With
 * `listOnly` it judges, by reads alone, and removes nothing: nothing
 * is answered where the tree would be given back.
 */
export async function givenBack(
	path: string,
	ran: GiveBackGit,
	dir: string = treeRecordDir(),
	listOnly = false,
): Promise<string | undefined> {
	const records = carried(dir).filter((tree) => tree.path === path);
	const stands = standsAs(path);
	const made = records.some((tree) => {
		const { stood } = arrivedOf(tree);
		return stood !== undefined && stood === stands;
	});
	if (!made) {
		return "its record doesn't say an arrival made the folder that stands there";
	}
	const held = await workHeld(path, ran);
	if (held !== undefined) return held;
	const by = saidBy(ran);
	const { git, said } = gitIn(path, ran.exec);
	const whole = ownsItsGit(path);
	if (listOnly) return whole ? keptWhole(said, by) : undefined;
	const why = await (whole
		? removedWhole(path, said, by)
		: uncut(path, said, git, by));
	if (why !== undefined) return why;
	createTreeMemory(dir).forget(path);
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
 * The folders git keeps the tree at `path` in: its own, and the one
 * it shares with the checkout that cut it, which is its own where
 * none did. Nothing where no `.git` stands there, and `unread` where
 * one stands that is no folder and no plain file, or names no folder,
 * or where what names the shared folder is no plain file.
 */
function gitFolders(
	path: string,
): { own: string; shared: string } | "unread" | undefined {
	const dot = join(path, ".git");
	let own = dot;
	try {
		if (!lstatSync(dot).isDirectory()) {
			const said = plainly(dot);
			const named = said ? /^gitdir: (.+)$/m.exec(said)?.[1] : undefined;
			if (!named) return "unread";
			own = resolve(path, named.trim());
		}
	} catch {
		// Nothing git reads stands there.
		return undefined;
	}
	const shared = plainly(join(own, "commondir"));
	if (shared === false) return "unread";
	// No such file: no checkout cut it, and its folder is its own.
	return {
		own,
		shared: shared === undefined ? own : resolve(own, shared.trim()),
	};
}

/**
 * What the plain file at `file` says: nothing where nothing stands
 * there, and `false` where what stands is no plain file or can't be
 * read. A link is never followed, lest another's folder be read, and
 * a pipe never opened, since its read waits for a writer.
 */
function plainly(file: string): string | false | undefined {
	try {
		if (!lstatSync(file).isFile()) return false;
	} catch {
		// Nothing stands there.
		return undefined;
	}
	try {
		return readFileSync(file, "utf8");
	} catch {
		// It stands and couldn't be read.
		return false;
	}
}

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
 * Removes the worktree at `path` from the checkout it was cut from,
 * unforced, leaving its branch there; answers why it stands, or
 * nothing once it is gone. `by` names the git that was asked.
 */
async function uncut(
	path: string,
	said: Said,
	git: (...args: string[]) => ReturnType<Exec>,
	by: string,
): Promise<string | undefined> {
	const common = await said(
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	);
	if (common === undefined) return `${by} couldn't say which checkout cut it`;
	const gone = await git("--git-dir", common, "worktree", "remove", path);
	if (gone.code === 0) return undefined;
	// A run inside a fence says nothing of why it failed.
	const words = oneLine(gone.stderr || gone.stdout);
	return `${by} wouldn't remove the worktree${words ? `: ${words}` : ""}`;
}
