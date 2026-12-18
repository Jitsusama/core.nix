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
 *   that does is sealed, or has had no live cell on any machine for
 *   seven days, as the pass over ended hyphae's trees judges that
 *   (`extensions/quest-workflow/sessions/ended-trees-swept.ts`). One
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
 * - It lies where its record says an arrival made it, and holds
 *   nothing its remote lacks, as a hypha's sealing judges that and by
 *   the same code: nothing uncommitted or never added, no commit of
 *   its HEAD or of a ref git keeps for it alone that no remote's
 *   branch holds, nothing under way in its git folder, no file a
 *   status passes by. Its branch, its stash and every other ref lie
 *   in its checkout and stay there.
 *
 * It goes by `git worktree remove` in its checkout, unforced, and by
 * no other road; its record is forgotten once its folder is gone.
 * While that runs its records are marked going under this pass's own
 * lock, as the tree sweep marks a tree it removes (`memory.ts`), and
 * are marked only where none was asked for or written since the pass
 * read them: a session that asks for the tree meanwhile waits, and
 * one that took it up first keeps it.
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
 * Known wrong: what git ignores in a tree goes with it unsaid. A
 * remote-tracking ref is the tree's own word of what a remote holds,
 * so a branch a remote dropped since the last fetch reads as held,
 * and no remote is asked. A machine with no `/proc`, as a Mac, takes
 * none. A machine that was off past a tree's day takes it at its
 * first pass back. A session reopened after its tree went finds no
 * tree, and cuts or is carried one afresh.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { messageOf } from "../../internal/carry/message.ts";
import { stateDir } from "../../internal/paths.ts";
import {
	holderStanding,
	type TickFacts,
	tickFacts,
} from "../../internal/process-ticks.ts";
import { appendJourneyByPath } from "../../internal/quest/documents/append-journey.ts";
import {
	GIVE_BACK_GIT_MS,
	type GiveBackGit,
	givenBack,
	wouldStand,
} from "../../internal/quest/workspace/carried-here.ts";
import { isRecord } from "../../internal/record.ts";
import { doorOf } from "../../internal/room/lane-aside-door.ts";
import { CARRIED, treeRecordDir } from "../../internal/work-records.ts";
import { oneLine } from "../../mesh/one-line.ts";
import { count, verb } from "../../ui/count.ts";
import { type Exec, spawnExec } from "../exec/index.ts";
import { isOwner } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";
import { listsFirstProcess, seesEveryProcess } from "./busy-among.ts";
import { resolvedPath } from "./in-use.ts";
import { keepListed, listedADay, listedBefore } from "./listed-first.ts";
import { createTreeMemory } from "./memory.ts";
import type { Standing } from "./node-stands.ts";
import { IN_USE, treeUse, USE_UNKNOWN } from "./reclaim.ts";
import { type Measured, measured, megabytes } from "./set-aside/folders.ts";
import { type RemovalLock, removalLock } from "./sweep-lock.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";

/** The file, in the work state folder, of the trees listed and when each first was. */
const LISTED_FILE = "carried-trees-listed.json";

/** The lock, in the work state folder, this pass's removals run under. */
const PASS_LOCK = "carried-trees.lock";

/** A carried tree as the hyphae are asked after it. */
export interface CarriedAsked {
	readonly path: string;
	/** The sessions its records name. */
	readonly sessions: readonly string[];
}

/** A hypha a carried tree is of. */
export interface HyphaOfCarried {
	readonly id: string;
	/** Its folder, where its Journey is written. */
	readonly dir: string;
	/** Why nobody will come back to it, as "is sealed" says, where nobody will. */
	readonly ended?: string;
}

/** What the hyphae read on this machine say of the trees asked after. */
export interface HyphaeSaid {
	/** The hyphae whose records name `session`. */
	readonly naming: (session: string) => readonly HyphaOfCarried[];
	/** The hyphae that list the folder at `path` among their trees here. */
	readonly listing: (path: string) => readonly HyphaOfCarried[];
	/** The sessions a cell present on this machine's mesh runs as. */
	readonly present: ReadonlySet<string>;
}

/** The hyphae's word, or why it isn't read and what a pass waits on. */
export type HyphaeWord =
	| HyphaeSaid
	| { readonly none: string; readonly once: string };

/** What the pass reads of the machine; each left out is the machine's own. */
export interface CarriedSight {
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
	/** Whether this process sees every process of the machine. */
	readonly seesAll?: () => Promise<boolean>;
	/** Which of `paths` something works in, or nothing where it can't be said. */
	readonly busy?: (
		paths: readonly string[],
	) => Promise<ReadonlySet<string> | undefined>;
	/** The machine's account of its processes. */
	readonly facts?: TickFacts;
	/**
	 * The git a tree is read and removed by. The pass's own runs as the
	 * person, in no fence: it takes none unless it sees every process
	 * of the machine, which nothing inside a fence does.
	 */
	readonly git?: GiveBackGit;
	/** A git that runs in no repository, for the door's reading. */
	readonly inNone?: Exec;
	/** What the folder at `path` holds, walking `most` entries at most. */
	readonly measured?: (path: string, most: number) => Promise<Measured>;
}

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
	 * What the hyphae read on this machine say of `trees`. Asked only
	 * once `node` has answered how their sessions stand, so whoever
	 * answers needn't ask again whether the node is there: a sweep the
	 * machine's timer runs stands in no session's hold, and a node
	 * lists its sessions to none that doesn't.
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
	/** Where the list of trees first listed is kept; the work state folder by default. */
	readonly listedAt?: string;
	/** Where this pass's lock is made; the work state folder by default. */
	readonly lockAt?: string;
	/** The folder of the work tool's records. */
	readonly records?: string;
	readonly sight?: CarriedSight;
}

/** A folder a carry's record names, with every record that names it. */
interface Folder {
	/** As its records name it. */
	readonly path: string;
	readonly records: readonly HeldTree[];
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
}

/** What judging one folder found: why it stays, or why its sessions are over. */
type Judged =
	| { readonly stays: string }
	| { readonly over: string; readonly hyphae: readonly HyphaOfCarried[] };

/** What a pass read once and judges every folder by. */
interface Words {
	readonly dir: string;
	readonly node: ReadonlyMap<string, Standing>;
	readonly hyphae: HyphaeSaid;
	readonly ran: GiveBackGit;
	readonly sight: CarriedSight;
}

/** The hyphae's word where no tree names a session to ask them of. */
const NO_HYPHAE: HyphaeSaid = {
	naming: () => [],
	listing: () => [],
	present: new Set(),
};

/** How a pass takes a tree it would take. */
const GOES =
	"by `git worktree remove` in its checkout, unforced, its branch left there";

/** `text` ending on one full stop. */
const stopped = (text: string): string => `${text.replace(/\.+$/, "")}.`;

/** The sessions a record names, or nothing where it names them unsoundly. */
function sessionsOf(tree: HeldTree): string[] | undefined {
	const named: unknown = tree.sessions;
	if (named === undefined) return [];
	if (!Array.isArray(named)) return undefined;
	return named.every((one): one is string => typeof one === "string")
		? named
		: undefined;
}

/**
 * Every record in `dir`, read strictly and changing nothing, or why
 * they aren't all read: a record that won't read may name a session
 * on a tree, so no tree goes while one doesn't.
 */
function recordsIn(dir: string): HeldTree[] | string {
	let names: string[];
	try {
		names = existsSync(dir) ? readdirSync(dir) : [];
	} catch (error) {
		return `the work tool's records at ${dir} couldn't be listed: ${oneLine(messageOf(error))}`;
	}
	const read: HeldTree[] = [];
	for (const name of names.filter((one) => one.endsWith(".json"))) {
		const unread = `the work tool's record ${name} couldn't be read, and it may name a session on a tree`;
		let said: unknown;
		try {
			said = JSON.parse(readFileSync(join(dir, name), "utf8"));
		} catch {
			// Half written, gone since the listing or not to be read: any
			// of them leaves a record unread.
			return unread;
		}
		if (
			!isRecord(said) ||
			typeof said.path !== "string" ||
			typeof said.providerId !== "string" ||
			!isRecord(said.identity) ||
			typeof said.identity.key !== "string"
		) {
			return unread;
		}
		read.push(said as unknown as HeldTree);
	}
	return read;
}

/**
 * The folders that stand which a carry's record names, each with
 * every record that names it, whoever wrote it.
 */
function carriedFolders(records: readonly HeldTree[]): Folder[] {
	const at = new Map<string, HeldTree[]>();
	for (const tree of records) {
		const real = resolvedPath(tree.path);
		at.set(real, [...(at.get(real) ?? []), tree]);
	}
	return [...at.values()].flatMap((named) => {
		const carried = named.find((tree) => tree.providerId === CARRIED);
		// A record of a folder gone is the work tool's to drop.
		return carried !== undefined && existsSync(carried.path)
			? [{ path: carried.path, records: named }]
			: [];
	});
}

/** Every session the records of `folder` name, each once; none where one names them unsoundly. */
function sessionsNamed(folder: Folder): string[] {
	return [...new Set(folder.records.flatMap((tree) => sessionsOf(tree) ?? []))];
}

/** How the node's word of a session reads in a line. */
function nodeSaid(session: string, standing: Standing): string {
	const words: Record<Standing, string> = {
		runs: "runs",
		parked: "is parked",
		carried: "was carried on from here",
		ended: "ended",
		unknown: "",
	};
	return standing === "unknown"
		? `the node says nothing of session ${session}`
		: `the node says session ${session} ${words[standing]}`;
}

/** Why a hypha not ended keeps a tree, said after what it is to the tree. */
const NOT_ENDED =
	"has a cell present, or is neither sealed nor seven days without a live cell";

/**
 * Whether every session the records of `folder` name is over, by the
 * node's word and the hyphae's: why, or why the tree stays.
 */
function sessionsOver(folder: Folder, words: Words): Judged {
	if (folder.records.some((tree) => sessionsOf(tree) === undefined)) {
		return { stays: "a record of it names its sessions in no way read here" };
	}
	const sessions = sessionsNamed(folder);
	if (sessions.length === 0) {
		return {
			stays: "its records name no session, so nothing says whose it was",
		};
	}
	const listing = words.hyphae.listing(folder.path);
	const lists = listing.find((one) => one.ended === undefined);
	if (lists !== undefined) {
		return {
			stays: `the hypha ${lists.id} lists it among its trees, and ${NOT_ENDED}`,
		};
	}
	const hyphae = new Map(listing.map((one) => [one.id, one]));
	let byHypha = false;
	for (const session of sessions) {
		if (words.hyphae.present.has(session)) {
			return {
				stays: `a cell present on this machine's mesh runs as session ${session}`,
			};
		}
		const standing = words.node.get(session) ?? "unknown";
		const naming = words.hyphae.naming(session);
		for (const one of naming) hyphae.set(one.id, one);
		if (standing === "ended") continue;
		const said = nodeSaid(session, standing);
		if (standing === "runs" || standing === "parked") return { stays: said };
		if (naming.length === 0) {
			return { stays: `${said}, and no hypha read here names it` };
		}
		const live = naming.find((one) => one.ended === undefined);
		if (live !== undefined) {
			return { stays: `${said}, and its hypha ${live.id} ${NOT_ENDED}` };
		}
		byHypha = true;
	}
	const ended = [...hyphae.values()]
		.filter((one) => one.ended !== undefined)
		.map((one) => `${one.id}, which ${one.ended}`);
	return {
		over: byHypha
			? `every session its records name ended by the node's word or is of a hypha nobody will come back to (${ended.join("; ")})`
			: "every session its records name ended, by the node's word",
		hyphae: [...hyphae.values()],
	};
}

/**
 * Why a process a record of `folder` names keeps it, or nothing where
 * each has gone: read as whoever frees what a record holds reads one,
 * so a holder that can't be proved gone stands.
 */
async function holderKeeps(
	folder: Folder,
	facts: TickFacts,
): Promise<string | undefined> {
	for (const tree of folder.records) {
		const owners: unknown = tree.owners;
		if (owners === undefined) continue;
		if (!Array.isArray(owners) || !owners.every(isOwner)) {
			return "a record of it names its holders in no way read here";
		}
		for (const owner of owners) {
			// Asked as one that frees: never ended on a guess.
			const standing = await holderStanding(owner, facts, () => undefined);
			if (standing === "gone") continue;
			const space: unknown = (owner as { pidSpace?: unknown }).pidSpace;
			const where = typeof space === "string" ? `, counted in ${space},` : "";
			return `a record of it names a holder, pid ${owner.pid}${where} that ${standing === "running" ? "still runs" : "can't be proved gone"}`;
		}
	}
	return undefined;
}

/**
 * Why the tree at `path` stays by what git and its files say, the
 * door first, or nothing where it is a worktree that holds nothing
 * its remote lacks.
 */
async function gitKeeps(
	path: string,
	{ dir, ran, sight }: Words,
): Promise<string | undefined> {
	const inNone =
		sight.inNone ?? spawnExec({ cwd: "/", timeoutMs: GIVE_BACK_GIT_MS });
	const real = resolvedPath(path);
	const door = await doorOf(inNone, path, [
		...new Set([join(path, ".git"), join(real, ".git")]),
	]);
	if ("shut" in door) return `no git of the sweep reads it: ${door.shut}`;
	if (!door.linked || door.bare) {
		return "it is a repository of its own, not a worktree, and this pass removes nothing whole";
	}
	return wouldStand(path, ran, dir);
}

/** Why `folder` stays, or why its sessions are over, judged whole. */
async function judge(folder: Folder, words: Words): Promise<Judged> {
	const { sight } = words;
	if (folder.records.some((tree) => tree.going !== undefined)) {
		return { stays: "a removal of it is under way" };
	}
	if (folder.records.some((tree) => tree.path !== folder.path)) {
		return { stays: "its records name it by more than one path" };
	}
	const over = sessionsOver(folder, words);
	if ("stays" in over) return over;
	const held = await holderKeeps(folder, sight.facts ?? tickFacts);
	if (held !== undefined) return { stays: held };
	const real = resolvedPath(folder.path);
	const busy = await (sight.busy ?? treeUse)([real]);
	if (busy === undefined) return { stays: USE_UNKNOWN };
	if (busy.has(real)) return { stays: IN_USE };
	const kept = await gitKeeps(folder.path, words);
	return kept === undefined ? over : { stays: kept };
}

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
	const ran: GiveBackGit = sight.git ?? {
		exec: spawnExec({ timeoutMs: GIVE_BACK_GIT_MS }),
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
 * One pass: list each tree a carry brought and, unless asked only to
 * list, release those listed a day before whose every session is over
 * and that hold nothing their remote lacks.
 */
export async function carriedTreesPass(asking: CarriedAsking): Promise<void> {
	const { tell, listOnly, sight = {} } = asking;
	const dir = asking.records ?? treeRecordDir();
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
			tell(`${named(row)}: would be released, ${GOES}, since ${row.over}.`);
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
			`${named(row)}: listed now and left standing, since ${row.over}; a pass a day after its first listing releases it, ${GOES}, where it reads the same then.`,
		);
	}
	const { taken, kept, stoodDown } = await take(asking, due, words);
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
 * Give the tree of `row` back, judged afresh from records read again,
 * its records marked going under `lock` while git removes it: why it
 * stays, or nothing once it has gone.
 */
async function released(
	row: Row,
	words: Words,
	lock: RemovalLock,
): Promise<string | undefined> {
	const { dir, ran } = words;
	// Whatever is asked for or written after this keeps the tree: by
	// the machine's own clock, which dates a record's file.
	const since = Date.now();
	const records = recordsIn(dir);
	if (typeof records === "string") return records;
	const real = resolvedPath(row.path);
	const folder = carriedFolders(records).find(
		(one) => resolvedPath(one.path) === real,
	);
	if (folder === undefined) {
		return "no record of a carry's names it any more";
	}
	const judged = await judge(folder, words);
	if ("stays" in judged) return judged.stays;
	const memory = createTreeMemory(dir);
	const before = await memory.holdWhileUnasked(row.path, lock, since);
	if (before === undefined) {
		return "its records changed since the pass looked: a session asked for it or filed it again, or a removal of it began";
	}
	let why: string | undefined;
	try {
		why = await givenBack(row.path, ran, dir, { linkedOnly: true });
	} catch (error) {
		why = `its removal failed: ${oneLine(messageOf(error))}`;
	}
	try {
		// One left standing is whole: git removes a worktree or leaves
		// it, and its records read again as they did before the mark.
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
 * with how many it had reached.
 */
async function take(
	asking: CarriedAsking,
	due: readonly Row[],
	words: Words,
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
			try {
				why = await released(row, words, held.lock);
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
			for (const hypha of row.hyphae) {
				journal(
					hypha.dir,
					`The machine's sweep gave back the carried tree at ${row.path}, since ${row.over}.`,
				);
			}
			tell(`${named(row)}: released.`);
		}
	} finally {
		held.end();
	}
	return { taken, kept, ...(stoodDown === undefined ? {} : { stoodDown }) };
}
