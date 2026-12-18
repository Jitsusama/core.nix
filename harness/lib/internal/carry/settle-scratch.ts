/**
 * Letting go, on the machine a session left, of what its hypha's
 * scratch still holds there, once the machine it landed on says it
 * holds all of it: `pi-carry settle <hypha> --session <id> --landed`.
 *
 * A carry packs a scratch into one archive beside its done file, and
 * the scratch itself stays where it was: what of it went is whole only
 * once its landing laid it, and the machine left was never told that
 * (settle-temp.ts). So two sessions moved off one machine left 17 GB
 * of scratch there between them, and a machine whose sessions have
 * all moved keeps a disk nothing reads.
 *
 * The landing says it now. Its word home (arrival-home.ts) names the
 * machine the session came from and, once the archive was held
 * against the scratch laid there and taken away (scratch-taken.ts),
 * that archive by name, bytes and SHA-256. The landing's node hands
 * that word to the node of the machine left, which pipes it here with
 * the name of the machine it came from, and judges nothing itself.
 *
 * What is let go can't be put back from here, so every doubt keeps
 * it. Nothing goes unless the word is of this session arrived whole
 * from this machine, stamped no earlier than this carry's done file,
 * and says the scratch was laid whole and its archive taken; the done
 * file names that one archive, nothing that stayed and is needed, and
 * no part that crossed ahead or apart; no session of the hypha is
 * seated here, the one carried among them; and this machine's own
 * copy of the archive, still beside its done file, is held against
 * the scratch (scratch-held.ts) and is the archive the landing took,
 * by bytes and sum. A done file gives no sum, so the copy is what
 * ties the landing's word to this carry: where it is gone, the
 * scratch stays.
 *
 * Then each entry right in the scratch is judged alone, but the
 * harness's own names and the temporary folder, which a settle of the
 * trees sheds by its own terms. One goes only where every file in it
 * is in that archive, standing here byte for byte as it went, or lies
 * under a path the done file says stayed and isn't needed; no process
 * stands in it or holds a file open in it; and no repository lies in
 * it. A file written since it was packed, and one made since, each
 * keeps its entry, and is said. Nothing goes at all where this
 * process can't see the machine's processes, as in a fence's own
 * process space.
 *
 * A machine takes none until an asking of it has named one that would
 * go: that asking lists each and leaves them. Every line said is
 * written in the machine's own record (settle-temp.ts's), and each
 * going before it begins, with the landing's word it rests on.
 *
 * What it doesn't do: touch a tree, the folder a session began in or
 * a temporary folder; take the archive's own copy, or anything else
 * under a harness name; take a scratch that crossed in parts or
 * followed a pass sent ahead. A file the archive holds that is gone
 * from here is no lack, so an asking cut short is taken up by the
 * next. Known wrong: a process that opens a file in an entry between the
 * look and the removal writes into a folder that is gone.
 */

import {
	type Dirent,
	existsSync,
	mkdirSync,
	readdirSync,
	realpathSync,
} from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { removeNamedIn } from "../files/remove-tree.ts";
import { isMachineName } from "../machine/machine.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { CLOCKS_DIFFER_MS } from "./arrival-home.ts";
import { sameMachine } from "./carried-join.ts";
import {
	doneFileOf,
	HANDOVER,
	type Handover,
	readHandover,
	sizeIn,
} from "./handover.ts";
import { heldFolder, NOT_HELD, saidOfHeld } from "./held-folder.ts";
import { messageOf } from "./message.ts";
import {
	BOUNDS,
	type Bounds,
	isHarnessOwn,
	packedSaidIn,
} from "./scratch-goes.ts";
import { type ArchiveSaid, held, quoted } from "./scratch-held.ts";
import { archiveNamedIn } from "./scratch-laid.ts";
import { WEIGHED_FOR_MS, WEIGHED_MOST } from "./scratch-tagged.ts";
import { archiveIn, laidWhole } from "./scratch-taken.ts";
import { recorded } from "./settle-temp.ts";

/** The folder right in a scratch that is its hypha's temporary one. */
const TMP = "tmp";

/** What a bare repository holds right in it, by which one is known. */
const BARE = ["HEAD", "objects", "refs"] as const;

/** A SHA-256 as a record writes one. */
const SUM = /^[0-9a-f]{64}$/;

/** Why the first asking on a machine takes none. */
const FIRST =
	"No settle on this machine had named an entry of a scratch that would go, so this one names it and takes none.";

/** One line said of a scratch left, or of one entry right in it. */
export interface LeftLine {
	/** As a settle's line of the temporary folder is (settle-temp.ts). */
	readonly kind: "scratch";
	/** The entry, whole; the scratch itself where nothing of it is judged. */
	readonly path: string;
	/** `listed`: it would go, and the machine had named none before it. */
	readonly did: "let go" | "listed" | "stays";
	/** The bytes its files hold. */
	readonly bytes?: number;
	readonly why?: string;
}

/** What a landing's word gives a letting-go to rest on. */
export interface Rests {
	/** The machine the session landed on, as its node was proved. */
	readonly on: string;
	/** The archive that machine held against the scratch it laid, and took. */
	readonly taken: ArchiveSaid & { readonly at: string };
}

/**
 * Whether `handed` reads as what a landing's node hands: the machine
 * it landed on, by a machine's name, and its arrival's word, a
 * record. What it says is judged by {@link restsOn}.
 */
export function isHanded(
	handed: unknown,
): handed is { on: string; arrival: Record<string, unknown> } {
	return (
		isRecord(handed) && isMachineName(handed.on) && isRecord(handed.arrival)
	);
}

/** The first path `done` says stayed and is needed, or how many it only counts. */
function neededIn(done: Handover): string | undefined {
	const said = packedSaidIn(done.scratch);
	if (said === undefined) {
		return "This carry's done file doesn't say what of the scratch stayed here, so whether something needed did can't be told.";
	}
	const needed = said.stayed.filter((one) => one.needed);
	const [first] = needed;
	if (first !== undefined) {
		return `This carry's done file says ${quoted(first.path)} stayed here and is needed, so this machine holds the only copy of it.`;
	}
	return said.stayedNeeded > 0
		? `This carry's done file counts ${said.stayedNeeded} needed that stayed here without naming them, so this machine holds the only copy of each.`
		: undefined;
}

/**
 * What `handed`, a landing's word of the carry `done` from the
 * machine `here`, gives a letting-go to rest on, or why it gives
 * none: this module's one judgement of the two records, which reads
 * no disk. The archive it names is still to be held against this
 * machine's own copy.
 */
export function restsOn(
	done: Handover,
	handed: unknown,
	here: string,
): Rests | { readonly why: string } {
	if (!isHanded(handed)) {
		return { why: "What was handed names no machine and its arrival." };
	}
	const { on, arrival } = handed;
	if (arrival.session !== done.session || arrival.whole !== true) {
		return {
			why: `What ${on} said isn't that this session arrived there whole.`,
		};
	}
	if (typeof arrival.from !== "string" || !sameMachine(arrival.from, here)) {
		return {
			why: `What ${on} said doesn't name this machine as the one the session came from, as a harness from before this doesn't.`,
		};
	}
	const came = Date.parse(String(arrival.at));
	if (!(Date.parse(String(done.at)) <= came + CLOCKS_DIFFER_MS)) {
		return {
			why: `What ${on} said is stamped before this carry's done file was written, so it is of an earlier carry.`,
		};
	}
	if (!laidWhole(arrival.scratch)) {
		return { why: `${on} doesn't say the scratch was laid whole there.` };
	}
	const taken = archiveIn(arrival.scratchTaken);
	if (taken === undefined || !SUM.test(taken.sha256)) {
		return {
			why: `${on} doesn't say it held the archive against the scratch it laid and took it away, by its bytes and SHA-256, so nothing says the scratch is whole there.`,
		};
	}
	const { scratch } = done;
	if (isRecord(scratch) && scratch.ahead !== undefined) {
		return {
			why: "Part of the scratch crossed ahead of the carry, and nothing here holds that part against what landed.",
		};
	}
	const name = archiveNamedIn(done);
	if (name === undefined) {
		return {
			why: "This carry's done file names no one archive the scratch went in, as one that crossed in parts doesn't, so none can be held against what landed.",
		};
	}
	if (name !== taken.file) {
		return {
			why: `${on} took an archive of another name than this carry's done file gives its own.`,
		};
	}
	const needed = neededIn(done);
	return needed === undefined ? { on, taken } : { why: needed };
}

/** One asking: the carry it settles, what was handed, and this machine's ways. */
export interface LeftAsked {
	/** This machine's handover folder for the hypha, holding the done file. */
	readonly from: string;
	/** The name this machine's carries lie under. */
	readonly here: string;
	readonly session: string;
	/** What the landing's node handed: `{on, arrival}`. */
	readonly handed: unknown;
	/** Whether this process is in a process space of its own. */
	readonly apart: boolean;
	/** Why a session of a hypha, any but the one named, may run here. */
	readonly seated: (hypha: string, but: string) => string | undefined;
	/** Why something live here stands in a folder, or nothing. */
	readonly holderOf: (folder: string) => Promise<string | undefined>;
	/**
	 * The process with a file open in a folder, nothing where none
	 * has, or `untold` where this machine can't say.
	 */
	readonly openIn: (folder: string) => Promise<number | "untold" | undefined>;
	/** The folder of this machine's record of what its settles said and took. */
	readonly state: string;
	/** What an archive may hold; {@link BOUNDS} unless a test names smaller. */
	readonly bounds?: Bounds;
	/** The clock, in milliseconds; this machine's unless a test names one. */
	readonly now?: () => number;
	readonly say: (line: LeftLine) => void;
}

const listedMark = (state: string): string => join(state, ".left-listed");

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
 * The scratch the handover folder `from` lies in, as the disk names
 * it, where neither it nor the way down to that folder is a link.
 */
function scratchOf(from: string, here: string): string | undefined {
	const scratch = dirname(dirname(from));
	const above = real(dirname(scratch));
	const top = real(scratch);
	if (above === undefined || top !== join(above, basename(scratch))) {
		return undefined;
	}
	return real(from) === join(top, HANDOVER, here) ? top : undefined;
}

/**
 * The paths `done` says stayed and aren't needed, as they lie in the
 * scratch `top`: what is made again wherever a session runs, so it
 * goes with its entry though no machine holds another copy.
 */
function unneededIn(done: Handover, top: string): string[] {
	const { scratch } = done;
	if (!isRecord(scratch) || !Array.isArray(scratch.stayed)) return [];
	return scratch.stayed.flatMap((one: unknown) => {
		if (!isRecord(one) || one.needed !== false) return [];
		if (typeof one.path !== "string") return [];
		const within = one.path.startsWith(`${top}/`)
			? one.path.slice(top.length + 1)
			: one.path;
		const path = within.replace(/\/+$/, "");
		return path === "" || path.startsWith("/") ? [] : [path];
	});
}

/** What a look through one entry found. */
type Looked =
	| { readonly bytes: number }
	| { readonly repository: string }
	/** Something in it that didn't go and isn't said to be made again. */
	| { readonly only: string }
	| undefined;

/**
 * Looks through the entry `name` of the scratch `top`: the bytes its
 * files hold where each of them `went`; or the first repository lying
 * in it, a bare one too; or the first thing that didn't go; or
 * nothing where it holds more entries than are looked through, the
 * look ran out of time or a folder of it can't be read. No link is
 * followed, and one is asked after as a file is.
 */
async function lookedThrough(
	top: string,
	name: string,
	went: (path: string) => boolean,
	until: number,
	now: () => number,
): Promise<Looked> {
	let bytes = 0;
	let entries = 0;
	try {
		const first = await lstat(join(top, name));
		if (!first.isDirectory()) {
			if (name === ".git") return { repository: name };
			return went(name) ? { bytes: first.size } : { only: name };
		}
		const folders = [name];
		for (let at = folders.pop(); at !== undefined; at = folders.pop()) {
			if (now() > until) return undefined;
			// Read whole before any of it is judged, so a repository is
			// said as one and not by the first of its own files.
			const inIt: Dirent[] = [];
			for await (const entry of await opendir(join(top, at))) {
				entries += 1;
				if (entries > WEIGHED_MOST) return undefined;
				inIt.push(entry);
			}
			const names = new Set(inIt.map((entry) => entry.name));
			if (names.has(".git") || BARE.every((one) => names.has(one))) {
				return { repository: at };
			}
			for (const entry of inIt) {
				const path = `${at}/${entry.name}`;
				if (entry.isDirectory()) folders.push(path);
				else if (!went(path)) return { only: path };
				else if (entry.isFile()) bytes += (await lstat(join(top, path))).size;
			}
		}
	} catch {
		// A folder of it not ours to read: what it holds isn't known.
		return undefined;
	}
	return { bytes };
}

/** One asking, with what it read once for every entry. */
interface Pass {
	readonly asked: LeftAsked;
	readonly hypha: string;
	/** The scratch, as the disk names it. */
	readonly top: string;
	readonly rests: Rests;
	/** Whether a path in the scratch went with the carry or is made again. */
	readonly went: (path: string) => boolean;
	/** The files the archive holds that stand newer here than they went. */
	readonly newer: readonly string[];
	/** Whether an asking before this one named an entry that would go. */
	readonly listed: boolean;
	readonly now: () => number;
}

/** Says `line` and writes it in the machine's record; answers whether it was written. */
function said(
	asked: LeftAsked,
	hypha: string,
	now: () => number,
	line: LeftLine | object,
): boolean {
	if ("kind" in line) asked.say(line as LeftLine);
	const { session, state } = asked;
	return recorded(state, now(), { hypha, session, ...line });
}

/** Whether `path` is `folder` or lies in it, each as it lies in the scratch. */
const within = (path: string, folder: string): boolean =>
	path === folder || path.startsWith(`${folder}/`);

/**
 * Lets the one entry `name` go, or says why it stays; answers whether
 * it was named as one that would go on a machine that had named none.
 */
async function shedOne(pass: Pass, name: string): Promise<boolean> {
	const { asked, hypha, top, now } = pass;
	const path = join(top, name);
	const line = { kind: "scratch", path } as const;
	const stays = (why: string): boolean => {
		said(asked, hypha, now, { ...line, did: "stays", why });
		return false;
	};
	const newer = pass.newer.find((one) => within(one, name));
	if (newer !== undefined) {
		return stays(
			`${quoted(newer)} was written here after it was packed, so this machine holds the newer one.`,
		);
	}
	const holder = await asked.holderOf(path);
	if (holder !== undefined) return stays(holder);
	const open = await asked.openIn(path);
	if (open === "untold") {
		return stays(
			"This machine doesn't say which files its processes hold open, so whether one works in it can't be told.",
		);
	}
	if (open !== undefined)
		return stays(`Process ${open} has a file open in it.`);
	const looked = await lookedThrough(
		top,
		name,
		pass.went,
		now() + WEIGHED_FOR_MS,
		now,
	);
	if (looked === undefined) {
		return stays(
			`It holds more than ${WEIGHED_MOST} entries or couldn't be read through in ${WEIGHED_FOR_MS / 1000} seconds, so whether all of it went can't be told.`,
		);
	}
	if ("repository" in looked) {
		return stays(`A repository lies in it at ${quoted(looked.repository)}.`);
	}
	if ("only" in looked) {
		return stays(
			`${quoted(looked.only)} is neither in the archive that went nor named by the done file as made again, so this machine holds the only copy of it.`,
		);
	}
	if (!pass.listed) {
		said(asked, hypha, now, { ...line, did: "listed", ...looked, why: FIRST });
		return true;
	}
	const folder = heldFolder(top);
	if (folder === undefined) return stays(`${top} ${NOT_HELD}.`);
	try {
		const going = { path, did: "going", ...looked, rests: pass.rests };
		if (!said(asked, hypha, now, going)) {
			return stays(
				"It couldn't be written down in this machine's record before it goes, so it stays.",
			);
		}
		removeNamedIn(folder.at, name);
	} catch (error) {
		return stays(
			`It wouldn't go whole, and part of it may be gone: ${saidOfHeld(folder, top, error)}`,
		);
	} finally {
		folder.close();
	}
	said(asked, hypha, now, { ...line, did: "let go", ...looked });
	return false;
}

/**
 * The entries right in the scratch `top` that an asking judges, in
 * the order of their names: all but the harness's own and the
 * temporary folder.
 */
function entriesOf(top: string): string[] {
	return readdirSync(top)
		.filter((name) => !isHarnessOwn(name) && name.toLowerCase() !== TMP)
		.sort();
}

/**
 * What this machine's own copy of the archive `rests` names says,
 * held against the scratch `top`: each path it holds and the files
 * that stand newer, or why nothing rests on it.
 */
function ownCopy(
	asked: LeftAsked,
	done: Handover,
	top: string,
	rests: Rests,
):
	| { readonly holds: ReadonlySet<string>; readonly newer: readonly string[] }
	| { readonly why: string } {
	const { on, taken } = rests;
	const holds = new Set<string>();
	const bytes = sizeIn(done, taken.file);
	const proof = held({
		archive: join(asked.from, taken.file),
		scratch: top,
		bounds: asked.bounds ?? BOUNDS,
		...(bytes === undefined ? {} : { bytes }),
		// Only what stands as it went has its copy in the archive.
		leftHere: (entry, how) => {
			if (how === "same") holds.add(entry.path);
		},
	});
	if (proof === undefined) {
		return {
			why: `This machine's own copy of the archive is gone from beside its done file, so nothing here says which carry ${on} laid.`,
		};
	}
	if ("why" in proof) {
		return {
			why: `This machine's own copy of the archive doesn't hold against the scratch: ${proof.why}.`,
		};
	}
	const { archive } = proof;
	if (archive.bytes !== taken.bytes || archive.sha256 !== taken.sha256) {
		return {
			why: `This machine's own copy of the archive is another, by its bytes or its SHA-256, than the one ${on} took, so ${on} laid another carry's.`,
		};
	}
	return { holds, newer: proof.newer };
}

/**
 * Lets go of what the scratch of the carry in `asked.from` still
 * holds, entry by entry, or says in one line why the scratch stays;
 * answers whether there was a carry of the session to judge. Never
 * throws: what it can't do it says as a scratch that stays.
 */
export async function shedLeft(asked: LeftAsked): Promise<boolean> {
	const now = asked.now ?? Date.now;
	const done = readHandover(doneFileOf(asked.from, asked.session));
	const hypha = basename(dirname(dirname(asked.from)));
	// The hypha is the one the handover folder lies in, whatever a done
	// file a fenced command may have written names.
	if (done === undefined || done.quest !== hypha) return false;
	const whole = dirname(dirname(asked.from));
	const stays = (why: string): boolean => {
		said(asked, hypha, now, {
			kind: "scratch",
			path: whole,
			did: "stays",
			why,
		});
		return true;
	};
	try {
		if (asked.apart) {
			return stays(
				"This settle runs in a process space of its own, where it can't see whether a process of the machine works in the scratch, so nothing of it goes.",
			);
		}
		const top = scratchOf(asked.from, asked.here);
		if (top === undefined) {
			return stays(
				"A link stands on the way to the scratch or to its handover folder, so what lies there may be another's.",
			);
		}
		const rests = restsOn(done, asked.handed, asked.here);
		if ("why" in rests) return stays(rests.why);
		// None is left out: the session carried may have come back since.
		const seated = asked.seated(hypha, "");
		if (seated !== undefined) return stays(seated);
		const listed = existsSync(listedMark(asked.state));
		const copy = ownCopy(asked, done, top, rests);
		if ("why" in copy) return stays(copy.why);
		const unneeded = unneededIn(done, top);
		const went = (path: string): boolean =>
			copy.holds.has(path) || unneeded.some((one) => within(path, one));
		const pass = { asked, hypha, top, rests, went, listed, now, ...copy };
		let named = false;
		for (const name of entriesOf(top)) {
			if (await shedOne(pass, name)) named = true;
		}
		if (named) {
			mkdirSync(asked.state, { recursive: true });
			writeWhole(listedMark(asked.state), `${new Date(now()).toISOString()}\n`);
		}
		return true;
	} catch (error) {
		return stays(`The scratch couldn't be looked at: ${messageOf(error)}`);
	}
}
