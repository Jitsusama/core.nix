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
 * no part that crossed ahead, and no other session's done
 * file beside it says something needed stayed; this machine's own
 * records say the session is away on a carry it hasn't come back
 * from; no session of the hypha is seated here, the one carried
 * among them; and this machine's own copy of the archive, still
 * beside its done file, is held against the scratch
 * (scratch-held.ts) and is the archive the landing took, by bytes
 * and sum. A done file gives no sum, so the copy is what ties the
 * landing's word to this carry: where it is gone, the scratch stays.
 *
 * A scratch past one archive left in parts, packed under
 * `bulk/<this machine>/` right in it, and stood here twice: the
 * files and the parts. It goes the same way, on the landing's word
 * that one laying there counted, laid and took every part
 * (scratch-parts-taken.ts), held against this machine's own parts,
 * each summed here and held against the scratch
 * (settle-scratch-parts.ts). The files go and the parts stay, as
 * the archive's own copy does.
 *
 * That word is no more than a claim: it lies, on the machine landed
 * on, where a fenced command of the hypha can write, as its record
 * and the archive there do. What makes letting go safe is that this
 * machine's own copy of the archive, or its own parts, stays, so
 * each file that goes for standing in it is still in that copy.
 * Nothing may take that copy on the strength of the same word.
 *
 * Then each entry right in the scratch is judged alone, but the
 * harness's own names and the temporary folder, which a settle of the
 * trees sheds by its own terms. One goes only where every file in it
 * is in that archive, standing here byte for byte as it went and
 * unwritten since it was held against it, or lies under a folder the
 * done file says stayed that this machine's own rules call made
 * again (build output by its name, a cache by its tag); no process
 * stands in it or holds a file open in it; no repository lies in it;
 * the landing left none of its files unlaid; and the hypha's share
 * doesn't name it, since a file removed from a folder named for
 * sharing is taken away on every machine sharing it. A file written
 * since it was packed, and one made since, each keeps its entry, and
 * is said. Nothing goes at all where this process can't see the
 * machine's processes, as in a fence's own process space.
 *
 * A machine takes none until an asking of it has named one that would
 * go: that asking lists each and leaves them, and the same asking
 * made again takes them. Nothing of an asking is kept but that mark
 * and its lines, so one may be made again with the same word as
 * often as a node likes; a landing says its word once more when it
 * takes the archive, and whoever hands it on asks once for each.
 * Every line said is written in the machine's own record
 * (settle-temp.ts's), and each going before it begins, with the
 * landing's word it rests on.
 *
 * What it doesn't do: touch a tree, the folder a session began in or
 * a temporary folder; take the archive's own copy, the parts, or
 * anything else under a harness name; or take a scratch that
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
	type Stats,
} from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { removalReason, removeNamedIn } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import {
	doneFileOf,
	doneNames,
	HANDOVER,
	type Handover,
	readHandover,
	sizeIn,
} from "./handover.ts";
import { heldFolder, NOT_HELD } from "./held-folder.ts";
import { messageOf } from "./message.ts";
import {
	BOUNDS,
	type Bounds,
	isHarnessOwn,
	NIX_LINK,
	packedSaidIn,
	staysByName,
	WHY,
} from "./scratch-goes.ts";
import { held, quoted } from "./scratch-held.ts";
import { partsNamedIn } from "./scratch-parts.ts";
import { isTagged, WEIGHED_FOR_MS, WEIGHED_MOST } from "./scratch-tagged.ts";
import { countedFor, type PartLine, shedParts } from "./settle-parts-spent.ts";
import {
	type OwnCopy,
	ownParts,
	type Stood,
	stoodAs,
} from "./settle-scratch-parts.ts";
import {
	isHanded,
	neededIn,
	placedIn,
	type Rests,
	restsOn,
	unlaidIn,
} from "./settle-scratch-rests.ts";
import { recorded } from "./settle-temp.ts";

/** The folder right in a scratch that is its hypha's temporary one. */
const TMP = "tmp";

/** What a bare repository holds right in it, by which one is known. */
const BARE = ["HEAD", "objects", "refs"] as const;

/** Why the first asking on a machine takes none. */
const FIRST =
	"No settle on this machine had named an entry of a scratch that would go, so this one names it and takes none. The same asking made again takes it.";

/** One line said of a scratch left, or of one entry right in it. */
export interface LeftLine {
	/** As a settle's line of the temporary folder is (settle-temp.ts). */
	readonly kind: "scratch";
	/** The entry, whole; the scratch itself where nothing of it is judged. */
	readonly path: string;
	/**
	 * `listed`: it would go, and the machine had named none before it.
	 * `kept`: its removal began and didn't finish, so part may be gone.
	 */
	readonly did: "let go" | "listed" | "stays" | "kept";
	/** The bytes its files hold. */
	readonly bytes?: number;
	readonly why?: string;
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
	/**
	 * Whether this machine's own records say a session is away on a
	 * carry from here that it hasn't come back from.
	 */
	readonly away: (session: string) => boolean;
	/**
	 * The folders of a hypha's scratch that its share names, or
	 * `unread` where this machine can't say which are.
	 */
	readonly shared: (hypha: string) => readonly string[] | "unread";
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
	readonly say: (line: LeftSaid) => void;
}

/** A line a letting-go says: of the scratch's entries, or of a part of it. */
export type LeftSaid = LeftLine | PartLine;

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
 * Whether what lies at `path` in the scratch `top` is made again
 * wherever a session runs, by this machine's own rules as it stands
 * now: build output by its name, a folder or a link, but under a
 * name a build links its result by only a link, since a folder so
 * named may be a session's own; or a folder its tag marks a cache.
 */
async function madeAgainHere(top: string, path: string): Promise<boolean> {
	const last = basename(path);
	try {
		const stands = await lstat(join(top, path));
		if (staysByName(last, !path.includes("/")) === WHY.built) {
			const linked = NIX_LINK.test(last.toLowerCase());
			return stands.isSymbolicLink() || (stands.isDirectory() && !linked);
		}
		return stands.isDirectory() && (await isTagged(join(top, path)));
	} catch {
		// Nothing there, or not ours to read: nothing says it is made again.
		return false;
	}
}

/**
 * The paths `done` says stayed and aren't needed, as they lie in the
 * scratch `top`, where this machine's own rules call each made again
 * ({@link madeAgainHere}): it goes with its entry though no machine
 * holds another copy, so a done file's word alone, which a fenced
 * command can write, lets none go.
 */
async function madeAgainIn(done: Handover, top: string): Promise<string[]> {
	const { scratch } = done;
	if (!isRecord(scratch) || !Array.isArray(scratch.stayed)) return [];
	const paths: string[] = [];
	for (const one of scratch.stayed as unknown[]) {
		if (!isRecord(one) || one.needed !== false) continue;
		if (typeof one.path !== "string") continue;
		const within = one.path.startsWith(`${top}/`)
			? one.path.slice(top.length + 1)
			: one.path;
		const path = placedIn(within);
		if (path === undefined) continue;
		if (await madeAgainHere(top, path)) paths.push(path);
	}
	return paths;
}

/** What of the scratch went, as one asking read it. */
interface Went {
	/** Whether a path in the scratch went with the carry or is made again. */
	readonly went: (path: string) => boolean;
	/**
	 * Whether the file at a path, as it stands now, is still the one
	 * that was held against the archive; so too one the archive
	 * doesn't hold, which is made again.
	 */
	readonly asHeld: (path: string, now: Stats) => boolean;
}

/** What a look through one entry found. */
type Looked =
	| { readonly bytes: number }
	| { readonly repository: string }
	/** Something in it that didn't go and isn't said to be made again. */
	| { readonly only: string }
	/** A file in it written since it was held against the archive. */
	| { readonly since: string }
	| undefined;

/**
 * Looks through the entry `name` of the scratch `top`: the bytes its
 * files hold where each of them `went`; or the first repository lying
 * in it, a bare one too; or the first thing that didn't go; or the
 * first file written since it was held against the archive; or
 * nothing where it holds more entries than are looked through, the
 * look ran out of time or a folder of it can't be read. No link is
 * followed, and one is asked after as a file is.
 */
async function lookedThrough(
	top: string,
	name: string,
	{ went, asHeld }: Went,
	until: number,
	now: () => number,
): Promise<Looked> {
	let bytes = 0;
	let entries = 0;
	try {
		const first = await lstat(join(top, name));
		if (!first.isDirectory()) {
			if (name === ".git") return { repository: name };
			if (!went(name)) return { only: name };
			return asHeld(name, first) ? { bytes: first.size } : { since: name };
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
				else if (entry.isFile()) {
					const stands = await lstat(join(top, path));
					if (!asHeld(path, stands)) return { since: path };
					bytes += stands.size;
				}
			}
		}
	} catch {
		// A folder of it not ours to read: what it holds isn't known.
		return undefined;
	}
	return { bytes };
}

/** One asking, with what it read once for every entry. */
interface Pass extends Went {
	readonly asked: LeftAsked;
	readonly hypha: string;
	/** The scratch, as the disk names it. */
	readonly top: string;
	readonly rests: Rests;
	/** The files the archive holds that stand newer here than they went. */
	readonly newer: readonly string[];
	/** The files the landing left unlaid, a newer one standing there. */
	readonly unlaid: readonly string[];
	/** Whether an asking before this one named an entry that would go. */
	readonly listed: boolean;
	readonly now: () => number;
	/** What was handed counted of this carry's parts, and those parts here. */
	readonly spent: Pick<Parameters<typeof shedParts>[0], "own" | "counted">;
}

/** Says `line` and writes it in the machine's record; answers whether it was written. */
function said(
	asked: LeftAsked,
	hypha: string,
	now: () => number,
	line: LeftSaid | object,
): boolean {
	if ("kind" in line) asked.say(line as LeftSaid);
	const { session, state } = asked;
	return recorded(state, now(), { hypha, session, ...line });
}

/** Whether `path` is `folder` or lies in it, each as it lies in the scratch. */
const within = (path: string, folder: string): boolean =>
	path === folder || path.startsWith(`${folder}/`);

/** Why nothing goes where what the hypha shares can't be read. */
const SHARE_UNREAD =
	"This machine's record of what its hypha shares can't be read, so which folders of the scratch are named for sharing can't be told.";

/** What marks a folder the share moved aside beside itself (mycelium's ended.rs). */
const MOVED_ASIDE = ".before-share-";

/**
 * Why the hypha's share keeps the entry `name`, as its record reads
 * now: a folder named between two reads of it is shared by then. A
 * folder the share moved aside when another machine's took its place
 * is the only copy of what it held, and stays too.
 */
function sharedNow(pass: Pass, name: string): string | undefined {
	if (name.startsWith(".") && name.includes(MOVED_ASIDE)) {
		return "Its hypha's share moved it aside here when another machine's copy took its place, so this machine holds the only copy of it.";
	}
	const shared = pass.asked.shared(pass.hypha);
	if (shared === "unread") return SHARE_UNREAD;
	return shared.includes(name)
		? "Its hypha's share names it for sharing, so a file removed from it here is taken away on every machine sharing it."
		: undefined;
}

/**
 * Why the entry `name` stays whatever a look through it finds: a
 * file of it standing newer here, one the landing left unlaid, or
 * the hypha's share keeping it.
 */
function staysUnlooked(pass: Pass, name: string): string | undefined {
	const newer = pass.newer.find((one) => within(one, name));
	if (newer !== undefined) {
		return `${quoted(newer)} was written here after it was packed, so this machine holds the newer one.`;
	}
	const unlaid = pass.unlaid.find((one) => within(one, name));
	if (unlaid !== undefined) {
		return `${pass.rests.on} left ${quoted(unlaid)} unlaid, a newer one standing there, so this machine holds the only copy of it as it went.`;
	}
	return sharedNow(pass, name);
}

/** Why the entry at `path` stays for what a `looked` through it found, or its bytes. */
function staysLooked(
	looked: Looked,
	went: string,
): string | { readonly bytes: number } {
	if (looked === undefined) {
		return `It holds more than ${WEIGHED_MOST} entries or couldn't be read through in ${WEIGHED_FOR_MS / 1000} seconds, so whether all of it went can't be told.`;
	}
	if ("repository" in looked) {
		return `A repository lies in it at ${quoted(looked.repository)}.`;
	}
	if ("only" in looked) {
		return `${quoted(looked.only)} is neither in ${went} that went nor made again by this machine's rules, so this machine holds the only copy of it.`;
	}
	if ("since" in looked) {
		return `${quoted(looked.since)} was written here since it was held against ${went}, so this machine holds the newer one.`;
	}
	return looked;
}

/** Why something live keeps the entry at `path`, asked as late as may be. */
async function liveIn(
	asked: LeftAsked,
	path: string,
): Promise<string | undefined> {
	const holder = await asked.holderOf(path);
	if (holder !== undefined) return holder;
	const open = await asked.openIn(path);
	if (open === "untold") {
		return "This machine doesn't say which files its processes hold open, so whether one works in it can't be told.";
	}
	return open === undefined
		? undefined
		: `Process ${open} has a file open in it.`;
}

/** What became of one entry: `listed` on a machine that had named none. */
type Became = "stays" | "listed" | "let go" | "kept";

/** Lets the one entry `name` go, or says why it stays. */
async function shedOne(pass: Pass, name: string): Promise<Became> {
	const { asked, hypha, top, now } = pass;
	const path = join(top, name);
	const line = { kind: "scratch", path } as const;
	const stays = (why: string): Became => {
		said(asked, hypha, now, { ...line, did: "stays", why });
		return "stays";
	};
	const unlooked = staysUnlooked(pass, name);
	if (unlooked !== undefined) return stays(unlooked);
	const looked = staysLooked(
		await lookedThrough(top, name, pass, now() + WEIGHED_FOR_MS, now),
		"taken" in pass.rests ? "the archive" : "the parts",
	);
	if (typeof looked === "string") return stays(looked);
	// Asked after the look, which may take long, and so nearest the
	// removal: what began to work in it meanwhile keeps it.
	const live = await liveIn(asked, path);
	if (live !== undefined) return stays(live);
	if (!pass.listed) {
		said(asked, hypha, now, { ...line, did: "listed", ...looked, why: FIRST });
		return "listed";
	}
	// Each read again, nearest the removal: a session seated, or the
	// folder named for sharing, since the asking began keeps it.
	const kept = asked.seated(hypha, "") ?? sharedNow(pass, name);
	if (kept !== undefined) return stays(kept);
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
		// What the system's own tool said names files in the entry, an
		// earlier writer's choice of words, so only pi's own is passed on.
		const reason = removalReason(error) ?? "the system's rm refused it";
		const why = `Its removal began and didn't finish, so part of it may be gone. The same asking made again takes what is left of it: ${reason.replaceAll(folder.at, () => top)}`;
		said(asked, hypha, now, { ...line, did: "kept", why });
		return "kept";
	} finally {
		folder.close();
	}
	said(asked, hypha, now, { ...line, did: "let go", ...looked });
	return "let go";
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
 * or its own parts where the scratch went in parts, held against
 * the scratch `top`: each file it holds that stands as it went, as
 * it stood then, and the files that stand newer, or why nothing
 * rests on it.
 */
function ownCopy(
	asked: LeftAsked,
	done: Handover,
	top: string,
	rests: Rests,
): OwnCopy | { readonly why: string } {
	const { on } = rests;
	if (!("taken" in rests)) {
		const parts = partsNamedIn(done);
		return typeof parts === "object"
			? ownParts({ top, here: asked.here, parts, on })
			: { why: "This carry's done file names no parts by now." };
	}
	const { taken } = rests;
	const holds = new Map<string, Stood>();
	const bytes = sizeIn(done, taken.file);
	const proof = held({
		archive: join(asked.from, taken.file),
		scratch: top,
		bounds: asked.bounds ?? BOUNDS,
		...(bytes === undefined ? {} : { bytes }),
		// Nothing is flushed: the archive stays, and what stands goes.
		flush: { file() {}, folder() {} },
		// Only a file that stands as it went has its copy in the archive:
		// a folder it names may stand here as a file made since.
		leftHere: (entry, how, stood) => {
			if (how === "same" && !entry.folder && stood !== undefined) {
				holds.set(entry.path, stoodAs(stood));
			}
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
 * Why another session's done file in the handover folder `from`
 * keeps the scratch, which is its hypha's and so theirs too: one
 * that can't be read, or that says something needed stayed here.
 */
function othersKeep(from: string, session: string): string | undefined {
	for (const name of doneNames(readdirSync(from))) {
		if (name === session) continue;
		const other = readHandover(doneFileOf(from, name));
		if (other === undefined) {
			return `The done file of ${quoted(name)}, carried from this hypha too, can't be read, so what it says stayed here can't be told.`;
		}
		const needed = neededIn(
			packedSaidIn(other.scratch),
			`The done file of ${quoted(name)}, carried from this hypha too,`,
		);
		if (needed !== undefined) return needed;
	}
	return undefined;
}

/**
 * What one asking reads once for every entry of the scratch `top`,
 * or why the scratch stays whole.
 */
async function passOf(
	asked: LeftAsked,
	done: Handover,
	top: string,
	now: () => number,
): Promise<Pass | { readonly why: string }> {
	const { session, handed } = asked;
	const hypha = done.quest;
	const rests = restsOn(done, handed, asked.here);
	if ("why" in rests) return rests;
	const others = othersKeep(asked.from, session);
	if (others !== undefined) return { why: others };
	if (!asked.away(session)) {
		return {
			why: "This machine's own records don't say the session is away on a carry it hasn't come back from, so the scratch here may be the one it works in.",
		};
	}
	// None is left out: the session carried may have come back since.
	const seated = asked.seated(hypha, "");
	if (seated !== undefined) return { why: seated };
	if (asked.shared(hypha) === "unread") return { why: SHARE_UNREAD };
	const listed = existsSync(listedMark(asked.state));
	const counted = countedFor(handed, done);
	// Nothing is read where no entry is left to judge and no part to
	// let go: an asking made again once all went would sum this
	// machine's copy for no line.
	const copy: OwnCopy | { readonly why: string } =
		entriesOf(top).length === 0 && counted === undefined
			? { holds: new Map<string, Stood>(), newer: [] }
			: ownCopy(asked, done, top, rests);
	if ("why" in copy) return copy;
	const made = await madeAgainIn(done, top);
	const { holds, newer } = copy;
	const unlaid = isHanded(handed) ? unlaidIn(handed.arrival.scratch) : [];
	return {
		asked,
		hypha,
		top,
		rests,
		newer,
		unlaid: unlaid ?? [],
		listed,
		now,
		spent: { own: copy.parts, counted },
		went: (path) => holds.has(path) || made.some((one) => within(path, one)),
		asHeld: (path, stands) => {
			const stood = holds.get(path);
			if (stood === undefined) return true;
			const as = stoodAs(stands);
			return (
				as.place === stood.place &&
				as.size === stood.size &&
				as.written === stood.written &&
				as.changed === stood.changed
			);
		},
	};
}

/**
 * Lets go of what the scratch of the carry in `asked.from` still
 * holds, entry by entry, or says in one line why the scratch stays;
 * answers whether there was a carry of the session to judge, and
 * `kept` where a removal of it began and didn't finish. Never throws:
 * what it can't do it says as a scratch that stays.
 */
export async function shedLeft(asked: LeftAsked): Promise<boolean | "kept"> {
	const now = asked.now ?? Date.now;
	const done = readHandover(doneFileOf(asked.from, asked.session));
	const hypha = basename(dirname(dirname(asked.from)));
	// The hypha is the one the handover folder lies in, and the session
	// the one asked of, whatever a done file a fenced command may have
	// written names.
	if (done === undefined || done.quest !== hypha) return false;
	if (done.session !== asked.session) return false;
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
		const pass = await passOf(asked, done, top, now);
		if ("why" in pass) return stays(pass.why);
		const became = new Set<Became>();
		for (const name of entriesOf(top)) became.add(await shedOne(pass, name));
		shedParts({
			...pass.spent,
			top,
			here: asked.here,
			on: pass.rests.on,
			state: asked.state,
			kept: became.has("kept"),
			now,
			said: (line) => said(asked, hypha, now, line),
		});
		if (became.has("listed")) {
			mkdirSync(asked.state, { recursive: true });
			writeWhole(listedMark(asked.state), `${new Date(now()).toISOString()}\n`);
		}
		return became.has("kept") ? "kept" : true;
	} catch (error) {
		return stays(`The scratch couldn't be looked at: ${messageOf(error)}`);
	}
}
