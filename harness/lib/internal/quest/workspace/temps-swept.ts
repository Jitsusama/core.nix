/**
 * The machine's sweep of the temporary folders of hyphae that are
 * sealed, run by the sweeper outside every host
 * (`scripts/pi-sweep-temps.ts`).
 *
 * Where a machine keeps hyphae's temporary folders apart from their
 * scratches (workspace-root.ts), a hypha's goes with its own seal, on
 * the machine that seals it
 * (`extensions/quest-workflow/verbs/scratch-removal.ts`), or at its
 * node's ask of the scratch once the hypha has ended at both ends of
 * a link (`lib/internal/carry/shed-ended.ts`). A hypha sealed from
 * another machine whose scratch here was gone already, or whose
 * folder was made again or only listed at that ask, left it for
 * good: on 18 December 2026 one cloud machine held 93 such folders,
 * 57.5 GiB, one sealed hypha's alone 9.5 GiB after its seal.
 *
 * So this pass lists the folders under the one temporary folders lie
 * apart in and takes a hypha's where all of these hold:
 *
 * - the hypha's record on this machine says it is sealed, autolysed
 *   or regressed, read with every other hypha's as the sweep reads
 *   them, and read again as its node reads it as the folder goes;
 * - no session of the hypha runs on this machine, may run or is
 *   parked, by the session records of every realm here and by a
 *   park's marker of any boot, and its node says of none of them
 *   that it runs or is parked, asked of every sealed hypha's as the
 *   pass begins and again of this hypha's alone, as its records
 *   name them then, once its folder is looked through to go;
 * - nothing stands in a tree its record names whose folder is on
 *   this machine, whichever machine the record says, by the
 *   machine's records, hosts and processes, as a tree's release asks
 *   before a provider is told its work has ended;
 * - no carry of a session of it from this machine is owed a settle,
 *   whose done file its scratch holds and which reads what the carry
 *   left (`lib/internal/carry/left-unsettled.ts`);
 * - nothing in it, the folder itself among it, was written within a
 *   day ({@link TEMP_QUIET_MS});
 * - and what an ask's taking of it keeps to (`shed-ended.ts`), which
 *   does the taking: no process works in it, or in its scratch
 *   under any root this machine keeps scratches under, or has a
 *   file open there, and its going is written in the machine's
 *   record first.
 *
 * Each folder is judged just before it goes, never all before any,
 * and what stands the sweep down is asked before each. A machine's
 * first pass that would take one lists each with its bytes and takes
 * none ({@link SWEPT_LISTED}); the pass after takes what reads the
 * same then. A first pass that stood down before it judged every
 * folder lists again.
 *
 * A folder of a hypha that is not sealed is never taken, however
 * old, and neither is one whose hypha has no record here. Where the
 * hyphae can't all be read, a realm may go unnamed, the run is told
 * no store the scratches lie in, where a carry's record is read, or
 * the node gives no word of how sessions stand, the pass takes
 * nothing and says so; a folder whose node gives no word as it is
 * to go stays, said with why, and the pass goes on to the next.
 * The node is asked of one id no session bears beside the rest, each
 * time, so a node that says nothing is told from one with nothing
 * to say.
 *
 * The node is asked again since a pass may run long, five minutes a
 * folder twice over: as the pass first landed, on 18 December 2026,
 * it asked once as it began, so the node's word of a session that
 * started or was parked after that kept no folder. A word that is
 * waited on can't be asked at each look as a park's marker is, so
 * it is asked once the taking has looked the folder through, before
 * the record, the markers and who works there are read for the last
 * time.
 *
 * No link is followed. The folder of them is read only where it is a
 * folder itself, a hypha's only where it is a folder itself and named
 * by a hypha's id, and what a folder holds is looked at by `lstat`
 * and removed through the folder held open, by the name alone. A
 * folder in it closed to its own account is dated by itself, since
 * nothing is written in one while no process stands there.
 *
 * It says each folder it takes with its bytes, each sealed hypha's
 * that stays with why and what lifts that, and one line of counts.
 * Asked only to list, it says what a pass would take and changes
 * nothing.
 *
 * What it costs: what a session kept only in its hypha's temporary
 * folder goes a day or more after the hypha is sealed, a repository
 * among it, as it goes at a seal on the hypha's own machine; the
 * first a machine lists stays until the pass after; and a folder is
 * read through at each pass until it goes; and the node's reader is
 * run once more for each folder that would go. Known wrong: a session
 * that takes a sealed hypha up here between the last look and the
 * removal finds its temporary folder gone, and has it made again at
 * its next command; a process of another account is not seen working
 * in one; a folder that can't be read through in five minutes stays
 * for good, said at every pass, and the pass has no bound of its own
 * over them all; an ask only to list doesn't ask what works in a
 * folder, which the taking asks as it goes, so it may list one a
 * taking pass keeps; a session a node says is unknown to it is read
 * by this machine's records alone; a write is read by the date its file
 * bears, so one that sets its date back, as an unpacking does, is
 * seen only by the folder it landed in, and a file dated ahead of the
 * clock keeps its folder until a day past that date; and whoever can
 * write a hypha's record can have it read as sealed.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { join, relative } from "node:path";
import { workingIn } from "../../../core/internal/quest/workspace.ts";
import type { Standing } from "../../../core/work/node-stands.ts";
import { type LeftRead, leftUnsettled } from "../../carry/left-unsettled.ts";
import { messageOf } from "../../carry/message.ts";
import { runsNow } from "../../carry/quest-here.ts";
import { type Seats, seatedIn, tempsFolder } from "../../carry/settle-temp.ts";
import {
	type EndedLine,
	type EndedShed,
	shedEndedTemp,
} from "../../carry/shed-ended.ts";
import { everyRealmsDir, stateDir, whyRealmsUnlisted } from "../../paths.ts";
import { parkedSessionsRead } from "../../session/park.ts";
import { isHyphaId } from "../creation/id.ts";
import { parseSessionRecord } from "../sessions/session-registry.ts";
import { isSealedStatus } from "../status.ts";
import {
	cacheWorkspacesRoot,
	questTempsRoot,
	questWorkspacesRoot,
} from "./workspace-root.ts";

/**
 * How long nothing in a sealed hypha's temporary folder may have been
 * written before a pass takes it.
 */
export const TEMP_QUIET_MS = 24 * 60 * 60 * 1000;

/** How long a pass may read through one folder for what was written last. */
const TEMP_LOOKED_FOR_MS = 5 * 60_000;

/**
 * The mark, in the machine's record of what was taken of ended
 * hyphae, that a pass of this sweep has listed a folder that would
 * go. Its own, apart from the one an ask of the node's leaves there,
 * so this sweep's first pass on a machine lists whatever was asked
 * of it before.
 */
const SWEPT_LISTED = ".listed-by-sweep";

/**
 * An id no session bears, asked of beside the rest: a node that
 * answers of this one is a node that answers.
 */
const NO_SESSION = "00000000-0000-0000-0000-000000000000";

/** A session's id, as a start gives one and a node is asked of. */
const SESSION_ID =
	/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** What a hypha's record on this machine says of it, as the pass reads it. */
export interface HyphaRead {
	readonly status: string;
	/** The store its record lies in, under its id. */
	readonly records: string;
	/** The trees its record names, on whichever machine it says. */
	readonly trees: readonly string[];
}

/** What the pass reads of the machine; each left out is the machine's own. */
export interface TempsSight {
	/** The registries of session records, every realm's. */
	readonly registries?: readonly string[];
	/** What this machine says of whether a record's pi runs now. */
	readonly runs?: Seats["runs"];
	/** The sessions a park's marker names, or nothing where they can't be listed. */
	readonly parked?: () => readonly string[] | undefined;
	/**
	 * The roots this machine keeps scratches under, its node's first;
	 * none where this run is told no store they lie in.
	 */
	readonly roots?: readonly string[];
	/** Why this machine's realms can't all be listed, or nothing. */
	readonly realms?: () => string | undefined;
	/** The carries from this machine that a hypha's scratch under a root is kept for. */
	readonly owed?: (workspaces: string, hypha: string) => LeftRead;
	/** The folder of the machine's record of what was taken of ended hyphae. */
	readonly state?: string;
	readonly working?: EndedShed["working"];
	readonly remove?: EndedShed["remove"];
	readonly now?: () => number;
}

/** What the sweeper hands the pass. */
export interface TempsSweptAsking {
	/** The folder temporary folders lie apart under. */
	readonly temps: string;
	/** List what a pass would take, and change nothing. */
	readonly listOnly: boolean;
	/** Says a line in the run's journal. */
	readonly tell: (line: string) => void;
	/** Writes a line to the sweep's log. */
	readonly log?: (line: Record<string, unknown>) => void;
	/**
	 * Every hypha's record on this machine by its id, or why they
	 * can't all be read.
	 */
	readonly hyphae: () => Promise<
		ReadonlyMap<string, HyphaRead> | { readonly unread: string }
	>;
	/**
	 * How this machine's node says each of `sessions` stands, or why it
	 * gave no word.
	 */
	readonly nodeSays: (
		sessions: readonly string[],
	) => Promise<ReadonlyMap<string, Standing> | string>;
	/** Why something on this machine stands in the tree at `path`, or nothing. */
	readonly stoodIn: (path: string) => Promise<string | undefined>;
	/** Waits between two takes, as the sweep's own takes are paced. */
	readonly between?: () => Promise<void>;
	/** What the sweep stands down for now, or nothing. */
	readonly standsDownFor?: () => Promise<string | undefined>;
	readonly sight?: TempsSight;
}

/** One sealed hypha's folder as the pass judged it. */
interface Row {
	readonly hypha: string;
	readonly path: string;
	readonly of: HyphaRead;
	/** Why it stays, or nothing where it would go. */
	readonly stays?: string;
	/** The bytes its files hold, where it was read through. */
	readonly bytes?: number;
}

/** How the pass's lines open. */
const HEAD = "temporary folders:";

/** A sealed hypha's folder as a line names it. */
function named({ path, hypha, of }: Row): string {
	const sealed = of.status === "retired" ? "regressed" : "autolysed";
	return `${HEAD} ${path}, of hypha ${hypha}, ${sealed}`;
}

/** The sessions whose records in `registries` name one of `hyphae`, by hypha. */
function sessionsNaming(
	registries: readonly string[],
	hyphae: ReadonlySet<string>,
): Map<string, string[]> {
	const sessions = new Map<string, string[]>();
	for (const dir of registries) {
		let names: string[];
		try {
			names = readdirSync(dir).filter((name) => name.endsWith(".json"));
		} catch {
			// No registry, or one that won't list, which keeps every
			// folder where each hypha's sessions are asked after.
			continue;
		}
		for (const name of names) {
			try {
				const record = parseSessionRecord(
					JSON.parse(readFileSync(join(dir, name), "utf8")),
				);
				const hypha = record?.quest;
				if (record === undefined || !hypha || !hyphae.has(hypha)) continue;
				sessions.set(hypha, [...(sessions.get(hypha) ?? []), record.sessionId]);
			} catch {
				// Not read: where it names a sealed hypha, that hypha's
				// folder stays as the sessions are asked after.
			}
		}
	}
	return sessions;
}

/** What a look through a folder found of when it was last written. */
type Looked =
	| { readonly bytes: number }
	| { readonly written: string }
	| { readonly unread: string }
	| undefined;

/**
 * What a look through `temp` found: the bytes its files hold, or the
 * first of it written since `since`, or what of it couldn't be read,
 * or nothing where the look ran past `until`. No link is followed; a
 * folder closed to this account is dated by itself.
 */
async function lookedThrough(
	temp: string,
	since: number,
	until: number,
	now: () => number,
): Promise<Looked> {
	let bytes = 0;
	const entries = [temp];
	for (let at = entries.pop(); at !== undefined; at = entries.pop()) {
		if (now() > until) return undefined;
		try {
			const found = await lstat(at);
			// Said this way round so a date that is no number keeps.
			if (!(found.mtimeMs <= since)) return { written: relative(temp, at) };
			if (found.isFile()) bytes += found.size;
			if (!found.isDirectory()) continue;
			for await (const entry of await opendir(at)) {
				entries.push(join(at, entry.name));
			}
		} catch (error) {
			const code = (error as NodeJS.ErrnoException | undefined)?.code;
			// Gone since it was listed, or closed to its own account,
			// whose date was read before it wouldn't list.
			if (code === "ENOENT" || (code === "EACCES" && at !== temp)) continue;
			return { unread: relative(temp, at) };
		}
	}
	return { bytes };
}

/** This pass's readings of the machine, each the machine's own where not given. */
function readings(sight: TempsSight) {
	const seats: Seats = {
		runs: sight.runs ?? runsNow,
		// Listed at each ask, so a park since the pass began is seen as
		// a folder goes. Markers that can't be listed may name any
		// session.
		parked: (id) => {
			const parked = (sight.parked ?? parkedSessionsRead)();
			return parked === undefined || parked.includes(id);
		},
		// One that only rests keeps nothing of a hypha that has ended.
		away: () => true,
	};
	return {
		seats,
		registries:
			sight.registries ??
			everyRealmsDir("state", "quest-workflow").map((dir) =>
				join(dir, "sessions"),
			),
		// Temporary folders lie apart only where the scratches lie in a
		// store this run is told of: told of none, it can read no
		// carry's record, and names none.
		roots: [
			...new Set(
				sight.roots ??
					(questTempsRoot() === undefined
						? []
						: [questWorkspacesRoot(), cacheWorkspacesRoot()]),
			),
		],
		owed:
			sight.owed ??
			((workspaces: string, hypha: string) =>
				leftUnsettled({ workspaces, hypha })),
		state: sight.state ?? stateDir("ended-scratch"),
		now: sight.now ?? Date.now,
	};
}

/** What one pass reads once for every folder. */
interface Read extends ReturnType<typeof readings> {
	readonly asking: TempsSweptAsking;
	/** The sessions whose records name each sealed hypha. */
	readonly sessions: ReadonlyMap<string, readonly string[]>;
	/** How the node says each of those sessions stands. */
	readonly stands: ReadonlyMap<string, Standing>;
}

/**
 * Why the node's word keeps the folder of the hypha whose sessions
 * are `ids`, where `stands` is how it said each stands, or nothing.
 */
function nodeSeated(
	ids: readonly string[],
	stands: ReadonlyMap<string, Standing>,
): string | undefined {
	if (ids.some((id) => !SESSION_ID.test(id))) {
		return "A record on this machine names a session of its hypha by what is no session's id, so its node can't be asked how that session stands.";
	}
	for (const id of ids) {
		const said = stands.get(id);
		if (said === "runs" || said === "parked") {
			return `This machine's node says session ${id} of its hypha ${said === "runs" ? "runs" : "is parked"}.`;
		}
	}
	return undefined;
}

/**
 * Why a session of `hypha` keeps its folder, by the records here as
 * they read now and the node's word as the pass began.
 */
function seated(read: Read, hypha: string): string | undefined {
	for (const dir of read.registries) {
		const why = seatedIn(dir, hypha, "", read.seats);
		if (why !== undefined) return why;
	}
	return nodeSeated(read.sessions.get(hypha) ?? [], read.stands);
}

/**
 * Why a session of `hypha` keeps its folder by its node's word asked
 * now, of the sessions whose records name the hypha now, or nothing.
 * A node that gives no word now keeps it.
 */
async function seatedNow(
	read: Read,
	hypha: string,
): Promise<string | undefined> {
	const ids =
		sessionsNaming(read.registries, new Set([hypha])).get(hypha) ?? [];
	const stands = await read.asking.nodeSays([
		NO_SESSION,
		...ids.filter((id) => SESSION_ID.test(id)),
	]);
	if (typeof stands === "string") {
		return `Its node gave no word of how its hypha's sessions stand as it was to go: ${stands.replace(/\.+$/, "")}. A pass at which its node gives that word judges it afresh.`;
	}
	return nodeSeated(ids, stands);
}

/** Why a carry from this machine keeps `hypha`'s folder, or nothing. */
function carried(read: Read, hypha: string): string | undefined {
	for (const root of read.roots) {
		let left: LeftRead;
		try {
			left = read.owed(root, hypha);
		} catch {
			// What couldn't be asked after is a record unread.
			left = { owed: [], unread: 1 };
		}
		const [first] = left.owed;
		if (first !== undefined) {
			return `A carry of session ${first.session} from this machine is owed a settle, which reads what that carry left here.`;
		}
		if (left.unread > 0) {
			return "A record of a carry from this machine in its hypha's scratch can't be read, so whether a carry is owed a settle isn't known.";
		}
	}
	return undefined;
}

/** Why something standing in a tree of the hypha keeps its folder, or nothing. */
async function treeHeld(
	read: Read,
	of: HyphaRead,
): Promise<string | undefined> {
	for (const tree of of.trees) {
		if (lstatSync(tree, { throwIfNoEntry: false }) === undefined) continue;
		const why = await read.asking.stoodIn(tree);
		if (why !== undefined) {
			return `Its hypha's tree at ${tree} is stood in: ${why.replace(/\.+$/, "")}.`;
		}
	}
	return undefined;
}

/** What lies at `path` in a folder, as a sentence opens with it: the folder itself for none. */
const within = (path: string): string => (path === "" ? "It" : `${path} in it`);

/** One sealed hypha's folder judged: why it stays, or the bytes that would go. */
async function judged(read: Read, row: Row): Promise<Row> {
	const { hypha, path, of } = row;
	const stays = (why: string): Row => ({ ...row, stays: why });
	try {
		const sat = seated(read, hypha);
		if (sat !== undefined) {
			return stays(
				`${sat} A pass once no session of its hypha runs or is parked here judges it afresh.`,
			);
		}
		const owed = carried(read, hypha);
		if (owed !== undefined) {
			return stays(
				`${owed} A pass once that carry is settled judges it afresh.`,
			);
		}
		const stood = await treeHeld(read, of);
		if (stood !== undefined) {
			return stays(
				`${stood} A pass once nothing stands in that tree judges it afresh.`,
			);
		}
		const from = read.now();
		const looked = await lookedThrough(
			path,
			from - TEMP_QUIET_MS,
			from + TEMP_LOOKED_FOR_MS,
			read.now,
		);
		const untold = "so whether it was written within a day can't be told";
		if (looked === undefined) {
			return stays(
				`It couldn't be read through in ${TEMP_LOOKED_FOR_MS / 60_000} minutes, ${untold}; a pass that reads it through in that time judges it.`,
			);
		}
		if ("unread" in looked) {
			return stays(
				`${within(looked.unread)} can't be read by this account, ${untold}; a pass once this account reads it judges it.`,
			);
		}
		if ("written" in looked) {
			return stays(
				`${within(looked.written)} was written within a day; a pass a day after the last write in it takes it.`,
			);
		}
		return { ...row, bytes: looked.bytes };
	} catch (error) {
		return stays(`It couldn't be judged: ${messageOf(error)}`);
	}
}

/** The folders under `folder` by what the hyphae's records say of each. */
interface Sorted {
	readonly sealed: Row[];
	/** Of a hypha under way, never taken. */
	readonly live: number;
	/** Of a hypha no record here names. */
	readonly recordless: number;
	/** No folder itself, or named by no hypha's id. */
	readonly odd: number;
}

function sorted(
	folder: string,
	hyphae: ReadonlyMap<string, HyphaRead>,
): Sorted {
	const sealed: Row[] = [];
	let live = 0;
	let recordless = 0;
	let odd = 0;
	for (const entry of readdirSync(folder, { withFileTypes: true })) {
		const of = hyphae.get(entry.name);
		if (!entry.isDirectory() || !isHyphaId(entry.name)) odd += 1;
		else if (of === undefined) recordless += 1;
		else if (!isSealedStatus(of.status)) live += 1;
		else {
			sealed.push({ hypha: entry.name, path: join(folder, entry.name), of });
		}
	}
	sealed.sort((one, other) => (one.hypha < other.hypha ? -1 : 1));
	return { sealed, live, recordless, odd };
}

/** The line of counts a pass ends on; `would` of a pass asked only to list. */
function counted(
	folder: string,
	found: Sorted,
	took: { folders: number; bytes: number },
	would = false,
): string {
	const left = found.sealed.length - took.folders;
	return [
		`${HEAD} under ${folder} this machine ${would ? "would take" : "took"} ${took.folders}, ${took.bytes} bytes`,
		`left of a hypha autolysed or regressed ${left}`,
		`of a hypha under way, never taken, ${found.live}`,
		`of a hypha no record here names ${found.recordless}`,
		`not a hypha's folder ${found.odd}`,
	].join("; ");
}

/**
 * One pass: say each sealed hypha's temporary folder that stays and
 * why and, unless asked only to list, take the rest.
 */
export async function tempsSweptPass(asking: TempsSweptAsking): Promise<void> {
	const { tell, log = () => undefined, sight = {} } = asking;
	const none = (why: string, once: string): void =>
		tell(
			`${HEAD} this machine took none, since ${why}; a pass once ${once} judges them.`,
		);
	const folder = tempsFolder(asking.temps);
	if (folder === undefined) {
		const stands = lstatSync(asking.temps, { throwIfNoEntry: false });
		tell(
			stands === undefined
				? `${HEAD} this machine keeps none apart from its hyphae's scratch folders, as ${asking.temps} isn't there, so none stands to take.`
				: `${HEAD} this machine took none, since ${asking.temps} is no folder itself and nothing a link leads to is read; a pass once a folder stands there judges what it holds.`,
		);
		return;
	}
	const read = await asking.hyphae();
	if ("unread" in read) return none(read.unread, "that is mended");
	const unlisted = sight.realms
		? sight.realms()
		: sight.registries === undefined
			? whyRealmsUnlisted("state")
			: undefined;
	if (unlisted !== undefined) return none(unlisted, "that is mended");
	const here = readings(sight);
	if (here.roots.length === 0) {
		return none(
			"this run is told no store its hyphae's scratch folders lie in, so no record of a carry from this machine can be read",
			"its run is told that store",
		);
	}
	let found: Sorted;
	try {
		found = sorted(folder, read);
	} catch (error) {
		return none(`${folder} can't be listed: ${messageOf(error)}`, "it lists");
	}
	if (found.sealed.length === 0) {
		tell(counted(folder, found, { folders: 0, bytes: 0 }));
		return;
	}
	const sessions = sessionsNaming(
		here.registries,
		new Set(found.sealed.map((row) => row.hypha)),
	);
	const asked = [...sessions.values()]
		.flat()
		.filter((id) => SESSION_ID.test(id));
	const stands = await asking.nodeSays([NO_SESSION, ...asked]);
	if (typeof stands === "string") {
		return none(
			`its node gave no word of how sessions stand: ${stands}`,
			"its node gives that word",
		);
	}
	const all: Read = { ...here, asking, sessions, stands };
	const took = { folders: 0, bytes: 0 };
	const mark = join(here.state, SWEPT_LISTED);
	const before = existsSync(mark);
	let listed = false;
	let whole = true;
	let takes = 0;
	// Each is judged just before it goes, never all before any: what
	// was read of one is then as old as its own taking, not the pass.
	for (const [at, sealed] of found.sealed.entries()) {
		const down = await asking.standsDownFor?.();
		if (down !== undefined) {
			const left = found.sealed.length - at;
			tell(
				`${HEAD} this machine stood down for ${down} with ${left} ${left === 1 ? "folder" : "folders"} still to judge; a pass after it judges the rest.`,
			);
			whole = false;
			break;
		}
		const row = await judged(all, sealed);
		if (row.stays !== undefined) {
			tell(`${named(row)}: stays. ${row.stays}`);
			continue;
		}
		if (asking.listOnly) {
			tell(`${named(row)}: would be taken, ${row.bytes ?? 0} bytes.`);
			took.folders += 1;
			took.bytes += row.bytes ?? 0;
			continue;
		}
		if (takes > 0) await asking.between?.();
		takes += 1;
		const bytes = await taken(all, row, before, log, tell);
		if (bytes === "listed") listed = true;
		if (typeof bytes !== "number") continue;
		took.folders += 1;
		took.bytes += bytes;
	}
	// Only a pass that judged every folder has listed the machine's
	// first: one that stood down part-way lists again.
	if (listed && whole) {
		try {
			mkdirSync(here.state, { recursive: true });
			writeFileSync(mark, "");
		} catch {
			// No mark: the pass after this one lists again and takes nothing.
		}
	}
	tell(counted(folder, found, took, asking.listOnly));
}

/**
 * Takes the folder of `row` by an ask's own taking and says its
 * line; answers the bytes that went, `listed` where a machine's
 * first pass named it, or nothing where it stays.
 */
async function taken(
	read: Read,
	row: Row,
	before: boolean,
	log: (line: Record<string, unknown>) => void,
	tell: (line: string) => void,
): Promise<number | "listed" | undefined> {
	const { asking } = read;
	const { sight = {} } = asking;
	const said: EndedLine[] = [];
	let why: string | undefined;
	try {
		why = await shedEndedTemp(
			{
				hypha: row.hypha,
				// Every one, since a session is told its scratch lies under
				// the cache's own where its node writes another.
				roots: read.roots,
				temps: asking.temps,
				records: row.of.records,
				state: read.state,
				seated: (hypha) => seated(read, hypha),
				seatedLast: (hypha) => seatedNow(read, hypha),
				working: sight.working ?? workingIn,
				say: (line) => said.push(line),
				now: read.now,
				...(sight.remove === undefined ? {} : { remove: sight.remove }),
			},
			before,
		);
	} catch (error) {
		why = `Its taking stopped before it was done: ${messageOf(error)}`;
	}
	const line = said.find((one) => one.kind === "temp");
	const entry = { tempFolder: row.path, hypha: row.hypha };
	if (line?.did === "let go") {
		const bytes = line.bytes ?? 0;
		log({ ...entry, did: "taken", bytes });
		tell(`${named(row)}: taken, ${bytes} bytes.`);
		return bytes;
	}
	if (line?.did === "listed") {
		log({ ...entry, did: "listed", bytes: line.bytes ?? 0 });
		tell(
			`${named(row)}: listed with ${line.bytes ?? 0} bytes and left standing, since no pass of this machine's sweep had listed a temporary folder that would go; the pass after this one takes it where it reads the same then.`,
		);
		return "listed";
	}
	const stays = line?.why ?? why;
	log({ ...entry, did: "stays", why: stays ?? "gone before it was taken" });
	tell(
		stays === undefined
			? `${named(row)}: gone before this pass took it.`
			: `${named(row)}: stays. ${stays}`,
	);
	return undefined;
}
