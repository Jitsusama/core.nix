/**
 * Shedding, at a settle, the temporary folder of a hypha whose session
 * was carried away: the `tmp` right in its scratch, under each root
 * this machine keeps scratches in; and the machine's own record of
 * what its settles took. Where the machine keeps temporary folders
 * apart from its scratches (workspace-root.ts), as a cloud room does,
 * the hypha's own folder there is shed by the same terms, said as a
 * line of its own kind.
 *
 * A carry never takes that folder and an arrival never lays it: it is
 * made again wherever a session of the hypha runs (scratch-goes.ts).
 * So once the session has landed elsewhere it is the one part of a
 * scratch that is whole nowhere and wanted nowhere, and nothing took
 * it: two sessions moved off one machine left 17 GB of scratch there
 * between them. The rest of a scratch stays, since what of it went is
 * whole only once its landing laid it, and a machine that isn't the
 * session's home is never told that.
 *
 * It stays, said with why, where a session of the hypha may still run
 * here, a process works in it or has a file open in it, a repository
 * lies in it or it is too large to look through for one, a tree a
 * carry of its hypha left or one that stays stands in it, or a done
 * file of its hypha says nothing of what its carry left: a hypha's
 * sessions share the folder, so every carry of it from this machine
 * is read. A machine takes none until a settle of it has named one that
 * would go: that settle names each it finds and leaves them. Every
 * line said is written in the machine's own record, and each going
 * before it begins, since the node that runs a settle passes on only
 * what it says of trees.
 *
 * A folder that stays is not asked after again: nothing on this
 * machine says whether its session has come back since, which the
 * node knows and a settle doesn't. It goes with its scratch when its
 * hypha ends, or, where it lies apart, at the machine's sweep of such
 * folders once its hypha is sealed (quest/workspace/temps-swept.ts).
 *
 * What it costs: what a session kept only in its temporary folder,
 * outside any repository, goes with it, a day or more after the
 * session left; and the first a machine names, one of more entries
 * than are looked through and one a session was seated beside stay
 * until their hypha ends. Known wrong: a session that takes the hypha
 * up here between the last look and the removal finds its temporary
 * folder gone.
 */

import {
	appendFileSync,
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	realpathSync,
} from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { basename, dirname, join, sep } from "node:path";
import { removeNamedIn } from "../files/remove-tree.ts";
import { thisMachine } from "../machine/machine.ts";
import { sessionsDir, stateDir } from "../paths.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { indexSessionFiles } from "../quest/sessions/session-liveness.ts";
import {
	parseSessionRecord,
	type SessionRecord,
	wasLost,
} from "../quest/sessions/session-registry.ts";
import {
	cacheWorkspacesRoot,
	questTempsRoot,
} from "../quest/workspace/workspace-root.ts";
import { isParked } from "../session/park.ts";
import { writeWhole } from "../write-whole.ts";
import {
	doneFileOf,
	doneNames,
	type Handover,
	readHandover,
	underHome,
} from "./handover.ts";
import { heldFolder, NOT_HELD, saidOfHeld } from "./held-folder.ts";
import { messageOf } from "./message.ts";
import { type Runs, runsNow } from "./quest-here.ts";
import { packedSaidIn } from "./scratch-goes.ts";
import { WEIGHED_FOR_MS, WEIGHED_MOST } from "./scratch-tagged.ts";
import { hyphaOf } from "./settle-room-tree.ts";
import { carriedAway } from "./went.ts";

/** The folder right in a scratch that is its hypha's temporary one. */
const TMP = "tmp";

/** What a bare repository holds right in it, by which one is known. */
const BARE = ["HEAD", "objects", "refs"] as const;

/** One line a settle says of a hypha's temporary folder. */
export interface TempLine {
	/** `temp` of one that lies apart from its scratch. */
	readonly kind: "scratch" | "temp";
	/** The temporary folder, whole. */
	readonly path: string;
	/** `listed`: it would go, and the machine had named none before it. */
	readonly did: "let go" | "listed" | "stays";
	/** The bytes its files hold. */
	readonly bytes?: number;
	readonly why?: string;
}

/** What a machine gives a settle to shed temporary folders by. */
export interface TempShed {
	/** The roots this machine keeps scratches under. */
	readonly roots: readonly string[];
	/** The folder temporary folders lie apart under, where they do. */
	readonly temps?: string;
	/** The folder of this machine's record of what its settles said and took. */
	readonly state: string;
	/** The clock, in milliseconds; this machine's unless a test names one. */
	readonly now?: () => number;
}

/** How a hypha's sessions are asked after; this machine's unless a test says. */
export interface Seats {
	/** What this machine says of whether a record's pi runs now. */
	readonly runs: (record: SessionRecord) => Runs;
	/** Whether a session is parked, asleep for its holder to start again. */
	readonly parked: (session: string) => boolean;
	/** Whether a session's newest carry from here is one it hasn't come back from. */
	readonly away: (session: string) => boolean;
}

/** Whether `record` says its session was closed on purpose, and so rests nowhere. */
const closedOnPurpose = (record: SessionRecord): boolean =>
	record.closedAt !== undefined &&
	record.endReason !== "parked" &&
	!wasLost(record);

/**
 * Why a session of `hypha`, any but `but`, may run on this machine
 * still, by the records in the registry at `dir`, or nothing. One
 * counts that runs, of which that can't be told, or that is parked;
 * and so does one whose record was never closed on purpose, as a
 * boot leaves every session that ran or was parked through it, unless
 * a carry took it from here and it hasn't come back. A record that
 * names the hypha and can't be read counts as one that may, as a
 * registry that can't be listed does: a folder kept costs only disk.
 */
export function seatedIn(
	dir: string,
	hypha: string,
	but: string,
	{ runs, parked, away }: Seats,
): string | undefined {
	const unread =
		"A session's record on this machine that names its hypha can't be read, so whether one runs here can't be told.";
	let names: string[];
	try {
		names = readdirSync(dir);
	} catch (error) {
		// No registry: no session has taken up a hypha on this machine.
		return (error as NodeJS.ErrnoException).code === "ENOENT"
			? undefined
			: unread;
	}
	for (const name of names.filter((one) => one.endsWith(".json")).sort()) {
		let record: SessionRecord | undefined;
		try {
			const text = readFileSync(join(dir, name), "utf8");
			if (!text.includes(hypha)) continue;
			record = parseSessionRecord(JSON.parse(text));
		} catch {
			// Half written, or not ours to read: what it says isn't known.
			return unread;
		}
		if (record === undefined) return unread;
		const id = record.sessionId;
		if (record.quest !== hypha || id === but) continue;
		const here =
			runs(record) !== "gone" ||
			parked(id) ||
			(!closedOnPurpose(record) && !away(id));
		if (here) return `Session ${id} of its hypha runs on this machine, or may.`;
	}
	return undefined;
}

/**
 * This machine's way to settle more than worktrees: its sessions,
 * asked as {@link seatedIn} asks, and its way to shed, by its
 * scratches under `workspaces` and under the cache and its own state.
 * `here` is the name its carries' done files lie under, where the
 * settle found it by another than the hostname.
 */
export function shedsHere(
	workspaces: string,
	here: string = thisMachine(),
): {
	readonly seated: (hypha: string, but: string) => string | undefined;
	/** Whether a session is away on a carry from here it hasn't come back from. */
	readonly away: (session: string) => boolean;
	readonly temp: TempShed;
} {
	let logs: Map<string, string> | undefined;
	const seats: Seats = {
		runs: runsNow,
		parked: (id) => isParked(id),
		// Asked with its log where it has one here, so one that ran here
		// since its carry is not away, whatever no record says of it.
		away: (session) => {
			logs ??= indexSessionFiles(sessionsDir());
			const log = logs.get(session);
			const asked = { workspaces, session, here };
			const now = Date.now();
			return (
				carriedAway(
					log === undefined ? { ...asked, now } : { ...asked, now, log },
				) !== undefined
			);
		},
	};
	const temps = questTempsRoot();
	return {
		seated: (hypha, but) => seatedIn(sessionRegistryDir(), hypha, but, seats),
		away: seats.away,
		temp: {
			roots: [workspaces, cacheWorkspacesRoot()],
			...(temps === undefined ? {} : { temps }),
			state: stateDir("carry-settle"),
		},
	};
}

/** Where a temporary folder lies: the folder it is in, and its one name there. */
interface Lies {
	readonly folder: string;
	readonly name: string;
	readonly kind: TempLine["kind"];
}

/** One settle's shedding: the carry it settles, and how it is said. */
export interface Shedding extends TempShed {
	/** This machine's handover folder for the hypha, holding the done file. */
	readonly from: string;
	readonly session: string;
	readonly home: string;
	/** Why something live here stands in a folder, or nothing. */
	readonly holderOf: (folder: string) => Promise<string | undefined>;
	/** Why a session of a hypha, any but the one named, may run here. */
	readonly seated: (hypha: string, but: string) => string | undefined;
	readonly say: (line: TempLine) => void;
}

const listedMark = (state: string): string => join(state, ".listed");

/**
 * Writes `entry` in the record a machine keeps under `state` of what
 * its settles said and took, stamped `at`; answers whether it was
 * written, so nothing goes on the strength of a line that wasn't.
 */
export function recorded(state: string, at: number, entry: object): boolean {
	try {
		mkdirSync(state, { recursive: true });
		appendFileSync(
			join(state, "shed.jsonl"),
			`${JSON.stringify({ at: new Date(at).toISOString(), ...entry })}\n`,
		);
		return true;
	} catch {
		// The record can't be written: what was said stands, and its
		// asker takes nothing for it.
		return false;
	}
}

/** A path as the disk names it, or nothing where none lies there. */
function real(path: string): string | undefined {
	try {
		return realpathSync(path);
	} catch {
		// Nothing there to follow.
		return undefined;
	}
}

/**
 * The scratch of `hypha` under `root` where it holds a temporary
 * folder of its own, as the disk names it; nothing where either is a
 * link or isn't there.
 */
function scratchWithTemp(root: string, hypha: string): string | undefined {
	const under = real(root);
	const scratch = real(join(root, hypha));
	if (under === undefined || scratch !== join(under, hypha)) return undefined;
	const temp = lstatSync(join(scratch, TMP), { throwIfNoEntry: false });
	return temp?.isDirectory() === true ? scratch : undefined;
}

/**
 * The folder temporary folders lie apart under, `temps`, as the disk
 * names the way to it; nothing where it isn't a folder itself. A link
 * there is no folder of them, as for what makes one
 * (sandbox/quest-folders.ts): it leads wherever a command pointed it.
 */
export function tempsFolder(temps: string): string | undefined {
	const above = real(dirname(temps));
	if (above === undefined) return undefined;
	const folder = join(above, basename(temps));
	const found = lstatSync(folder, { throwIfNoEntry: false });
	return found?.isDirectory() === true ? folder : undefined;
}

/**
 * The temporary folder of `hypha` that lies apart under `temps`, by
 * the folder it lies in as the disk names it; nothing where it is a
 * link or isn't there.
 */
function tempApart(temps: string, hypha: string): Lies | undefined {
	const folder = tempsFolder(temps);
	if (folder === undefined) return undefined;
	const temp = lstatSync(join(folder, hypha), { throwIfNoEntry: false });
	return temp?.isDirectory() === true
		? { folder, name: hypha, kind: "temp" }
		: undefined;
}

/**
 * Every carry's done file in the handover folder `from` but the
 * session's own: each is of the same hypha, whose sessions share its
 * temporary folder, so what any of them left in it keeps it.
 */
function othersIn(from: string, session: string): Handover[] {
	return doneNames(readdirSync(from))
		.filter((name) => name !== session)
		.flatMap((name) => readHandover(doneFileOf(from, name)) ?? []);
}

/**
 * The process with a file open in `folder`, by what `proc` holds of
 * each; nothing where none has, or where there is no such folder, as
 * on a Mac, whose processes are asked by working folder alone. A
 * temporary folder is used through open files more than stood in.
 */
export function openIn(folder: string, proc = "/proc"): number | undefined {
	let pids: string[];
	try {
		pids = readdirSync(proc).filter((name) => /^\d+$/.test(name));
	} catch {
		// No such folder here: nothing says which files are open.
		return undefined;
	}
	for (const pid of pids) {
		try {
			const fds = join(proc, pid, "fd");
			const inside = readdirSync(fds).some((fd) => {
				try {
					const to = readlinkSync(join(fds, fd));
					return to === folder || to.startsWith(folder + sep);
				} catch {
					// Closed since the listing.
					return false;
				}
			});
			if (inside) return Number(pid);
		} catch {
			// Gone since the listing, or another account's, which has no
			// way into a folder a session made for itself.
		}
	}
	return undefined;
}

/** Why what `done` says its carry left keeps the temporary folder, or nothing. */
function leftInIt(done: Handover): string | undefined {
	const said = packedSaidIn(done.scratch);
	if (said === undefined) {
		return "A carry of its hypha says nothing in its done file of what it left in the scratch, so whether a tree it left stands in it can't be told.";
	}
	const needed = said.stayed.filter((one) => one.needed);
	const inIt = needed.find((one) => /(^|\/)tmp\//i.test(one.path));
	if (inIt !== undefined) {
		return `A carry of its hypha left ${inIt.path} in it and counted it needed.`;
	}
	return needed.length < said.stayedNeeded
		? `A carry of its hypha counted ${said.stayedNeeded - needed.length} needed that it left without naming, so whether one lies in it can't be told.`
		: undefined;
}

/** The tree `done` names that still stands in `temp`, or nothing. */
function treeIn(
	done: Handover,
	home: string,
	temp: string,
): string | undefined {
	return done.trees.find((tree) => {
		const at = real(underHome(tree.path, home));
		return at !== undefined && (at === temp || at.startsWith(temp + sep));
	})?.path;
}

/**
 * What a look through `temp` found: the bytes its files hold, or the
 * first repository lying in it, a bare one too, or nothing where it
 * holds more entries than are looked through, the look ran out of
 * time or a folder of it can't be read. No link is followed.
 */
async function lookedThrough(
	temp: string,
	until: number,
	now: () => number,
): Promise<{ bytes: number } | { repository: string } | undefined> {
	let bytes = 0;
	let entries = 0;
	const folders = [temp];
	try {
		for (let at = folders.pop(); at !== undefined; at = folders.pop()) {
			if (now() > until) return undefined;
			const names = new Set<string>();
			for await (const entry of await opendir(at)) {
				entries += 1;
				if (entries > WEIGHED_MOST) return undefined;
				const lies = join(at, entry.name);
				if (entry.name === ".git") return { repository: at };
				names.add(entry.name);
				if (entry.isDirectory()) folders.push(lies);
				else if (entry.isFile()) bytes += (await lstat(lies)).size;
			}
			if (BARE.every((name) => names.has(name))) return { repository: at };
		}
	} catch {
		// A folder of it not ours to read: what it holds isn't known.
		return undefined;
	}
	return { bytes };
}

/** One shedding, with what its settle read once for every folder. */
interface Pass {
	readonly at: Shedding;
	/** Every carry of the hypha from this machine, the settled one first. */
	readonly dones: readonly Handover[];
	/** Whether a settle before this one named a folder that would go. */
	readonly listed: boolean;
	readonly now: () => number;
}

/** Says `line` and writes it in the machine's record; answers whether it was written. */
function said(pass: Pass, hypha: string, line: TempLine | object): boolean {
	if ("kind" in line) pass.at.say(line as TempLine);
	const { session, state } = pass.at;
	return recorded(state, pass.now(), { hypha, session, ...line });
}

/**
 * Sheds the one temporary folder that `lies`, or says why it stays; answers whether
 * it was named as the machine's first that would go. `kept` names a
 * tree the settle kept, with which it stays whatever else holds.
 */
async function shedOne(
	pass: Pass,
	lies: Lies,
	kept: string | undefined,
): Promise<boolean> {
	const { at, dones } = pass;
	const [done] = dones;
	if (done === undefined) return false;
	const temp = join(lies.folder, lies.name);
	const line = { kind: lies.kind, path: temp } as const;
	const stays = (why: string): boolean => {
		said(pass, done.quest, { ...line, did: "stays", why });
		return false;
	};
	if (kept !== undefined) {
		return stays(
			`${kept} stays on this machine, so its hypha's temporary folder stays with it.`,
		);
	}
	const seated = at.seated(done.quest, at.session);
	if (seated !== undefined) return stays(seated);
	for (const one of dones) {
		const tree = treeIn(one, at.home, temp);
		if (tree !== undefined) return stays(`${tree}, which stays, stands in it.`);
		const left = leftInIt(one);
		if (left !== undefined) return stays(left);
	}
	const holder = await at.holderOf(temp);
	if (holder !== undefined) return stays(holder);
	const open = openIn(temp);
	if (open !== undefined)
		return stays(`Process ${open} has a file open in it.`);
	const looked = await lookedThrough(
		temp,
		pass.now() + WEIGHED_FOR_MS,
		pass.now,
	);
	if (looked === undefined) {
		return stays(
			`It holds more than ${WEIGHED_MOST} entries or couldn't be read through in ${WEIGHED_FOR_MS / 1000} seconds, so whether a repository lies in it can't be told.`,
		);
	}
	if ("repository" in looked) {
		return stays(`A repository lies in it at ${looked.repository}.`);
	}
	if (!pass.listed) {
		said(pass, done.quest, {
			...line,
			did: "listed",
			...looked,
			why: "No settle on this machine had named a temporary folder that would go, so this one names it and takes none.",
		});
		return true;
	}
	const held = heldFolder(lies.folder);
	if (held === undefined) return stays(`${lies.folder} ${NOT_HELD}.`);
	try {
		if (!said(pass, done.quest, { path: temp, did: "going", ...looked })) {
			return stays(
				"It couldn't be written down in this machine's record before it goes, so it stays.",
			);
		}
		removeNamedIn(held.at, lies.name);
	} catch (error) {
		return stays(
			`It wouldn't go whole, and part of it may be gone: ${saidOfHeld(held, lies.folder, error)}`,
		);
	} finally {
		held.close();
	}
	said(pass, done.quest, { ...line, did: "let go", ...looked });
	return false;
}

/**
 * Sheds the temporary folders of the hypha whose carry is settled,
 * under each root. `kept` names a tree the settle kept. Whether the
 * machine has named one is read once, before any folder is looked at,
 * so the settle that names its first takes none. Never throws: the
 * trees are settled by now, and what it can't do it says as a folder
 * that stays.
 */
export async function shedTemp(at: Shedding, kept?: string): Promise<void> {
	const now = at.now ?? Date.now;
	try {
		const listed = existsSync(listedMark(at.state));
		const done = readHandover(doneFileOf(at.from, at.session));
		// The hypha is the one the handover folder lies in, whatever a done
		// file a fenced command may have written names.
		if (done === undefined || done.quest !== hyphaOf(at.from)) return;
		const dones = [done, ...othersIn(at.from, at.session)];
		const pass = { at, dones, listed, now };
		let named = false;
		const seen = new Set<string>();
		for (const root of at.roots) {
			const scratch = scratchWithTemp(root, done.quest);
			if (scratch === undefined || seen.has(scratch)) continue;
			seen.add(scratch);
			const lies = { folder: scratch, name: TMP, kind: "scratch" } as const;
			if (await shedOne(pass, lies, kept)) named = true;
		}
		const apart =
			at.temps === undefined ? undefined : tempApart(at.temps, done.quest);
		if (apart !== undefined && (await shedOne(pass, apart, kept))) named = true;
		if (named) {
			mkdirSync(at.state, { recursive: true });
			writeWhole(listedMark(at.state), `${new Date(now()).toISOString()}\n`);
		}
	} catch (error) {
		at.say({
			kind: "scratch",
			path: at.from,
			did: "stays",
			why: `Its hypha's temporary folder couldn't be looked at: ${messageOf(error)}`,
		});
	}
}
