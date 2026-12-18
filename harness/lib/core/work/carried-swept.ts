/**
 * The machine's sweep of the trees a carry brought whose sessions have
 * ended, run by the sweeper outside every host (`scripts/pi-sweep.ts`).
 *
 * An arrival files each tree it makes in the work tool's records as
 * the carry's own, held by the session that came and no process
 * (`../../internal/carry/arrival-holds.ts`). No provider is registered
 * for such a record, so the tree sweep and the work tool's release
 * pass it by, and it went only as its hypha was sealed on the machine
 * it stood on (`../../internal/quest/workspace/carried-here.ts`). A
 * session that ended with its hypha live, a hypha sealed from another
 * machine and a sealing that left the tree for a commit pushed since
 * each left it standing for good: on 18 December 68 such trees stood
 * on three cloud machines no session sat on, twenty of them about
 * 6 GB, clean and pushed.
 *
 * So this pass reads the work tool's records on this machine and
 * takes a tree a carry brought, by itself, where all of these hold,
 * and says each it keeps with the first that doesn't:
 *
 * - Every session its records name is over. One is over where the
 *   machine's node says it ended, by the rules a node watches a
 *   session leave by. One the node says was carried on, or says
 *   nothing of, is over only where a hypha names it and every hypha
 *   that does is sealed, or has had no live cell for seven days, as
 *   the pass over ended hyphae's trees judges that
 *   (`extensions/quest-workflow/sessions/trees/ended-trees-swept.ts`), and
 *   no other machine's file of its sessions keeps that one attached.
 *   One
 *   the node says runs or is parked keeps the tree, as does one a
 *   cell present on the machine's mesh runs as, and a hypha that
 *   lists the folder among its trees and is not ended so.
 * - Nobody holds it and nobody stands in it. Every process a record
 *   of it names has gone, read from the machine's own pid namespace,
 *   which sees every process: a holder counted in a namespace no
 *   longer seen is proved gone by a whole listing later than it, and
 *   one that can't be so proved keeps the tree
 *   (`../../internal/process-ticks.ts`). No process works in it or
 *   holds a file open in it, and no live session's folder lies in it
 *   (`reclaim.ts`, `in-use.ts`).
 * - Git reads it as a worktree of a checkout here, by its files and
 *   its store's settings alone, before any git reads the tree
 *   (`../../internal/room/lane-aside-door.ts`). A repository of its
 *   own stays: this pass removes nothing whole.
 * - Only a carry's records name it, each by the one path. One the
 *   work tool filed under a name of its own too is that tool's sweep's
 *   to judge: a mark this pass left stopped on such a record would be
 *   finished by that sweep, by none of these checks.
 * - It lies where its record says an arrival made it, and holds
 *   nothing its remote lacks that a commit in its checkout can't
 *   keep, as a hypha's sealing judges that and by the same code: no
 *   commit of a ref git keeps for it alone that no remote's branch
 *   holds, nothing under way in its git folder, no file a status
 *   passes by. Its branch, its stash and every other ref lie in its
 *   checkout and stay there.
 *
 * One that holds nothing its remote lacks goes by `git worktree
 * remove` in its checkout, unforced. One that holds changes nobody
 * committed, files never added or commits its HEAD reaches that no
 * remote's branch holds goes keep-first, since its sessions have
 * ended and nobody is left to push them: that work is put aside as
 * one commit under `refs/pi-aside/` in its checkout, read back there
 * above the commit the tree stood at, said in the pass's line and its
 * log with the ref and the commit. Its checkout is noted before
 * that, for the sweep's taking of kept work, which deletes such a
 * ref thirty days on (`sweep-put-aside.ts`, `carried-here.ts`); a
 * checkout that can't be noted has nothing put aside in it. The
 * tree is then looked at once more and only then removed: unforced
 * where the keep holds no file of it, and told to be where it does,
 * since git reads such a tree as changed. Where the work can't be
 * kept so, doesn't read back, a file of the tree or its index
 * changed since its first listing or since the keep, or git won't
 * remove it, the tree stands with its index as it was, nothing is
 * forced, and a pass a day on keeps its work afresh. It goes by no
 * other road; its record is forgotten once its folder is gone.
 * While that runs its records are marked going under this pass's own
 * lock, as the tree sweep marks a tree it removes (`memory.ts`), and
 * are marked only where none was asked for or written since the pass
 * began: a session that asks for the tree meanwhile waits, and one
 * that took it up first keeps it. The node's word and the hyphae's
 * are asked again of each tree as it is about to go, since a pass
 * judges every tree before it takes one and its words age meanwhile.
 * A tree git wouldn't remove has its records put back as they read
 * before the mark, and so has one whose pass was stopped as it
 * removed it, by the next pass, which also puts back the index a
 * keep of its work had staged: a mark left on a carry's record
 * keeps its session from finding the tree, and nothing else ends one.
 *
 * It lists before it takes. Asked only to list, it says each tree,
 * its size, and why it would go or why it stays, and changes nothing.
 * Otherwise a tree it would take is written down first, beside the
 * sweep's log (`listed-first.ts`), and taken only by a pass a day or
 * more after the one that first listed it, judged afresh then. It
 * takes nothing at all where a record of the work tool's won't read,
 * where this process doesn't see every process of the machine, where
 * the node's word or the hyphae's isn't read, or where the list can't
 * be written. Takes are paced by what the sweeper hands in, stop for
 * what stands the sweep down, and each is written to the sweep's log
 * as it is asked and as it ends, and to its hyphae's Journeys once
 * the tree has gone.
 *
 * Each git of the pass runs outside every fence, in a tree a fenced
 * session wrote, so each is held to start no program the tree or its
 * checkout names (`carried-own-git.ts`): one that would isn't run,
 * and the tree stays, said.
 *
 * Known wrong: what git ignores in a tree goes with it unsaid. A
 * remote-tracking ref is the tree's own word of what a remote holds,
 * so a branch a remote dropped since the last fetch reads as held,
 * and no remote is asked. A machine with no `/proc`, as a Mac, takes
 * none. A machine that was off past a tree's day takes it at its
 * first pass back. A session reopened after its tree went finds no
 * tree, and cuts or is carried one afresh. A git stopped as it
 * removed a tree leaves it with files gone, which a later pass reads
 * as work nobody committed and puts aside as such before the rest
 * goes; one left without its `.git` reads as no tree and stays. A
 * process of another account standing in a tree isn't seen
 * (`busy-among.ts`); a room's sessions and its sweep run as one
 * account. A tree whose work was put aside and that then stood has
 * that work kept again by the pass that takes it, each ref for its
 * own days. More untracked and ignored bytes than a keep takes, a
 * submodule and a repository within a tree keep it, said, for a
 * hand to take.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { messageOf } from "../../internal/carry/message.ts";
import { stateDir } from "../../internal/paths.ts";
import { appendJourneyByPath } from "../../internal/quest/documents/append-journey.ts";
import {
	GIVE_BACK_GIT_MS,
	type GiveBackGit,
	givenBack,
} from "../../internal/quest/workspace/carried-here.ts";
import {
	KEPT_DAYS,
	type KeepFirst,
	type KeptAside,
	stoppedKeepUndone,
} from "../../internal/quest/workspace/carried-kept.ts";
import { treeRecordDir } from "../../internal/work-records.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { count, verb } from "../../ui/count.ts";
import { spawnExec } from "../exec/index.ts";
import type { HeldTree } from "./broker.ts";
import { listsFirstProcess, seesEveryProcess } from "./busy-among.ts";
import {
	type CarriedAsked,
	type CarriedSight,
	carriedFolders,
	type Folder,
	type HyphaeSaid,
	type HyphaeWord,
	type HyphaOfCarried,
	judge,
	recordsIn,
	sessionsNamed,
	type Words,
} from "./carried-judged.ts";
import { noneOfTheirs } from "./carried-own-git.ts";
import { resolvedPath } from "./in-use.ts";
import { keepListed, listedADay, listedBefore } from "./listed-first.ts";
import { createTreeMemory } from "./memory.ts";
import type { Standing } from "./node-stands.ts";
import { measured, megabytes } from "./set-aside/folders.ts";
import { lockRuns, type RemovalLock, removalLock } from "./sweep-lock.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";

/** The file, in the work state folder, of the trees listed and when each first was. */
const LISTED_FILE = "carried-trees-listed.json";

/** The lock, in the work state folder, this pass's removals run under. */
const PASS_LOCK = "carried-trees.lock";

/** What the sweeper hands the pass. */
export interface CarriedAsking {
	/** List what a pass would do, and change nothing. */
	readonly listOnly: boolean;
	/** Says a line in the run's journal. */
	readonly tell: (line: string) => void;
	/**
	 * How every realm's node here says each of `sessions` stands, an
	 * end told only by the rules a node watches a session leave by, or
	 * why no word of theirs is read.
	 */
	readonly node: (
		sessions: readonly string[],
	) => Promise<ReadonlyMap<string, Standing> | string>;
	/**
	 * What the hyphae read on this machine say of `trees`, or why
	 * their word isn't read. Asked only once `node` has answered how
	 * their sessions stand.
	 */
	readonly hyphae: (trees: readonly CarriedAsked[]) => Promise<HyphaeWord>;
	/** Writes a line to the sweep's log. */
	readonly log?: (line: Record<string, unknown>) => void;
	/** Waits between two takes, as the sweep's own takes are paced. */
	readonly between?: () => Promise<void>;
	/** What the sweep stands down for now, or nothing. */
	readonly standsDownFor?: () => Promise<string | undefined>;
	/** Writes `line` to the Journey of the hypha at `dir`. */
	readonly journal?: (dir: string, line: string) => void;
	/**
	 * Notes `checkout` as one whose repository holds a ref that keeps a
	 * tree's work, so the sweep's taking of kept work reads it there
	 * when the ref's days are up. Asked before a tree's work is put
	 * aside there, where a throw keeps the tree with nothing put
	 * aside, and again once it is.
	 */
	readonly asides?: (checkout: string) => void;
	/** Where the list of trees first listed is kept; the work state folder by default. */
	readonly listedAt?: string;
	/** Where this pass's lock is made; the work state folder by default. */
	readonly lockAt?: string;
	/** The folder of the work tool's records. */
	readonly records?: string;
	readonly sight?: CarriedSight;
}

/** One tree as the pass judged it. */
interface Row {
	readonly path: string;
	readonly sessions: readonly string[];
	/** The hyphae its sessions are of, for their Journeys. */
	readonly hyphae: readonly HyphaOfCarried[];
	readonly bytes: number;
	readonly more: boolean;
	/** Why it stays, or nothing where it would go. */
	readonly stays?: string;
	/** Why its sessions are over, where they are. */
	readonly over?: string;
	/** The work it holds that its remote lacks, put aside before it goes. */
	readonly holds?: string;
}

/** The hyphae's word where no tree names a session to ask them of. */
const NO_HYPHAE: HyphaeSaid = {
	naming: () => [],
	listing: () => [],
	present: new Set(),
};

/** What the commit that keeps a tree's work says kept the tree until then. */
const KEEP_WHY =
	"a carry brought it for sessions that have since ended, and it held work no remote had";

/** How a pass takes the tree of `row`, which it would take. */
function goes({ holds }: Pick<Row, "holds">): string {
	return holds === undefined
		? "by `git worktree remove` in its checkout, unforced, its branch left there"
		: `its work put aside first (${holds}) as a commit under refs/pi-aside/ in its checkout, kept ${KEPT_DAYS}, and then by \`git worktree remove\` there, forced only where that commit holds a file of it, its branch left there`;
}

/** What keeps a tree's work, as a line says it after «its» or «Its». */
function keptSaid({ ref, commit, checkout, files }: KeptAside): string {
	return `work is put aside as ${ref}, the commit ${commit}, in ${checkout}, kept ${KEPT_DAYS} there, ${count(files, "file")} of it unlike the commit it stood at`;
}

/** `text` ending on one full stop. */
const stopped = (text: string): string => `${text.replace(/\.+$/, "")}.`;

/** What opens every line said of one tree. */
function named({ path, bytes, more }: Row): string {
	return `carried tree ${path} (${more ? "at least " : ""}${megabytes(bytes)} MB)`;
}

/** The line of counts a pass ends on. */
function counted(rows: readonly Row[], taken: number | undefined): string {
	if (rows.length === 0) {
		return "carried trees: this machine holds no tree a carry brought.";
	}
	const bytes = rows.reduce((sum, row) => sum + row.bytes, 0);
	const stay = rows.filter((row) => row.stays !== undefined).length;
	const did =
		taken === undefined
			? `a pass would release ${rows.length - stay}, each a day after its first listing`
			: `this pass released ${taken}`;
	return `carried trees: this machine holds ${count(rows.length, "tree")} a carry brought, ${megabytes(bytes)} MB (${bytes} bytes) counted: ${did}, and ${stay} ${verb(stay, "stays", "stay")}, said above with why.`;
}

/** Says why no tree was taken, and what a pass waits on. */
function tookNone(asking: CarriedAsking, none: string, once: string): void {
	asking.tell(
		`carried trees: this machine took none, since ${none}; a pass once ${once} judges them.`,
	);
}

/**
 * What the pass judges every folder by, read once: the node's word,
 * the hyphae's and the git it runs; or nothing, said, where one of
 * them isn't read.
 */
async function wordsFor(
	asking: CarriedAsking,
	dir: string,
	folders: readonly Folder[],
): Promise<Words | undefined> {
	const { sight = {} } = asking;
	const seesAll =
		sight.seesAll ??
		(async () => (await seesEveryProcess()) && (await listsFirstProcess()));
	if (!(await seesAll())) {
		tookNone(
			asking,
			"this sweep doesn't see every process of the machine, so it can't say who stands in a tree or whether a holder has gone",
			"run from the machine's own pid namespace",
		);
		return undefined;
	}
	// Its clock bounds a git that stalls, not one that works: a removal
	// stopped part way leaves a tree with files gone.
	const ran: GiveBackGit = sight.git ?? {
		exec: spawnExec({ timeoutMs: GIVE_BACK_GIT_MS, whileWorking: true }),
		fenced: false,
	};
	const asked = folders.map((folder) => ({
		path: folder.path,
		sessions: sessionsNamed(folder),
	}));
	const sessions = [...new Set(asked.flatMap((one) => one.sessions))];
	// A node is asked of sessions, and trees that name none stay, each
	// said, by no word of a node's or a hypha's.
	if (sessions.length === 0) {
		return { dir, node: new Map(), hyphae: NO_HYPHAE, ran, sight };
	}
	const node = await asking.node(sessions);
	if (typeof node === "string") {
		tookNone(
			asking,
			`its node's word wasn't read: ${node}`,
			"the node answers",
		);
		return undefined;
	}
	const hyphae = await asking.hyphae(asked);
	if ("none" in hyphae) {
		tookNone(asking, hyphae.none, hyphae.once);
		return undefined;
	}
	return { dir, node, hyphae, ran, sight };
}

/**
 * The node's word and the hyphae's of `folder` alone, asked again as
 * its tree is about to go, laid over `words`; or why one isn't read.
 * A pass judges and measures every tree before it takes one, and
 * paces its takes, so the words it began with may be minutes old: a
 * session carried back since stands by the node's word now.
 */
async function wordsAgain(
	asking: CarriedAsking,
	words: Words,
	folder: Folder,
): Promise<Words | string> {
	const sessions = sessionsNamed(folder);
	const node = await asking.node(sessions);
	if (typeof node === "string") {
		return `its node's word wasn't read again before its removal: ${node}`;
	}
	const hyphae = await asking.hyphae([{ path: folder.path, sessions }]);
	if ("none" in hyphae) {
		return `the hyphae weren't read again before its removal: ${hyphae.none}`;
	}
	return { ...words, node, hyphae };
}

/**
 * Put back the records a pass of this kind left marked as going when
 * it was stopped as it removed a tree: by its unit's clock, a kill or
 * the machine going down. Such a mark keeps the record's sessions
 * off it, so the session's return doesn't find its tree by it, and
 * nothing else ends a mark on a carry's record. Where the folder
 * stands its records read again as they did before the mark, the
 * index a keep of its work had staged is put back, and the tree is
 * judged afresh; where it went, they are forgotten. Only marks made
 * under this pass's lock, by a process that runs no more.
 */
async function marksEnded(asking: CarriedAsking, dir: string): Promise<void> {
	const { tell, log = () => undefined } = asking;
	const at = asking.lockAt ?? join(stateDir("work"), PASS_LOCK);
	const records = recordsIn(dir);
	if (typeof records === "string") return;
	const stoppedAt = new Map<string, HeldTree>();
	for (const tree of records) {
		const { going } = tree;
		if (going?.lock?.path !== at) continue;
		const pid: unknown = going.by?.pid;
		// One that names no remover is no mark of this pass's making.
		if (typeof pid !== "number" || lockRuns(going.lock, pid)) continue;
		stoppedAt.set(tree.path, tree);
	}
	if (stoppedAt.size === 0) return;
	const held = removalLock(at);
	// Another pass of this kind runs, and ends them itself.
	if (held === undefined) return;
	try {
		const memory = createTreeMemory(dir);
		for (const [path, tree] of stoppedAt) {
			const under = tree.going?.lock;
			const stands = existsSync(path);
			try {
				const end = await memory.endGoing(
					tree,
					stands,
					under,
					undefined,
					stands,
				);
				// A pass stopped as it kept the tree's work left that work
				// staged, which keeps every later keep of it off.
				const unstaged = stands ? stoppedKeepUndone(path) : undefined;
				log({
					carriedTreeMarkEnded: path,
					stands,
					end,
					...(unstaged === undefined ? {} : { unstaged }),
				});
				const left: Record<typeof end, string> = {
					cleared:
						"so its records read again as they did before it, and it is judged afresh",
					forgotten: "which has gone, so its records are forgotten",
					stopped:
						"and its records don't say whom they named before it, so they still say a removal is under way",
					unmarked: "and its records carry that mark no more",
				};
				tell(
					`carried tree ${path}: a pass was stopped as it removed this tree, ${left[end]}${unstaged === undefined ? "" : `; ${unstaged}`}.`,
				);
			} catch (error) {
				tell(
					`carried tree ${path}: a pass was stopped as it removed this tree, and its records still say a removal is under way, since ending that failed: ${oneLine(messageOf(error))}.`,
				);
			}
		}
	} finally {
		held.end();
	}
}

/**
 * One pass: list each tree a carry brought and, unless asked only to
 * list, release those listed a day before whose every session is over
 * and that hold nothing their remote lacks.
 */
export async function carriedTreesPass(asking: CarriedAsking): Promise<void> {
	const { tell, listOnly, sight = {} } = asking;
	const dir = asking.records ?? treeRecordDir();
	// Whatever is asked for or written after this keeps a tree: by the
	// machine's own clock, which dates a record's file. Taken before
	// anything is read, since a take judges by what the pass read.
	const since = Date.now();
	if (!listOnly) await marksEnded(asking, dir);
	const records = recordsIn(dir);
	if (typeof records === "string") {
		tookNone(asking, records, "that record reads");
		return;
	}
	const folders = carriedFolders(records);
	if (folders.length === 0) {
		tell(counted([], undefined));
		return;
	}
	const words = await wordsFor(asking, dir, folders);
	if (words === undefined) return;
	// The whole of a tree is walked only for a list somebody asked for:
	// an hourly pass counts as far as the sweep's other counts do.
	const most = listOnly
		? Number.POSITIVE_INFINITY
		: SWEEP_NUMBERS.countedEntries;
	const rows: Row[] = [];
	for (const folder of folders) {
		const judged = await judge(folder, words);
		const held = await (sight.measured ?? measured)(folder.path, most);
		rows.push({
			path: folder.path,
			sessions: sessionsNamed(folder),
			hyphae: "over" in judged ? judged.hyphae : [],
			bytes: held.bytes,
			more: held.more,
			...judged,
		});
	}
	for (const row of rows.filter((one) => one.stays !== undefined)) {
		tell(stopped(`${named(row)}: stays, since ${row.stays}`));
	}
	const would = rows.filter((one) => one.stays === undefined);
	if (listOnly) {
		for (const row of would) {
			tell(
				`${named(row)}: would be released, ${goes(row)}, since ${row.over}.`,
			);
		}
		tell(counted(rows, undefined));
		return;
	}
	const now = sight.now?.() ?? Date.now();
	const file = asking.listedAt ?? join(stateDir("work"), LISTED_FILE);
	const before = listedBefore(file);
	const listed = new Map(
		would.map((row) => [row.path, before.get(row.path) ?? now]),
	);
	const unkept = keepListed(file, listed);
	if (unkept !== undefined) {
		tookNone(
			asking,
			`the list of what it would release couldn't be written at ${file}: ${unkept}`,
			"that is mended",
		);
		return;
	}
	const due = would.filter((row) => listedADay(listed, row.path, now));
	for (const row of would.filter((one) => !due.includes(one))) {
		tell(
			`${named(row)}: listed now and left standing, since ${row.over}; a pass a day after its first listing releases it, ${goes(row)}, where it reads the same then.`,
		);
	}
	const { taken, kept, stoodDown } = await take(
		asking,
		due,
		words,
		since,
		listed,
	);
	for (const path of taken) listed.delete(path);
	// One left standing is asked again a day on, not at every pass.
	for (const path of kept) listed.set(path, now);
	if (taken.length + kept.length > 0) keepListed(file, listed);
	tell(counted(rows, taken.length));
	if (stoodDown !== undefined) {
		const left = due.length - stoodDown.reached;
		tell(
			`carried trees: this machine stood down for ${stoodDown.why} with ${count(left, "tree")} still to release; a pass after it releases the rest.`,
		);
	}
}

/**
 * Give the tree of `row` back, judged afresh from records read again
 * and the node's and hyphae's words asked again, its records marked
 * going under `lock` while git removes it, unless any was asked for
 * or written after `since`, when the pass began: why it stays, or
 * nothing once it has gone. Work it holds that its remote lacks is
 * put aside first, where nothing of it changed since `first`, its
 * first listing: `keep` notes its checkout before that, and is
 * told what keeps it before the tree is touched.
 */
async function released(
	asking: CarriedAsking,
	row: Row,
	words: Words,
	lock: RemovalLock,
	since: number,
	first: number,
	keep: Pick<KeepFirst, "begins" | "kept">,
): Promise<string | undefined> {
	const { dir, ran } = words;
	const records = recordsIn(dir);
	if (typeof records === "string") return records;
	const real = resolvedPath(row.path);
	const folder = carriedFolders(records).find(
		(one) => resolvedPath(one.path) === real,
	);
	if (folder === undefined) {
		return "no record of a carry's names it any more";
	}
	const now = await wordsAgain(asking, words, folder);
	if (typeof now === "string") return now;
	const judged = await judge(folder, now);
	if ("stays" in judged) return judged.stays;
	const memory = createTreeMemory(dir);
	const before = await memory.holdWhileUnasked(row.path, lock, since);
	if (before === undefined) {
		return "its records changed since the pass looked: a session asked for it or filed it again, or a removal of it began";
	}
	// A guard of this take's own, so what it kept from running is said
	// of this tree.
	const own = noneOfTheirs(ran);
	let why: string | undefined;
	try {
		why = await givenBack(row.path, own.ran, dir, {
			linkedOnly: true,
			keepFirst: {
				why: KEEP_WHY,
				stillSince: first,
				now: words.sight.now?.() ?? Date.now(),
				...keep,
			},
		});
		if (why !== undefined) why = own.said(why);
	} catch (error) {
		why = `its removal failed: ${oneLine(messageOf(error))}`;
	}
	try {
		// One left standing has its records read again as they did
		// before the mark, so its session's return finds it by them: a
		// mark left stopped on a carry's record is ended by nothing. Git
		// refuses to remove a worktree before it touches it; one stopped
		// as it removed is said so by the line that keeps it.
		await memory.endGoing(before, why !== undefined, lock, undefined, true);
	} catch (error) {
		const unended = `its record still says a removal of it is under way, since ending that failed: ${oneLine(messageOf(error))}`;
		return why === undefined ? undefined : `${why}; ${unended}`;
	}
	return why;
}

/**
 * Release each tree in `due`, paced and stopped as the sweeper says,
 * logging each as it is asked and as it ends. Answers the trees that
 * went, those asked after that stay, and what the pass stood down for
 * with how many it had reached. `listed` says when each was first
 * listed, since when nothing of a tree's work may have changed for
 * it to be put aside.
 */
async function take(
	asking: CarriedAsking,
	due: readonly Row[],
	words: Words,
	since: number,
	listed: ReadonlyMap<string, number>,
): Promise<{
	taken: string[];
	kept: string[];
	stoodDown?: { why: string; reached: number };
}> {
	const { tell, log = () => undefined, between, standsDownFor } = asking;
	const journal = asking.journal ?? appendJourneyByPath;
	const taken: string[] = [];
	const kept: string[] = [];
	if (due.length === 0) return { taken, kept };
	const held = removalLock(asking.lockAt ?? join(stateDir("work"), PASS_LOCK));
	if (held === undefined) {
		tell(
			"carried trees: this machine took none this pass, since another pass of this kind holds its lock; a pass after that one ends releases them.",
		);
		return { taken, kept };
	}
	let reached = 0;
	let stoodDown: { why: string; reached: number } | undefined;
	try {
		for (const row of due) {
			const down = await standsDownFor?.();
			if (down !== undefined) {
				stoodDown = { why: down, reached };
				break;
			}
			if (reached > 0) await between?.();
			reached += 1;
			// Written down before it goes.
			log({
				carriedTreeAsked: row.path,
				sessions: row.sessions,
				why: row.over,
				bytes: row.bytes,
			});
			let why: string | undefined;
			// Written inside the release, which the compiler doesn't follow.
			const done: { aside?: KeptAside } = {};
			// Said and logged as its checkout reads it back, before the
			// tree is touched: whatever follows, the line names the ref.
			const keptAs = (put: KeptAside): void => {
				done.aside = put;
				log({ carriedTreeKeptFirst: row.path, ...put });
				tell(`${named(row)}: its ${keptSaid(put)}.`);
				try {
					asking.asides?.(put.checkout);
				} catch (error) {
					// Noted before the keep too, so that note most likely stands.
					tell(
						`carried tree ${row.path}: ${put.checkout} couldn't be noted again as holding that ref: ${oneLine(messageOf(error))}.`,
					);
				}
			};
			try {
				why = await released(
					asking,
					row,
					words,
					held.lock,
					since,
					// One never listed lay still since no moment, so none of
					// its work is put aside and it stands.
					listed.get(row.path) ?? Number.NEGATIVE_INFINITY,
					// A throw of the note's keeps the tree, nothing put aside.
					{ begins: (one) => asking.asides?.(one), kept: keptAs },
				);
			} catch (error) {
				why = `it couldn't be judged or held for its removal: ${oneLine(messageOf(error))}`;
			}
			if (why !== undefined) {
				kept.push(row.path);
				log({ carriedTreeKept: row.path, why });
				tell(stopped(`${named(row)}: stays, since ${why}`));
				continue;
			}
			taken.push(row.path);
			log({ carriedTreeReleased: row.path, sessions: row.sessions });
			tell(`${named(row)}: released.`);
			const where =
				done.aside === undefined
					? ""
					: ` Its ${keptSaid(done.aside)}: \`git -C ${done.aside.checkout} show -s ${done.aside.ref}\` says how it is brought back.`;
			for (const hypha of row.hyphae) {
				// The tree has gone and is said: a Journey that can't be
				// written, as of a hypha removed since, stops no other take.
				try {
					journal(
						hypha.dir,
						`The machine's sweep gave back the carried tree at ${row.path}, since ${row.over}.${where}`,
					);
				} catch (error) {
					tell(
						`carried tree ${row.path}: its release couldn't be written to the Journey of ${hypha.id}: ${oneLine(messageOf(error))}.`,
					);
				}
			}
		}
	} finally {
		held.end();
	}
	return { taken, kept, ...(stoodDown === undefined ? {} : { stoodDown }) };
}
