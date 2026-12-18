/**
 * The carries from this machine that a hypha's sealing would leave
 * with no way to be settled.
 *
 * A session carried away leaves its trees on the machine it left
 * until a settle lets them go (settle.ts). A settle reads what the
 * carry left from the done file in the hypha's scratch, under
 * `handover/<this machine>/`, and holds each tree against the patch
 * and the bundle beside it. A hypha's sealing removes its scratch
 * (extensions/quest-workflow/verbs/scratch-removal.ts), the done
 * file with it: sealed on the machine left before that settle was
 * asked, every settle after it found no done file, and the trees
 * stood for good with nothing left that knew them a carry's.
 *
 * So a sealing asks here first, and leaves the scratch standing
 * while a carry is owed a settle. One is owed where all of these
 * hold, each read from this machine's own files:
 *
 * - Its done file lies in a handover folder this machine's own name
 *   is on, reached through no link, names the session its file is
 *   named for and the hypha asked of, and bears a stamp. One an
 *   older harness wrote bears none, so nothing is kept of its
 *   settles to say one ended, and a tree it names that the person
 *   works in would hold the scratch for good: it is owed nothing
 *   here, and its scratch goes as it did. Nor is the done file a
 *   carry writes under the hypha's own id, for the trees no session
 *   held: a node asks a settle of a session, so none is ever asked
 *   of it.
 * - No settle of the whole carry ended, by what this machine keeps
 *   of its settles in its own state (left-kept.ts), where no fenced
 *   command of the hypha writes. The record beside the done file
 *   says the same and is not asked: such a command can write it.
 * - A tree it names still stands here as a folder, read as a settle
 *   reads it, through a link.
 * - The session is still away on a carry from here (went.ts): one
 *   that came back, has run here since, or whose carry failed
 *   before anything started holds its trees itself, and no settle
 *   is coming for them.
 *
 * A done file that is there and can't be read says nothing either
 * way, and neither do those past the first few of a folder that
 * holds more than any carry writes, or one larger than a done file
 * grows: each is counted as unread, and a sealing leaves the scratch
 * for it as it does for a carry owed. Reading them all, whole, would
 * hold pi's one thread for as long as a fenced command chose to make
 * them.
 *
 * A sealing doesn't settle them itself. That the session landed is
 * for a settle's asker to know (settle.ts), and all a sealing could
 * read of it is the word home in the scratch, which a fenced command
 * can write: it would let trees go on a word no settle is asked on.
 * For the same reason what a sealing says names no settle to run:
 * the node asks one of the carries it ordered, and the session
 * carried asks one through its node, which that machine weighs.
 *
 * What a fenced command writes here costs disk and a sentence: a
 * done file it makes up keeps a scratch that would have gone, and
 * one it takes away lets the scratch go as it went before.
 *
 * Only a sealing asks here. This machine's node and its disk guard
 * take an ended hypha's scratch by rules of their own
 * (mycelium/src/share/exchange/scratch_swept.rs,
 * modules/disk-guard/README.md), and `pi-carry shed` empties one on
 * the node's order alone (shed-ended.ts).
 */

import { lstatSync, readdirSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, join } from "node:path";
import { count } from "../../ui/count.ts";
import { type NamesHere, namesHere } from "../machine/machine.ts";
import { stateDir } from "../paths.ts";
import {
	doneFileOf,
	doneNames,
	HANDOVER,
	handoverOf,
	readHandover,
	underHome,
} from "./handover.ts";
import { keptOf } from "./left-kept.ts";
import { shedsHere } from "./settle-temp.ts";

/** One session carried from this machine whose carry is owed a settle. */
export interface Unsettled {
	readonly session: string;
	/** How many of the trees its carry left still stand here. */
	readonly trees: number;
}

/** What this machine's handover of a hypha says of the carries from it. */
export interface LeftRead {
	/** The sessions whose carries are owed a settle, by their ids in order. */
	readonly owed: readonly Unsettled[];
	/** How many done files there say nothing either way. */
	readonly unread: number;
}

/** Which hypha's carries are asked after, and what a test names of the machine. */
export interface UnsettledAsked {
	/** Where hyphae's scratch folders lie. */
	readonly workspaces: string;
	readonly hypha: string;
	/** The home a done file's paths are within. */
	readonly home?: string;
	/** The names this machine reads for itself. */
	readonly names?: NamesHere;
	/** Where what the asks of a carry said is kept. */
	readonly state?: string;
	/**
	 * Whether a session is away on a carry from this machine, whose
	 * done files lie under `here`, that it hasn't come back from.
	 */
	readonly away?: (session: string, here: string) => boolean;
}

/**
 * The most done files of one handover folder a sealing reads. A carry
 * writes one a session, and a hypha has a handful of sessions.
 */
const MOST_DONE = 64;

/**
 * The largest done file a sealing reads, in bytes. One names a
 * session's trees and its notes in a few kilobytes; the share takes
 * files to 64 MiB, which read whole would hold pi's one thread.
 */
const LARGEST_DONE = 1024 * 1024;

/** State a settle keeps what it said under, as settle-recorded.ts names it. */
const STATE = "carry-settle";

/** Whether `error` says nothing lies at the path asked of. */
function missing(error: unknown): boolean {
	const code = (error as NodeJS.ErrnoException | undefined)?.code;
	return code === "ENOENT" || code === "ENOTDIR";
}

/** The done files a handover folder holds: the names read, and how many are left unread. */
interface Listed {
	readonly names: readonly string[];
	readonly unread: number;
}

const NONE: Listed = { names: [], unread: 0 };

/**
 * The done files in this machine's folder `machine` of the handover
 * at `handover`, the first {@link MOST_DONE} by name. None where
 * either is no folder: a link there leads where a fenced command
 * pointed it, to the done files of another hypha perhaps. One that
 * is there and won't list is one done file unread.
 */
function doneIn(handover: string, machine: string): Listed {
	try {
		const dir = join(handover, machine);
		if (!lstatSync(handover).isDirectory()) return NONE;
		if (!lstatSync(dir).isDirectory()) return NONE;
		const names = doneNames(readdirSync(dir)).sort();
		return {
			names: names.slice(0, MOST_DONE),
			unread: Math.max(0, names.length - MOST_DONE),
		};
	} catch (error) {
		return missing(error) ? NONE : { names: [], unread: 1 };
	}
}

/** Whether a tree a done file names at `path` stands under `home` as a folder. */
function stands(path: string, home: string): boolean {
	const at = underHome(path, home);
	if (!isAbsolute(at)) return false;
	try {
		return statSync(at).isDirectory();
	} catch {
		// Not there, or a path nothing could be read at, as one past a
		// file, too long or holding a NUL: a settle finds no tree there
		// either (settle.ts asks `existsSync`).
		return false;
	}
}

/**
 * What the done file at `file` says of `session`'s carry under
 * `asked.hypha`: how many of its trees stand where it is owed a
 * settle, nothing where it is owed none, and `unread` where the file
 * is there and says nothing either way.
 */
function owedBy(
	asked: UnsettledAsked,
	file: string,
	session: string,
	here: string,
	away: NonNullable<UnsettledAsked["away"]>,
): number | "unread" | undefined {
	const { hypha } = asked;
	let done: ReturnType<typeof readHandover>;
	try {
		const at = statSync(file);
		if (!at.isFile()) return undefined;
		if (at.size > LARGEST_DONE) return "unread";
		done = readHandover(file, true);
	} catch (error) {
		return missing(error) ? undefined : "unread";
	}
	if (done === undefined || typeof done.at !== "string") return undefined;
	if (done.session !== session || done.quest !== hypha) return undefined;
	const kept = keptOf(asked.state ?? stateDir(STATE), hypha, session, done.at);
	if (kept?.settled?.some(({ kind }) => kind === "settled")) return undefined;
	const home = asked.home ?? homedir();
	const trees = done.trees.filter(({ path }) => stands(path, home)).length;
	return trees === 0 || !away(session, here) ? undefined : trees;
}

/**
 * The carries from this machine under `asked.hypha` that are owed a
 * settle, and how many of its done files say nothing either way.
 * Neither where the hypha has no handover of this machine's.
 */
export function leftUnsettled(asked: UnsettledAsked): LeftRead {
	const { workspaces, hypha } = asked;
	const names = asked.names ?? namesHere();
	// Each asks of every scratch here, so one is made a name, and only
	// once a done file is asked of.
	const sheds = new Map<string, (session: string) => boolean>();
	const away =
		asked.away ??
		((session: string, here: string) => {
			const asks = sheds.get(here) ?? shedsHere(workspaces, here).away;
			sheds.set(here, asks);
			return asks(session);
		});
	// The name its node recorded, or with none recorded both it may go
	// by, as a settle finds its done file (settle-here.ts).
	const own =
		names.record === undefined
			? [...new Set([names.kept ?? names.hostname, names.hostname])]
			: [names.record];
	const handover = join(workspaces, hypha, HANDOVER);
	const owed = new Map<string, number>();
	let unread = 0;
	for (const here of own) {
		const listed = doneIn(handover, here);
		unread += listed.unread;
		for (const session of listed.names) {
			// The hypha's own done file, and one read under its other name.
			if (session === hypha || owed.has(session)) continue;
			const file = doneFileOf(handoverOf(workspaces, hypha, here), session);
			const trees = owedBy(asked, file, session, here, away);
			if (trees === "unread") unread += 1;
			else if (trees !== undefined) owed.set(session, trees);
		}
	}
	return {
		owed: [...owed]
			.map(([session, trees]) => ({ session, trees }))
			.sort((one, other) => (one.session < other.session ? -1 : 1)),
		unread,
	};
}

/** The most sessions a sealing names of those it keeps a scratch for. */
const SESSIONS_SAID = 3;

/** The sessions of `owed` as a sentence opens with them, the first few by id. */
function sessionsSaid(owed: readonly Unsettled[]): string {
	const ids = owed.slice(0, SESSIONS_SAID).map(({ session }) => session);
	const more = owed.length - ids.length;
	if (more > 0) return `Sessions ${ids.join(", ")} and ${more} more were`;
	if (ids.length === 1) return `Session ${ids[0]} was`;
	return `Sessions ${ids.slice(0, -1).join(", ")} and ${ids.at(-1)} were`;
}

/**
 * What a sealing says of the carries in `read` it keeps a hypha's
 * scratch for, after it says the folder stays: the trees this
 * machine holds, whose they are, who asks the settle that judges
 * them and how the session carried asks one sooner; and of the done
 * files that couldn't be read, who takes the folder. Nothing where
 * none is owed and every done file was read.
 */
export function unsettledSaid(read: LeftRead): string | undefined {
	const { owed, unread } = read;
	const said: string[] = [];
	if (owed.length > 0) {
		const trees = owed.reduce((sum, one) => sum + one.trees, 0);
		const one = owed.length === 1;
		said.push(
			`${sessionsSaid(owed)} carried from this machine and ${count(trees, "tree")} ${one ? "it" : "they"} left still ${trees === 1 ? "stands" : "stand"} here, which a settle judges by the ${one ? "record" : "records"} in that folder. This machine's node asks ${one ? "that settle once the session" : "each settle once its session"} has run a day where it went; ${one ? "the session asks it" : "a session asks its own"} sooner with \`hypha tree-release\` and \`machine\` naming this machine.`,
		);
	}
	if (unread > 0) {
		said.push(
			`That folder holds ${count(unread, "record")} of a carry from this machine that can't be read, so whether a tree such a carry left still stands here isn't known; this machine's node and its disk guard take the folder as they take any ended hypha's.`,
		);
	}
	return said.length === 0 ? undefined : said.join(" ");
}
