/**
 * What `pi-carry shed <hypha>` does: takes an ended hypha's scratch
 * away on this machine, as the account its sessions ran as.
 *
 * A machine's node takes an ended hypha's scratch away once the hypha
 * has ended at both ends of a link (mycelium's `share/ended.rs`). On a
 * machine whose sessions run as another account than its node, a
 * folder a session made for itself alone is one the node can neither
 * enter nor make writable, so the scratch stood for good: 24 such
 * lines on eleven machines by 17 December 2026. Only the node knows the
 * hypha ended everywhere, so it asks, by the hypha's id and never a
 * path, and this takes what the node's own taking left.
 *
 * It keeps to what the node's taking keeps to. Nothing goes while a
 * process has its working folder or an open file inside, or a host
 * keeps a conversation there. The machine's own copies moved aside
 * before the scratch was shared, top-level names that open with a dot
 * and hold `.before-share-`, stay, the folder left holding only them.
 * A scratch that is a link is unlinked alone, and nothing it leads to
 * is opened. One this account can't list stays whole, since a copy
 * aside may be what it couldn't read. One already gone is no failure.
 *
 * And to what a taking that can't be put back keeps to here. The
 * hypha's record on this machine must say it ended, read as the node
 * reads it, and no session of the hypha may be seated here, each
 * asked before the scratch is looked through and again after. A
 * machine takes none until one of its asks has listed one that would
 * go, with its bytes, and each going is written in the machine's
 * record first. The removal goes through the folder held open, so a
 * name turned into a link since leads it nowhere, and what stands in
 * that folder after it is read before anything is said gone. A
 * folder in it that nothing may write is made writable by its owner
 * and goes. One this account closed to itself, as a test's fixture of
 * mode 0 is, is given back its owner's read, write and search as the
 * look meets it, that one folder and nothing under it, through a
 * descriptor opened without following a link, whose own path must be
 * the one asked for, so a folder on the way swapped for a link leads
 * it nowhere (opened-own.ts): on 17 December 2026 five such, a killed test's, kept a
 * scratch of 40.6 GB for good, and went once they were opened. That
 * changes a folder's mode and removes nothing, so a machine's first
 * ask does it too. Each is written in the machine's record before it
 * is opened, and before each the record must say the hypha ended, no
 * session be seated and nothing work in the scratch or beside it.
 * The scratch's own folder is never opened, only folders in it. One
 * that is another account's keeps the scratch whole, since nothing
 * here may open it, and the folders opened before it was met stay
 * opened.
 *
 * Where the machine keeps temporary folders apart from its scratches
 * (workspace-root.ts), as a cloud room does, the hypha's own there is
 * this account's alone and no node sees it: it is taken first, by the
 * same terms, and said as a line of its own kind. A process working
 * in either keeps both, as both stay at the hypha's own end, and a
 * link where the folder of them or the hypha's own should be is no
 * temporary folder and is left unsaid. The ask answers for the
 * scratch alone, which is all its node knows of.
 *
 * What it costs: the first scratch a machine is asked for stays until
 * it is asked for again, and one too large to look through in five
 * minutes stays for good. Known wrong: a process of another account
 * is not seen working in it, which the node's own look, made before
 * it asks, covers; where a system names no open files, as a Mac, no
 * process is seen and the folder is held by its name, and a node
 * there runs as the sessions' own account and has no cause to ask; an
 * ask killed part way leaves `going` in the record with no line after
 * it; a removal the system's `rm` gives up on after ten minutes
 * leaves the rest for an ask after it; a scratch that stays after
 * one of its folders was opened keeps that folder opened; where a
 * system names no open files nothing is opened, and a scratch its
 * own account closed stays as before; and a temporary folder apart
 * that was only listed, or that stayed, under an ask whose scratch
 * went is asked for by no node again, and waits on the machine's own
 * sweep of such folders (quest/workspace/temps-swept.ts).
 *
 * That sweep's taking is this one's, of the temporary folder alone,
 * and differs in two things. No node asked it, so it hands in its
 * node's word of how the hypha's sessions stand, asked once the
 * folder is looked through and before anything read last, since a
 * word that is waited on can't be asked at each look as a park's
 * marker is. And it names every root this machine keeps scratches
 * under, since a session is told its scratch lies under the cache's
 * own where a node writes another: a process working in the hypha's
 * scratch under any of them keeps the temporary folder.
 */

import {
	existsSync,
	lstatSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmdirSync,
	type Stats,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { workingIn } from "../../core/internal/quest/workspace.ts";
import { codesShown } from "../../mesh/one-line.ts";
import { removeNamedIn } from "../files/remove-tree.ts";
import { stateDir } from "../paths.ts";
import { isHyphaId } from "../quest/creation/id.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { questsRootHere } from "../quest/workspace/record-of.ts";
import {
	questTempsRoot,
	questWorkspacesRoot,
} from "../quest/workspace/workspace-root.ts";
import { isParked } from "../session/park.ts";
import { heldFolder, NOT_HELD, saidOfHeld } from "./held-folder.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { OWNER_ALL, openedOwn } from "./opened-own.ts";
import { runsNow } from "./quest-here.ts";
import { recorded, type Seats, seatedIn, tempsFolder } from "./settle-temp.ts";

/** What a copy the machine moved aside beside itself holds in its name. */
const ASIDE = ".before-share-";

/** How long a look through a scratch may take before it stays whole. */
const ENDED_LOOKED_FOR_MS = 5 * 60_000;

/** How `pi-carry shed` is asked. */
const HOW = "Say a hypha's id and nothing else: pi-carry shed <hypha>.";

/** Said where the scratch's own folder is not this account's to read. */
const UNREAD = "It can't be read by this account, so it stays whole.";

/** One line `pi-carry shed` says of a scratch, or of a temporary folder apart. */
export interface EndedLine {
	/** `temp` of the hypha's temporary folder where it lies apart. */
	readonly kind: "scratch" | "temp";
	/** The folder, under the root as the ask names it. */
	readonly path: string;
	/**
	 * `gone` where none lay there, `listed` by a machine's first ask,
	 * `let go` once it is taken, `stays` with why, and `kept` where a
	 * removal begun didn't finish.
	 */
	readonly did: "gone" | "listed" | "let go" | "stays" | "kept";
	/** The bytes held by the files that go. */
	readonly bytes?: number;
	/** The machine's own copies moved aside, left standing in it. */
	readonly aside?: readonly string[];
	readonly why?: string;
}

/** One ask to shed an ended hypha's scratch, and this machine's ways. */
export interface EndedShed {
	readonly hypha: string;
	/** The folder this machine's node keeps scratches under. */
	readonly root: string;
	/** The folder temporary folders lie apart under, where they do. */
	readonly temps?: string;
	/** The folder holding each hypha's record on this machine. */
	readonly records: string;
	/** The folder of this machine's record of what its asks said and took. */
	readonly state: string;
	/** Why a session of a hypha may run here, or nothing. */
	readonly seated: (hypha: string) => string | undefined;
	/**
	 * Why a session of a hypha keeps its folder by a word that is
	 * waited on, as a node's of how its sessions stand, or nothing:
	 * asked once, after the folder is looked through and before what
	 * is read last. An ask of a node's hands in none, since its node
	 * has said the hypha ended at both ends of a link.
	 */
	readonly seatedLast?: (hypha: string) => Promise<string | undefined>;
	/** Who works in a folder: a process by its pid, a conversation by its id. */
	readonly working: (folder: string) => readonly (number | string)[];
	readonly say: (line: EndedLine) => void;
	/** The clock, in milliseconds; this machine's unless a test names one. */
	readonly now?: () => number;
	/** Removes one name in a held folder; the system's `rm` unless a test says. */
	readonly remove?: (held: string, name: string) => void;
	/** The account that asks, by its number; this process's unless a test says. */
	readonly account?: number | undefined;
	/** Opens a folder of `account`'s to its owner; `openedOwn` unless a test says. */
	readonly open?: (folder: string, account: number | undefined) => boolean;
}

/** An error's code, where it has one. */
const codeOf = (error: unknown): string | undefined =>
	(error as NodeJS.ErrnoException | undefined)?.code;

/**
 * Whether a record's README says its hypha ended, read as the node
 * that asks reads it: a `status:` of concluded or retired between the
 * two fences that open it. Nothing where it can't be read.
 */
function saysEnded(readme: string): boolean | undefined {
	let lines: string[];
	try {
		lines = readFileSync(readme, "utf8").split("\n");
	} catch {
		// No record here, or not ours to read: what it says isn't known.
		return undefined;
	}
	if (lines[0]?.trimEnd() !== "---") return false;
	const close = lines.findIndex(
		(line, at) => at > 0 && line.trimEnd() === "---",
	);
	return lines
		.slice(1, close < 0 ? undefined : close)
		.filter((line) => line.startsWith("status:"))
		.some((line) =>
			["concluded", "retired"].includes(line.slice("status:".length).trim()),
		);
}

/**
 * This machine's ways for one taking, whichever of a hypha's folders
 * it takes and wherever its scratches lie.
 */
type Ways = Omit<EndedShed, "root">;

/** Why the hypha's record or a session of it keeps its scratch, or nothing. */
function heldBy(at: Ways): string | undefined {
	const ended = saysEnded(join(at.records, at.hypha, "README.md"));
	if (ended === undefined) {
		return "Its hypha's record here can't be read, so whether it has ended can't be told.";
	}
	if (!ended) return "Its hypha's record here doesn't say it has ended.";
	return at.seated(at.hypha);
}

/** Whether `name`, right in a scratch, is a copy the machine moved aside. */
const isAside = (name: string): boolean =>
	name.startsWith(".") && name.includes(ASIDE);

/** What lies at `path`, its own name unfollowed, or that none does or it can't be asked. */
function standing(path: string): Stats | "gone" | "unread" {
	try {
		return lstatSync(path, { throwIfNoEntry: false }) ?? "gone";
	} catch {
		// A folder on the way to it is not this account's to enter.
		return "unread";
	}
}

/**
 * What a look found: the bytes the files hold, or the folder that
 * couldn't be read, or nothing where the look ran past its time.
 */
type Looked = { bytes: number } | { unread: string } | undefined;

/**
 * What a look through `names` of `scratch` found. No link is
 * followed, and what went since it was listed holds nothing. What
 * is refused to this account is put to `opens`, and looked at again
 * where that says it opened the folder that kept it.
 */
async function lookedThrough(
	scratch: string,
	names: readonly string[],
	until: number,
	now: () => number,
	opens: (refused: string) => boolean,
): Promise<Looked> {
	let bytes = 0;
	const entries = names.map((name) => join(scratch, name));
	for (let at = entries.pop(); at !== undefined; at = entries.pop()) {
		if (now() > until) return undefined;
		try {
			const found = await lstat(at);
			if (!found.isDirectory()) {
				if (found.isFile()) bytes += found.size;
				continue;
			}
			for await (const entry of await opendir(at)) {
				entries.push(join(at, entry.name));
			}
		} catch (error) {
			// Gone since it was listed, or not this account's to read:
			// what the second holds isn't known.
			if (codeOf(error) === "ENOENT") continue;
			if (codeOf(error) === "EACCES" && opens(at)) {
				entries.push(at);
				continue;
			}
			return { unread: relative(scratch, at) };
		}
	}
	return { bytes };
}

/**
 * The folder that keeps `refused` from this account, where it is the
 * asking account's own and closed to it: `refused` itself where it
 * can't be listed, or the folder it lies in where that one can't be
 * searched. Nothing where it is another account's, no folder, or
 * `scratch` itself, which is never opened.
 */
function ownClosed(
	at: Ways,
	scratch: string,
	refused: string,
): string | undefined {
	const account = at.account ?? process.getuid?.();
	for (const folder of [refused, dirname(refused)]) {
		if (folder === scratch) return undefined;
		const found = standing(folder);
		if (typeof found === "string") continue;
		const closed = (found.mode & OWNER_ALL) !== OWNER_ALL;
		const own = found.isDirectory() && found.uid === account;
		return own && closed ? folder : undefined;
	}
	return undefined;
}

/**
 * Looks through `names` of the scratch at `path`, as `lookedThrough`
 * does, opening each folder the asking account closed to itself as
 * the look meets it, each once: one still closed after it is what
 * the look couldn't read. `busy` says why the scratch stays as it is
 * by now, and is asked before each is opened; where it says why, that
 * one stays closed and that is what the look comes to. `noted` writes
 * down the one about to be opened, by its path in the scratch, and
 * one that can't be written down isn't opened. `closed` is the one
 * that was to be opened and couldn't be.
 */
async function lookedOpening(
	at: Ways,
	path: string,
	names: readonly string[],
	until: number,
	busy: () => string | undefined,
	noted: (folder: string) => boolean,
): Promise<Looked | { busy: string } | { closed: string }> {
	const tried = new Set<string>();
	const account = at.account ?? process.getuid?.();
	let why: string | undefined;
	let failed: string | undefined;
	const opens = (refused: string): boolean => {
		const closed = ownClosed(at, path, refused);
		if (closed === undefined || tried.has(closed)) return false;
		why = busy();
		if (why !== undefined) return false;
		tried.add(closed);
		const within = relative(path, closed);
		if (noted(within) && (at.open ?? openedOwn)(closed, account)) return true;
		failed = within;
		return false;
	};
	const now = at.now ?? Date.now;
	const looked = await lookedThrough(path, names, until, now, opens);
	if (why !== undefined) return { busy: why };
	return failed === undefined ? looked : { closed: failed };
}

/** Why what works in `folder` keeps it, or nothing where nothing does. */
function workedIn(at: Ways, folder: string): string | undefined {
	const [first] = at.working(folder);
	if (first === undefined) return undefined;
	return typeof first === "number"
		? `Process ${first} works in it or has a file open in it.`
		: `Conversation ${first}, kept by a host here, is open in it.`;
}

/** What a removal came to: all of it, a scratch found gone, or why some stands. */
type Went = "whole" | "gone" | { readonly left: string };

/** What stands still, said as why a removal wasn't whole. */
function left(why: string): Went {
	const said = codesShown(why.replace(/\.+$/, ""));
	return { left: `What is left of it wouldn't go: ${said}.` };
}

/**
 * Removes each of `names` from the scratch at `path` through the
 * folder held open, reads through that hold what stands in it after,
 * and removes the folder where nothing does. `said` is the scratch
 * as the ask names it, and `keeps` says which names stay in it.
 */
function removed(
	at: Ways,
	path: string,
	said: string,
	names: readonly string[],
	keeps: (name: string) => boolean,
): Went {
	const held = heldFolder(path);
	if (held === undefined) {
		return standing(path) === "gone"
			? "gone"
			: { left: `${codesShown(said)} ${NOT_HELD}.` };
	}
	// A cache kept read-only, as a language's modules are, goes too.
	const remove =
		at.remove ??
		((folder, name) =>
			removeNamedIn(folder, name, undefined, { evenReadOnly: true }));
	try {
		for (const name of names) remove(held.at, name);
		const all = readdirSync(held.at);
		const [first, ...more] = all.filter((name) => !keeps(name)).sort();
		if (first !== undefined) {
			const [second] = more;
			if (second === undefined) return left(`${first} stands in it still`);
			return left(
				more.length === 1
					? `${first} and ${second} stand in it still`
					: `${first} and ${more.length} more stand in it still`,
			);
		}
		if (all.length === 0) rmdirSync(path);
	} catch (error) {
		return left(saidOfHeld(held, said, error));
	} finally {
		held.close();
	}
	return "whole";
}

/** Unlinks a scratch that is a link, opening nothing it leads to. */
function unlinked(path: string): Went {
	try {
		unlinkSync(path);
		return "whole";
	} catch (error) {
		return codeOf(error) === "ENOENT" ? "gone" : left(messageOf(error));
	}
}

/**
 * Where the hypha's folder of `kind` lies under `root`, as the disk
 * names the way to it; nothing where temporary folders lie under no
 * folder of their own there. Throws where a root of scratches can't
 * be followed.
 */
function liesAt(
	root: string,
	hypha: string,
	kind: EndedLine["kind"],
): string | undefined {
	if (kind === "scratch") return join(realpathSync(root), hypha);
	const folder = tempsFolder(root);
	return folder === undefined ? undefined : join(folder, hypha);
}

/**
 * Why one of the hypha's other folders, in use, keeps the one of
 * `kind`, or nothing. `beside` holds each place its other folder may
 * lie: its temporary folder apart for a scratch, and for a temporary
 * folder its scratch under each root asked of.
 */
function usedBeside(
	at: Ways,
	beside: readonly string[],
	kind: EndedLine["kind"],
): string | undefined {
	if (!beside.some((folder) => at.working(folder).length > 0)) {
		return undefined;
	}
	return kind === "temp"
		? "Its hypha's scratch is in use, so it stays with it."
		: "Its hypha's temporary folder is in use, so it stays with it.";
}

/** One ask as it goes: whether the machine had listed one, and whether this lists. */
interface Pass {
	readonly at: Ways;
	/** Whether an ask before this one listed a folder that would go. */
	readonly before: boolean;
	/** Whether this ask listed one, and wrote it down. */
	listed: boolean;
}

/**
 * Takes the scratch of the ended hypha an ask names, and before it
 * the hypha's temporary folder where that lies apart, saying one line
 * of each; answers why the scratch stays, or nothing once it is gone
 * or let go. Whether the machine has listed one is read once, before
 * either is looked at, so the ask that lists its first takes neither.
 */
export async function shedEnded(at: EndedShed): Promise<string | undefined> {
	const mark = join(at.state, ".listed");
	const pass: Pass = { at, before: existsSync(mark), listed: false };
	const lying = (root: string, kind: EndedLine["kind"]): string[] => {
		try {
			const lies = liesAt(root, at.hypha, kind);
			return lies === undefined ? [] : [lies];
		} catch {
			// Not to be told: the look at that folder itself says why.
			return [];
		}
	};
	const { temps } = at;
	if (temps !== undefined) {
		await shedOne(pass, temps, "temp", lying(at.root, "scratch"));
	}
	const temp = temps === undefined ? [] : lying(temps, "temp");
	const why = await shedOne(pass, at.root, "scratch", temp);
	if (pass.listed) {
		try {
			writeFileSync(mark, "");
		} catch {
			// No mark: the ask after this one lists again and takes nothing.
		}
	}
	return why;
}

/**
 * Takes the temporary folder that lies apart of the ended hypha `at`
 * names, and nothing of its scratch, for the machine's own sweep of
 * such folders (quest/workspace/temps-swept.ts): by the terms an
 * ask's taking of it keeps to, said as that line. `before` is
 * whether a pass of that sweep had listed one on this machine when
 * this pass began, read once for every folder of the pass, so the
 * pass that lists a machine's first takes none. The mark an ask's
 * own listing leaves is neither read nor left: the sweep keeps its
 * own, so neither's first listing is spent by the other's. `roots`
 * are the folders this machine keeps scratches under, every one of
 * them: a process working in the hypha's scratch under any keeps
 * its temporary folder. Answers why it stays, or nothing once it is
 * gone or let go.
 */
export async function shedEndedTemp(
	at: Ways & {
		readonly temps: string;
		readonly roots: readonly string[];
	},
	before: boolean,
): Promise<string | undefined> {
	const pass: Pass = { at, before, listed: false };
	const scratches = new Set<string>();
	for (const root of at.roots) {
		try {
			const lies = liesAt(root, at.hypha, "scratch");
			if (lies !== undefined) scratches.add(lies);
		} catch {
			// No folder of scratches to follow there: none under it is
			// in use beside the temporary folder.
		}
	}
	return shedOne(pass, at.temps, "temp", [...scratches]);
}

/**
 * Takes the hypha's folder under `root`, its scratch or its temporary
 * folder apart as `kind` says, or says why it stays; answers that
 * why. Of a temporary folder apart nothing is said where none lies
 * there or a link does, and nothing in it is a copy aside. `beside`
 * holds each place the hypha's other folder may lie, which in use
 * keeps this one, as both stay at the hypha's own end while a
 * process works in either.
 */
async function shedOne(
	pass: Pass,
	root: string,
	kind: EndedLine["kind"],
	beside: readonly string[],
): Promise<string | undefined> {
	const { at } = pass;
	const now = at.now ?? Date.now;
	const said = join(root, at.hypha);
	const keeps = kind === "scratch" ? isAside : () => false;
	const line = (did: EndedLine["did"], more: object = {}): void => {
		if (kind === "scratch" || did !== "gone")
			at.say({ kind, path: said, did, ...more });
	};
	const stays = (why: string, did: "stays" | "kept" = "stays"): string => {
		line(did, { why });
		return why;
	};
	const gone = (): undefined => {
		line("gone");
		return undefined;
	};
	// Named under its root as the disk names that, so a folder held open
	// at it is the one asked for; the folder's own name is never followed.
	let path: string | undefined;
	try {
		path = liesAt(root, at.hypha, kind);
	} catch (error) {
		// No root is no scratch gone: an ask that reads another account's
		// folders would else tell its node a scratch that stands is shed.
		return stays(
			codeOf(error) === "ENOENT"
				? `This account's folder of scratches, ${codesShown(root)}, isn't there, so whether its scratch stands can't be told.`
				: UNREAD,
		);
	}
	if (path === undefined) return undefined;
	const found = standing(path);
	if (found === "gone") return gone();
	if (found === "unread") return stays(UNREAD);
	// A scratch that is a link is unlinked alone: nothing it leads to is
	// looked at. A link is no temporary folder: none is made at one.
	const link = found.isSymbolicLink();
	if (link && kind === "temp") return undefined;
	const held = heldBy(at);
	if (held !== undefined) return stays(held);

	let names: string[] = [];
	let bytes = 0;
	if (!link) {
		try {
			names = readdirSync(path).sort();
		} catch (error) {
			// Not this account's to list: a copy aside may lie in it.
			return codeOf(error) === "ENOENT" ? gone() : stays(UNREAD);
		}
		const scratch = path;
		const opening = { hypha: at.hypha, path: said, did: "opening" };
		const looked = await lookedOpening(
			at,
			scratch,
			names.filter((name) => !keeps(name)),
			now() + ENDED_LOOKED_FOR_MS,
			() => heldBy(at) ?? workedIn(at, scratch) ?? usedBeside(at, beside, kind),
			(folder) => recorded(at.state, now(), { ...opening, folder }),
		);
		if (looked !== undefined && "busy" in looked) return stays(looked.busy);
		if (looked !== undefined && "closed" in looked) {
			return stays(
				`${codesShown(looked.closed)} in it is closed to this account, its owner, and couldn't be opened, so it stays whole.`,
			);
		}
		if (looked === undefined) {
			return stays(
				"It couldn't be looked through in five minutes, so it stays whole.",
			);
		}
		if ("unread" in looked) {
			return stays(
				`${codesShown(looked.unread)} in it can't be read by this account, so it stays whole.`,
			);
		}
		bytes = looked.bytes;
		// Asked again, and who works in it last, since a look through a
		// large one takes a while. A word that is waited on is asked
		// before the rest, so nothing read after it is older than it.
		const waited = await at.seatedLast?.(at.hypha);
		if (standing(path) === "gone") return gone();
		const since =
			waited ??
			heldBy(at) ??
			workedIn(at, path) ??
			usedBeside(at, beside, kind);
		if (since !== undefined) return stays(since);
	}
	const entry = { hypha: at.hypha, path: said };
	if (!pass.before) {
		line("listed", { bytes });
		if (recorded(at.state, now(), { ...entry, did: "listed", bytes }))
			pass.listed = true;
		return "No ask on this machine had named an ended hypha's scratch that would go, so this one lists it and takes nothing: ask again and it goes.";
	}
	if (!recorded(at.state, now(), { ...entry, did: "going", bytes })) {
		return stays(
			"It couldn't be written down in this machine's record before it goes, so it stays.",
		);
	}
	const going = names.filter((name) => !keeps(name));
	const went = link ? unlinked(path) : removed(at, path, said, going, keeps);
	if (went === "gone") {
		recorded(at.state, now(), { ...entry, did: "gone" });
		return gone();
	}
	if (went !== "whole") {
		recorded(at.state, now(), { ...entry, did: "kept", why: went.left });
		return stays(went.left, "kept");
	}
	// What stays of a scratch is named; a temporary folder keeps nothing.
	const took = {
		bytes,
		...(kind === "scratch" ? { aside: names.filter(keeps) } : {}),
	};
	recorded(at.state, now(), { ...entry, did: "let go", ...took });
	line("let go", took);
	return undefined;
}

/**
 * This machine's ways for an ask: its own folders, its sessions and
 * its processes. A session counts that runs, of which that can't be
 * told, or that is parked. One that only rests keeps nothing, as it
 * keeps nothing where its hypha is ended on its own machine: a
 * scratch is a cache, and goes with the hypha that owned it.
 */
async function waysHere(): Promise<Omit<EndedShed, "hypha" | "say">> {
	const seats: Seats = {
		runs: runsNow,
		parked: (id) => isParked(id),
		away: () => true,
	};
	const temps = questTempsRoot();
	return {
		root: questWorkspacesRoot(),
		...(temps === undefined ? {} : { temps }),
		records: await questsRootHere(),
		state: stateDir("ended-scratch"),
		seated: (hypha) => seatedIn(sessionRegistryDir(), hypha, "", seats),
		working: workingIn,
	};
}

/**
 * Answers `pi-carry shed` as `positionals` and `values` ask it,
 * saying each line through `say`, the last `{"kind": "shed"}` or
 * `{"kind": "failed", "why"}`; answers what to exit with. Whatever
 * is thrown on the way is said as that last line, so a node that
 * asked is never left with none.
 */
export async function shedAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	say: (line: object) => void,
): Promise<number> {
	const [, hypha, ...more] = positionals;
	const flagged = Object.values(values).some((word) => word !== undefined);
	if (hypha === undefined || more.length > 0 || flagged || !isHyphaId(hypha)) {
		say({ kind: "failed", why: HOW });
		return ASKED_WRONGLY;
	}
	let why: string | undefined;
	try {
		why = await shedEnded({ ...(await waysHere()), hypha, say });
	} catch (error) {
		const thrown = codesShown(messageOf(error).replace(/\.+$/, ""));
		why = `The ask stopped before it was done: ${thrown}.`;
	}
	say(why === undefined ? { kind: "shed", hypha } : { kind: "failed", why });
	return why === undefined ? 0 : 1;
}

/**
 * Prints each line `answer` says, one JSON object a line, and exits
 * with the code it answers once every line is taken.
 */
export async function answeredOut(
	answer: (say: (line: object) => void) => Promise<number>,
): Promise<never> {
	// What is printed and not yet taken is lost at an exit.
	const taken: Promise<void>[] = [];
	const code = await answer((line) => {
		const text = `${JSON.stringify(line)}\n`;
		taken.push(
			new Promise((resolve) => process.stdout.write(text, () => resolve())),
		);
	});
	await Promise.all(taken);
	process.exit(code);
}

/** Answers `shed` and exits, where `positionals` ask it; else nothing. */
export async function shedAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): Promise<void> {
	if (positionals[0] !== "shed") return;
	await answeredOut((say) => shedAnswered(positionals, values, say));
}
