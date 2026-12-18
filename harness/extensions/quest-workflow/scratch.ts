/**
 * Where the agent's commands put temporary files and Go's caches while
 * a quest is loaded: its workspace, which conclude removes, rather than
 * the system temp directory or the account's caches, which no quest
 * owns and so nothing reaps.
 *
 * The gate used to refuse every write to `/tmp` and name the workspace
 * instead, and 69 refusals in a week were that: one retry each, for a
 * goal nobody disputed. Setting `TMPDIR` gets the same outcome without
 * a refusal, since `mktemp` and most tools already follow it.
 *
 * `TMPDIR` is a short link in the login's runtime folder, or the system
 * temp directory where there is no runtime folder of this account's
 * alone (a Mac), rather than the workspace path itself, because the workspace path is about 75
 * characters and a Unix socket path may be at most 107. Tools that make
 * one under `TMPDIR` (Python's multiprocessing adds 33 characters) would
 * fail past that. The bytes still land in the workspace, where they are
 * counted and cleared, and a write through the link reads as the
 * quest's scratch, since the gate compares real paths.
 *
 * Where the machine keeps scratches in a store another account's group
 * writes, the link leads to the quest's folder among the temporary
 * folders that lie apart (`questTempsRoot`), the account's alone, and
 * not into the scratch: what asks who else may write its temporary
 * folder is answered there as it is on a machine whose scratches are
 * the cache's own.
 */

import {
	lstatSync,
	mkdirSync,
	readlinkSync,
	realpathSync,
	renameSync,
	rmdirSync,
	statSync,
	symlinkSync,
	unlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import * as path from "node:path";
import { bringTempAcross } from "../../lib/core/internal/quest/temp-across.ts";
import {
	makeQuestTemp,
	questWorkspace,
} from "../../lib/core/internal/quest/workspace.ts";
import { removeTreeOff } from "../../lib/internal/files/remove-tree.ts";
import { isSealedStatus } from "../../lib/internal/quest/status.ts";
import {
	btrfsFolders,
	makeWorkspace,
	type WorkspaceFolders,
	workspaceDirOf,
} from "./workspace.ts";

/**
 * The start of every link's name, to be followed by the quest's ID.
 *
 * `pi-quest-` because disk-guard's temp pass leaves that prefix alone
 * and takes other idle names that look made up, which `pi-QEST-<id>`
 * does, since it ends in a run with digits in it. Named that way, eleven
 * links went at once under urgent disk pressure on 24 October. A
 * background job reading through one met "No such file or directory"
 * until its session's next command made the link again.
 */
export const TEMP_LINK_PREFIX = "pi-quest-";

/** The folder jiti keeps compiled TypeScript in, under a temp folder. */
const JITI_FOLDER = "jiti";

/**
 * Point the quest's `tmp/jiti` at `shared`, the cache this pi's own start
 * used, so a pi started under the quest's `TMPDIR` (a subagent, a load
 * check, a test) finds the harness already compiled.
 *
 * jiti names each compiled file by a hash of its source, so one cache
 * serves every quest and every install. Kept per quest, a first start
 * compiled the whole harness again: 8 to 10 s cold against 2 s warm at
 * low load, and about 25 s at CPU pressure 47%, on 30 October, when 35
 * quests' copies held 1,064 MB beside the shared 777 MB. A quest's own
 * copy is moved aside at once and removed in the background. A quest
 * whose cache can't be shared keeps its own, which jiti makes. The
 * shared one is kept bounded by a pass of its own
 * (lib/internal/fence/temp-code-aging.ts).
 */
function shareJitiCache(tmp: string, shared: string): void {
	const link = path.join(tmp, JITI_FOLDER);
	try {
		mkdirSync(shared, { recursive: true });
		// A pi started inside the quest's TMPDIR would name the quest's
		// own folder, which is no cache to share.
		if (inside(realpathSync(shared), realpathSync(tmp))) return;
		const stat = lstatSync(link, { throwIfNoEntry: false });
		if (stat?.isSymbolicLink() && readlinkSync(link) === shared) return;
		if (stat?.isDirectory()) {
			const aside = `${link}.old-${process.pid}-${Date.now()}`;
			renameSync(link, aside);
			void removeTreeOff(aside).catch(() => {
				// What is left is in tmp/, which conclude and the disk guard clear.
			});
		} else if (stat) {
			unlinkSync(link);
		}
		symlinkSync(shared, link);
	} catch {
		// Another command made the link meanwhile, or the shared folder
		// can't be made: jiti compiles into the quest's own, as before.
	}
}

/** Whether `child` is `folder` or lies inside it. */
function inside(child: string, folder: string): boolean {
	return child === folder || child.startsWith(folder + path.sep);
}

/**
 * Where the short link goes: on Linux, the login's runtime folder where
 * it is this account's alone, else the system temp directory. A Mac's
 * fence closes its runtime folder whole, so its links stay in `/tmp`.
 *
 * Not `/tmp` first, since anything any account runs may empty it: on
 * 22 November a test suite run with no `TMPDIR` removed every name in
 * it, the quests' links among them, about once a second for 70 s, and
 * background jobs writing through a link failed until it was remade.
 * And a fenced command may write `/tmp`, so it could plant or swap a
 * link there. The fence lays each command a runtime folder of its own,
 * empty but for this session's own link (fence-quest-temp.ts): what a
 * command plants there dies with it, reaching no other command and not
 * pi outside.
 */
export function shortLinkRoot(
	env: NodeJS.ProcessEnv = process.env,
	platform: NodeJS.Platform = process.platform,
): string {
	const runtime = env.XDG_RUNTIME_DIR;
	const linux = platform === "linux";
	return linux && runtime && isPrivateFolder(runtime) ? runtime : systemTemp();
}

/**
 * Whether `folder` is a folder of this account's that no other may reach:
 * itself, not a link to one, whose target could change under it.
 */
function isPrivateFolder(folder: string): boolean {
	try {
		const stat = lstatSync(folder);
		const ours = !process.getuid || stat.uid === process.getuid();
		return stat.isDirectory() && ours && (stat.mode & 0o077) === 0;
	} catch {
		// Not there: no runtime folder to link in.
		return false;
	}
}

/** The system temp directory: `/tmp` when there is one, else the OS temp. */
function systemTemp(): string {
	try {
		// macOS's /tmp is a link to /private/tmp, which serves as well.
		const stat = lstatSync("/tmp");
		if (stat.isDirectory() || stat.isSymbolicLink()) return "/tmp";
	} catch {
		// No /tmp, as on some Windows setups; the OS temp is the next best.
	}
	return tmpdir();
}

/**
 * The link to `target` at `link`, made or repaired, or undefined when
 * something that is not our link to it already sits there. Somebody
 * else's file in a shared directory is never replaced.
 */
function linkTo(link: string, target: string): string | undefined {
	let stat: ReturnType<typeof lstatSync> | undefined;
	try {
		stat = lstatSync(link);
	} catch {
		stat = undefined;
	}
	if (stat && !stat.isSymbolicLink()) return undefined;
	if (stat && process.getuid && stat.uid !== process.getuid()) return undefined;
	if (stat && readlinkSync(link) === target) return link;
	if (stat) unlinkSync(link);
	symlinkSync(target, link);
	return link;
}

/**
 * Make the quest's name under `cacheRoot`, the cache's own
 * workspaces, a link to its workspace at `dir`, where workspaces lie
 * under another root. A session is told its scratch is under the
 * cache, and a path it keeps by that name must hold on whichever
 * machine it is carried to: written through the link, its files land
 * in the scratch, which a carry takes. An empty folder there is taken
 * away first. A folder that holds anything is left, since a carry
 * takes what it holds as the scratch's own
 * (lib/internal/carry/scratch-packed.ts), and so is a file there,
 * and a link that leads somewhere. A link that leads nowhere is taken
 * away first too.
 */
function nameUnderCache(dir: string, questId: string, cacheRoot: string): void {
	const named = path.join(cacheRoot, questId);
	try {
		mkdirSync(cacheRoot, { recursive: true });
		const stat = lstatSync(named, { throwIfNoEntry: false });
		// The workspace by this name or another is never taken away.
		if (stat && leadsTo(named) === leadsTo(dir)) return;
		// A folder that holds anything throws here, and is left.
		if (stat?.isDirectory()) rmdirSync(named);
		// A link that leads nowhere holds nothing, no carry names it, and
		// nothing could be written by this name while it stood.
		else if (stat?.isSymbolicLink() && leadsNowhere(named)) unlinkSync(named);
		// A link that leads somewhere, or a file, throws here and is
		// left: a carry names it.
		symlinkSync(dir, named);
	} catch {
		// A folder that holds something, a link or a file left there, or
		// a cache that can't be written: the name is made no link.
	}
}

/** Whether what the link `at` leads to isn't there. */
function leadsNowhere(at: string): boolean {
	try {
		statSync(at);
		return false;
	} catch (error) {
		return (error as NodeJS.ErrnoException).code === "ENOENT";
	}
}

/** Where `at` really lies, or nothing where that can't be read. */
function leadsTo(at: string): string | undefined {
	try {
		return realpathSync(at);
	} catch {
		return undefined;
	}
}

/** The variable that names the quest a command's work is for. */
const QUEST_ENV = "PI_QUEST";

/**
 * What the loaded quest's commands carry: the quest's id, which the
 * machine reads to share CPU and disk by quest, its `TMPDIR`, and Go's
 * build and module caches in its workspace, so they go with the quest.
 * Left to themselves they sit in the account, where on 26 October they
 * held 6.4 GB that no quest owned. Cargo's needs no variable: its build
 * folder is in the project, so a tree's goes with the tree. The id
 * stays when the temp folder can't be made, since a command that keeps
 * its files elsewhere still does the quest's work. Where `cacheRoot`
 * names the cache's own workspaces, the quest is named there too
 * ({@link nameUnderCache}). Where `tempsRoot` names the root temporary
 * folders lie apart in, its `TMPDIR` leads there; Go's caches stay in
 * its workspace.
 */
export function questCommandEnvironment(
	workspaceRoot: string,
	questId: string | null,
	linkRoot: string = shortLinkRoot(),
	cacheRoot?: string,
	tempsRoot?: string,
): Record<string, string> | undefined {
	if (!questId) return undefined;
	let tmp: string | undefined;
	try {
		tmp = questTempDir(
			workspaceRoot,
			questId,
			linkRoot,
			undefined,
			undefined,
			tempsRoot,
		);
	} catch {
		tmp = undefined;
	}
	// Go's caches only beside a TMPDIR: a workspace that could not be
	// made for one could not hold them either.
	const dir = tmp ? workspaceDirOf(workspaceRoot, questId) : undefined;
	if (dir && cacheRoot) nameUnderCache(dir, questId, cacheRoot);
	return {
		[QUEST_ENV]: questId,
		...(tmp ? { TMPDIR: tmp } : {}),
		...(dir
			? {
					GOCACHE: path.join(dir, "cache", "go-build"),
					GOMODCACHE: path.join(dir, "cache", "go-mod"),
				}
			: {}),
	};
}

/** The hypha a session has loaded, as far as its commands are told of it. */
interface LoadedQuest {
	readonly questId: string | null;
	/** Its status as the session last read it; `concluded` or `retired` once ended. */
	readonly questStatus?: string | null;
}

/**
 * What the session's loaded hypha gives its commands as it stands: all
 * of {@link questCommandEnvironment} while it lives, and its id alone
 * once it has ended, laying it no scratch, temporary folder or link.
 *
 * A session runs on after it ends its own hypha, and its next command
 * made the scratch and the temporary folder again, empty, seconds after
 * the end had taken them. Its node asks for them to go once, as the
 * hypha ends, so what was made after stood for good. Such a command's
 * temporary files go where pi's own do.
 */
export function loadedQuestEnvironment(
	loaded: LoadedQuest,
	workspaceRoot: string,
	linkRoot: string = shortLinkRoot(),
	cacheRoot?: string,
	tempsRoot?: string,
): Record<string, string> | undefined {
	const { questId } = loaded;
	if (questId && isSealedStatus(loaded.questStatus ?? undefined)) {
		return { [QUEST_ENV]: questId };
	}
	return questCommandEnvironment(
		workspaceRoot,
		questId,
		linkRoot,
		cacheRoot,
		tempsRoot,
	);
}

/**
 * Take away a quest's short links once its workspace is gone, when each
 * is still ours and points there: where links go now, and in the system
 * temp directory, where they went before. Its name under `cacheRoot`,
 * the cache's own workspaces, goes the same way where one is named.
 */
export function dropTempLink(
	questId: string,
	linkRoots: readonly string[] = [shortLinkRoot(), systemTemp()],
	cacheRoot?: string,
): void {
	for (const root of new Set(linkRoots)) {
		dropLink(path.join(root, `${TEMP_LINK_PREFIX}${questId}`), questId);
	}
	if (cacheRoot) dropLink(path.join(cacheRoot, questId), questId);
}

/** Take away the quest's link at `link`, when it is ours and points there. */
function dropLink(link: string, questId: string): void {
	try {
		const stat = lstatSync(link);
		if (!stat.isSymbolicLink()) return;
		if (process.getuid && stat.uid !== process.getuid()) return;
		if (!readlinkSync(link).includes(questId)) return;
		unlinkSync(link);
	} catch {
		// No link, or one gone since: nothing to take away.
	}
}

/**
 * The `TMPDIR` for a quest's commands, made on first need: a short link
 * to its temporary folder, or that folder itself when the link cannot
 * be made. The folder is its workspace's `tmp/`, or its own under
 * `tempsRoot` where temporary folders lie apart, which takes what its
 * `tmp/` was left holding; one that can't be had there is the `tmp/`
 * after all, said once. Undefined for an ID that
 * names no workspace.
 */
export function questTempDir(
	workspaceRoot: string,
	questId: string | null,
	linkRoot: string = shortLinkRoot(),
	folders: WorkspaceFolders = btrfsFolders,
	jitiCache: string = path.join(tmpdir(), JITI_FOLDER),
	tempsRoot?: string,
): string | undefined {
	if (!questId || !workspaceDirOf(workspaceRoot, questId)) return undefined;
	const { dir } = questWorkspace(workspaceRoot, questId);
	makeWorkspace(dir, folders);
	const { tmp, passedOver } = makeQuestTemp(workspaceRoot, questId, tempsRoot);
	if (tempsRoot) sayApart(questId, tmp, passedOver);
	// Where it lies apart the `tmp/` takes nothing, so what is found
	// there was left before it did: one look, as each command starts.
	const own = questWorkspace(workspaceRoot, questId).tmp;
	if (tmp !== own) bringTempAcross(own, tmp);
	shareJitiCache(tmp, jitiCache);
	const link = path.join(linkRoot, `${TEMP_LINK_PREFIX}${questId}`);
	try {
		const made = linkTo(link, tmp);
		if (made) {
			// Made again, so a later failure is a new one, and said.
			said.delete(link);
			return made;
		}
		sayUnlinked(link, tmp, "something not our link sits there");
	} catch (error) {
		// A temp directory we cannot write a link into still leaves the
		// workspace, whose long path is fine for everything but sockets.
		sayUnlinked(link, tmp, error instanceof Error ? error.message : error);
	}
	return tmp;
}

/**
 * What was said of a `TMPDIR` that isn't as it should be, since it last
 * was: a link's path where the link couldn't be made, and a quest's id
 * where its folder apart was passed over, so each is said once. One set
 * for both, since a link's path is never a quest's id.
 */
const said = new Set<string>();

/**
 * Say once on stderr, a host's journal, that a quest's `TMPDIR` leads
 * into its scratch since its folder apart couldn't be had, so a
 * machine whose sessions meet a temporary folder a group writes is
 * seen; made since, it is said again the next time it can't be.
 */
function sayApart(questId: string, tmp: string, passedOver?: string): void {
	if (passedOver === undefined) {
		said.delete(questId);
		return;
	}
	if (said.has(questId)) return;
	said.add(questId);
	process.stderr.write(
		`[hypha] TMPDIR leads to ${tmp}, in the hypha's scratch, since its folder apart couldn't be had: ${passedOver}\n`,
	);
}

/**
 * Say once on stderr, a host's journal, that a quest's `TMPDIR` is its
 * scratch's own `tmp/` since its link couldn't be made, so a dangling
 * setup is seen: the long path still works, but for sockets.
 */
function sayUnlinked(link: string, tmp: string, why: unknown): void {
	if (said.has(link)) return;
	said.add(link);
	process.stderr.write(
		`[quest-workflow] TMPDIR is ${tmp} itself, since its link ${link} couldn't be made: ${String(why)}\n`,
	);
}
