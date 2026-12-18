/**
 * Packs a pass ahead of a carry (scratch-ahead.ts), and the last of
 * them, which is the carry's own.
 *
 * A pass walks the scratch as a carry that packs it in parts does,
 * by the same rules on the same bounds (scratch-parts-packed.ts),
 * tells each file written again by what a look at it says, and
 * writes what changed since the last pass known to have landed as
 * parts under `bulk/<this machine>/`, where a node's road for large
 * files takes them from. Then it writes down what it sent, in this
 * machine's state as a laying's record is (scratch-parts-record.ts),
 * and only then the ahead file in the handover, which is what lets
 * a node send the pass: a pass the record doesn't know is never on
 * the road. A scratch that packs and lays within two seconds of a
 * move is sent no pass at all, unless its session's trees were
 * named to go beside it ({@link How.trees}): then the pass holds
 * nothing of the scratch and says so, numbered and written down as
 * any pass is, so a node binds it and has it laid as it would any
 * other, and the scratch goes whole with its carry.
 *
 * The parts are a second copy of what changed, on the disk the
 * session runs on, until the node has sent them: a pass takes out
 * its session's earlier passes' parts before it writes its own, and
 * writes none that would take the disk past the line a carry's
 * parts are held to.
 *
 * A file a pass can't read, or one written since the walk looked
 * at it, is kept as not sent, so the next pass sends it.
 *
 * The last pass is packed by the carry, with its session's jobs
 * stopped: what changed since the pass the order says stands at
 * the landing goes in the carry's one archive, beside its session,
 * and its done file says under `scratch.ahead` which pass it
 * follows, the paths gone since, and what the scratch then holds in
 * all ({@link wholeOf}), for the landing to count its folder
 * against. Where the record here doesn't know that pass as one it
 * could build on, what changed is past one archive, or a file was
 * left out of it, which the sum could then not speak for, there is
 * no last pass and the carry packs its scratch whole, as it always
 * has; its done file then says why under `aheadNot`
 * ({@link packedLeaving}).
 * The last pass is held to no line of the disk: it is one archive
 * of what changed, no more than the one a scratch packed whole
 * writes there, which no line holds, and a full disk is what a
 * session is moved off.
 */

import { lstatSync, mkdirSync, readFileSync } from "node:fs";
import { copyFile, readdir, rename, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { errnoOf } from "../files/errno.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { HANDOVER } from "./handover.ts";
import { messageOf } from "./message.ts";
import {
	A_FOLDER,
	type AheadSaid,
	aheadFileOf,
	aheadPartOf,
	aheadWritten,
	type Changed,
	changedSince,
	isAheadPartOf,
	landedAt,
	nextPass,
	type Sent,
	type Standing,
	sentAfter,
	sentRead,
	sentWritten,
	signatureOf,
	worthAhead,
} from "./scratch-ahead.ts";
import { HELD_BY_ANOTHER, heldAlone } from "./scratch-ahead-held.ts";
import { type Whole, wholeOf } from "./scratch-counted.ts";
import {
	packedSaid,
	type Stayed,
	type StayedSaid,
	type StayedWeighed,
} from "./scratch-goes.ts";
import { type Going, saidAt } from "./scratch-going.ts";
import { planned, scratchArchiveOf } from "./scratch-packed.ts";
import { type Part, partsFolderOf } from "./scratch-parts.ts";
import {
	type AheadStands,
	LIMITS,
	type Limits,
	type Names,
	packedWhole,
	splitOf,
	type Wrote,
	whyNoParts,
	written,
} from "./scratch-parts-packed.ts";
import { recordOf } from "./scratch-parts-record.ts";
import { handoverMade } from "./stage.ts";

/** The name, in this machine's state, the passes sent are kept under. */
const KEPT = "carry-ahead";

/** The name, in this machine's state, the hold on a session's passes is kept under. */
const HELD = "carry-ahead-packs";

/** Why a file a pass packed is kept as not sent. */
const WRITTEN_WHILE = "it was written while it was packed";

/** Why a scratch a move packs and lays in time is sent no pass. */
const GOES_IN_TIME = "it packs and lays within two seconds of a move";

/** A scratch, the session whose it is, and the machine it is sent to. */
export interface Passing {
	/** The quest's scratch folder. */
	readonly scratch: string;
	readonly quest: string;
	readonly session: string;
	/** The machine the session runs on. */
	readonly machine: string;
	/** The machine the passes are for. */
	readonly to: string;
	/** The trees a carry would take, which go by their own road. */
	readonly taken?: readonly string[];
	/** The trees a carry would leave where they stand. */
	readonly left?: readonly string[];
	/** Whether the machine it is for lays a hidden name below the top. */
	readonly hiddenGoes?: boolean | undefined;
}

/** A pass that was written, as whoever asked it is told. */
export interface Written {
	readonly pass: number;
	/** The number of the pass it follows; 0 where it holds the scratch whole. */
	readonly after: number;
	readonly parts: readonly Part[];
	readonly files: number;
	readonly bytes: number;
	/** How many paths it names as gone. */
	readonly gone: number;
	/** Set where it holds nothing of the scratch, and names trees alone. */
	readonly bare?: true;
}

/**
 * What came of asking a pass: the one written; the pass that stands
 * at the landing, where nothing changed since it; or why there is
 * none.
 */
export type Passed =
	| Written
	| {
			readonly stands: number;
			/** Set where its file names its session's trees anew. */
			readonly renamed?: true;
	  }
	| {
			readonly not: string;
			/** Set where one was due and couldn't be written. */
			readonly failed?: true;
			/** Set where another process holds the passes: asked again, it may be. */
			readonly held?: true;
	  };

/** A done file's word of a scratch whose last pass its carry packed. */
export interface InLast extends StayedSaid, StayedWeighed {
	/** The archive what changed is in; left out where nothing changed. */
	readonly file?: string;
	/** What changed since the pass it follows: its files, and their bytes. */
	readonly files: number;
	readonly bytes: number;
	/** The pass it follows, the paths gone since, and the scratch in all. */
	readonly ahead: Whole & {
		readonly after: number;
		readonly gone: readonly string[];
	};
}

/** How a pass is asked. */
export interface How {
	/**
	 * Set where the machine it is for lays only a pass that holds
	 * the scratch whole: none stands there that this one could follow.
	 */
	readonly whole?: boolean;
	/** Whether a scratch is worth a first pass; a test names its own. */
	readonly worth?: typeof worthAhead;
	/** What the packing is held to; a test names its own. */
	readonly limits?: Partial<Limits>;
	/**
	 * What the session's trees were named as, for the ahead file to
	 * say beside the pass; left out where it holds none, or nothing
	 * names them.
	 */
	readonly trees?: unknown;
}

/** A scratch as a pass walked it. */
interface Walked {
	/** What goes, in the order it is written, and what stays. */
	readonly within: readonly Going[];
	readonly stayed: Stayed[];
	/** Each file and folder that goes, by its path, as a look found it. */
	readonly now: ReadonlyMap<string, Standing>;
}

/** The file what `passing`'s passes sent is kept in. */
function keptIn({ scratch, to, session }: Passing): string {
	return recordOf(scratch, to, session, KEPT);
}

/** What is kept of the passes `passing` sent; nothing where none is. */
function keptOf(passing: Passing): Sent | undefined {
	let text: string | undefined;
	try {
		text = readFileSync(keptIn(passing), "utf8");
	} catch {
		// None was written: no pass is remembered.
		text = undefined;
	}
	return sentRead(text, passing.to);
}

/**
 * Holds `passing`'s session's passes for this process alone
 * (scratch-ahead-held.ts), whichever machine they are for: a pass
 * takes out every earlier pass's parts and writes the session's one
 * ahead file. What lets it go, or nothing where another holds them.
 */
export function packsHeld({
	scratch,
	machine,
	session,
}: Pick<Passing, "scratch" | "machine" | "session">): (() => void) | undefined {
	return heldAlone(recordOf(scratch, machine, session, HELD));
}

/** Keeps `sent` as what `passing`'s passes sent, whole and flushed. */
function keep(passing: Passing, sent: Sent): void {
	const file = keptIn(passing);
	mkdirSync(dirname(file), { recursive: true });
	writeWhole(file, sentWritten(sent), { durable: true });
}

/**
 * `one` as a look finds it now; nothing where it is gone. A file's
 * bytes are the look's own, as what tells it written again is: a
 * file that grew since the walk met it is then summed at the size
 * its part holds it at, or told as written since.
 */
function standingOf(one: Going): Standing | undefined {
	const modified = Math.max(one.modified, 0);
	if (one.folder) return { size: 0, signature: A_FOLDER, modified };
	const stood = lstatSync(one.at, { bigint: true, throwIfNoEntry: false });
	if (stood === undefined) return undefined;
	const size = one.list === undefined ? Number(stood.size) : one.size;
	return { size, signature: signatureOf(stood), modified };
}

/** Walks `passing`'s scratch; nothing where it holds nothing. */
async function walked(
	passing: Passing,
	held: Limits,
): Promise<Walked | undefined> {
	const { scratch, taken = [], left = [], hiddenGoes } = passing;
	const packing = { scratch, into: "", name: "", taken, left, hiddenGoes };
	const plan = await planned(packing, held.wide);
	if (plan === undefined) return undefined;
	const now = new Map<string, Standing>();
	for (const one of plan.within) {
		const found = standingOf(one);
		if (found !== undefined) now.set(one.path, found);
	}
	return { ...plan, now };
}

/**
 * What of `walk` a pass that sends `changed` writes, in its order:
 * each entry that goes, with the session's list before them where
 * anything does, since the machine that lays a pass reads it before
 * any path it names.
 */
function goingIn(walk: Walked, changed: Changed): Going[] {
	if (changed.goes.size === 0) return [];
	return walk.within.filter(
		(one) => one.list !== undefined || changed.goes.has(one.path),
	);
}

/** Takes out each part of an earlier pass of the session's, and no other's. */
async function earlierTakenOut({
	folder,
	session,
}: Pick<Names, "folder" | "session">): Promise<void> {
	const names = await readdir(folder).catch(() => []);
	for (const name of names) {
		if (isAheadPartOf(session, name)) {
			await rm(join(folder, name), { force: true });
		}
	}
}

/** What a pass wrote, and the paths that went in none of it. */
interface Sending {
	readonly wrote: Wrote;
	readonly unsent: ReadonlySet<string>;
	/** Each path that went in none of it, with why. */
	readonly stayed: readonly Stayed[];
}

/**
 * Writes `going` as parts named by `names`, each closed at `part`'s
 * bounds, and says which of them went in none: those that couldn't
 * be read, and those written since the walk `looked` at them, which
 * a part may hold all the same. Why none was written, where the
 * disk or the folder refuses them.
 */
async function sending(
	names: Names,
	going: readonly Going[],
	passing: Passing,
	held: Limits,
	looked: ReadonlyMap<string, Standing>,
): Promise<Sending | string> {
	const none = { files: 0, bytes: 0, parts: [] };
	if (going.length === 0) {
		return { wrote: none, unsent: new Set(), stayed: [] };
	}
	const { scratch, machine } = passing;
	const split = splitOf(going, held.part);
	const why = await whyNoParts(scratch, machine, split, held);
	if (why !== undefined) return why;
	const stayed: Stayed[] = [];
	const wrote = await written(names, { within: going, stayed }, scratch, held);
	const unread = new Set(stayed.map(({ path }) => path));
	const unsent = new Set<string>();
	for (const one of going) {
		if (unread.has(saidAt(one))) {
			unsent.add(one.path);
		} else if (standingOf(one)?.signature !== looked.get(one.path)?.signature) {
			unsent.add(one.path);
			stayed.push({ path: saidAt(one), why: WRITTEN_WHILE });
		}
	}
	return { wrote, unsent, stayed };
}

/**
 * Packs a pass of `passing`'s scratch for the machine it names:
 * what changed since the last pass known to have landed there, or
 * the scratch whole where none has. Answers the pass written, with
 * its ahead file in the handover for a node to send; the pass that
 * stands, where nothing changed since it; or why there is none.
 * One process at a time packs a session's passes
 * (scratch-ahead-held.ts): a second is refused.
 */
export async function passAhead(
	passing: Passing,
	how: How = {},
): Promise<Passed> {
	const letGo = packsHeld(passing);
	if (letGo === undefined) {
		return { not: HELD_BY_ANOTHER, failed: true, held: true };
	}
	try {
		return await passedAlone(passing, how);
	} finally {
		letGo();
	}
}

/** Packs as {@link passAhead} does, the passes held for this process alone. */
async function passedAlone(passing: Passing, how: How): Promise<Passed> {
	const held = { ...LIMITS, ...how.limits };
	const worth = how.worth ?? worthAhead;
	const { scratch, machine, session, to } = passing;
	const walk = await walked(passing, held);
	const kept = keptOf(passing);
	if (walk === undefined) {
		return bareOr(passing, kept, how, "its scratch holds nothing");
	}
	const sent = kept === undefined || !how.whole ? kept : { ...kept, landed: 0 };
	const changed = changedSince(walk.now, sent);
	// A pass that held nothing of the scratch sent none of it.
	if (changed.after === 0 && (sent === undefined || sent.bare)) {
		const { files, bytes } = holding(walk.now);
		if (!worth(files, bytes)) return bareOr(passing, kept, how, GOES_IN_TIME);
	}
	// One that held the scratch whole and none of it would empty the
	// folder at the landing for nothing to lay there.
	if (changed.after === 0 && changed.goes.size === 0) {
		return bareOr(passing, kept, how, "nothing its scratch holds goes");
	}
	if (changed.goes.size === 0 && changed.gone.length === 0 && changed.after > 0)
		return renamed(passing, how.trees)
			? { stands: changed.after, renamed: true }
			: { stands: changed.after };
	const pass = nextPass(sent);
	const folder = partsFolderOf(scratch, machine);
	const part = (n: number) => aheadPartOf(session, pass, n);
	const names = { folder, session, machine, part };
	const going = goingIn(walk, changed);
	let sends: Sending | string;
	try {
		await earlierTakenOut(names);
		sends = await sending(names, going, passing, held, walk.now);
	} catch (error) {
		sends = `its parts couldn't be written (${messageOf(error)})`;
	}
	const none = typeof sends !== "string" && sends.wrote.parts.length === 0;
	if (none && changed.after === 0)
		sends = "none of its scratch could be packed";
	if (typeof sends === "string") {
		// The parts the ahead file names are gone, so it names none.
		await earlierTakenOut(names).catch(() => undefined);
		await rm(fileOf(passing), { force: true }).catch(() => undefined);
		return { not: sends, failed: true };
	}
	const { wrote, unsent } = sends;
	keep(passing, sentAfter(sent, walk.now, changed, { to, pass }, unsent));
	const { after, gone } = changed;
	fileWritten(passing, { pass, after, to, gone, parts: wrote.parts }, how);
	return { pass, after, ...wrote, gone: gone.length };
}

/** Where `passing`'s ahead file lies, in its machine's handover. */
function fileOf({ scratch, machine, session }: Passing): string {
	return join(scratch, HANDOVER, machine, aheadFileOf(session));
}

/** Writes `passing`'s ahead file for its pass `said`, whole and flushed. */
function fileWritten(passing: Passing, said: AheadSaid, how: How): void {
	const { session, quest } = passing;
	const file = fileOf(passing);
	handoverMade(dirname(file));
	const text = aheadWritten(session, quest, said, how.trees);
	writeWhole(file, text, { durable: true });
}

/** What `passing`'s ahead file says, as it stands; nothing where it is none. */
function fileRead(passing: Passing): Record<string, unknown> | undefined {
	try {
		const read: unknown = JSON.parse(readFileSync(fileOf(passing), "utf8"));
		return isRecord(read) ? read : undefined;
	} catch {
		// None was written, or one that is no ahead file.
		return undefined;
	}
}

/** Whether `one` and `other` are named as the same trees. */
function sameTrees(one: unknown, other: unknown): boolean {
	return JSON.stringify(one) === JSON.stringify(other);
}

/**
 * Names `trees` in `passing`'s ahead file as it stands, where they
 * were named and it says others: the pass and its parts as they
 * were, so a node binds the file again and has it laid, and sends
 * nothing. Whether it was written again.
 */
function renamed(passing: Passing, trees: unknown): boolean {
	const read = fileRead(passing);
	if (trees === undefined || read === undefined) return false;
	if (sameTrees(read.trees, trees)) return false;
	const text = `${JSON.stringify({ ...read, trees })}\n`;
	writeWhole(fileOf(passing), text, { durable: true });
	return true;
}

/**
 * A pass of `passing`'s that holds nothing of its scratch, where
 * `how` names its session's trees; else that there is none, for
 * `not`. It is numbered after the last pass `kept`, and written
 * down as one that sent nothing, so the pass after it sends the
 * scratch whole once it is worth one. Asked again with the trees
 * named as its file names them, it is the same pass.
 */
async function bareOr(
	passing: Passing,
	kept: Sent | undefined,
	how: How,
	not: string,
): Promise<Passed> {
	if (how.trees === undefined) return { not };
	const { scratch, machine, session, to } = passing;
	const bare = { after: 0, parts: [], files: 0, bytes: 0, gone: 0 };
	const read = fileRead(passing);
	const stood = isRecord(read?.ahead) ? read.ahead : {};
	const last = kept?.bare ? kept.pass : 0;
	const stands = stood.bare === true && stood.to === to && stood.pass === last;
	if (stands && sameTrees(read?.trees, how.trees)) {
		return { pass: last, ...bare, bare: true };
	}
	const pass = nextPass(kept);
	await earlierTakenOut({ folder: partsFolderOf(scratch, machine), session });
	const none = { files: new Map(), gone: new Map() };
	keep(passing, { to, pass, base: pass, landed: 0, ...none, bare: true });
	const nothing = { after: 0, gone: [], parts: [] };
	fileWritten(passing, { pass, to, ...nothing, bare: true }, how);
	return { pass, ...bare, bare: true };
}

/** How many files `now` holds, and their bytes. */
function holding(now: ReadonlyMap<string, Standing>): Omit<Whole, "sha256"> {
	const files = [...now.values()].filter((one) => one.signature !== A_FOLDER);
	const bytes = files.reduce((sum, one) => sum + one.size, 0);
	return { files: files.length, bytes };
}

/**
 * Keeps that `passing`'s pass `pass` stands whole at the machine
 * it was sent to, as the node that sent it was told, so the next
 * pass builds on it. One earlier than a pass kept as landed, or
 * none at all, is a pass no later one was built on there: none is
 * then kept as landed, and the next pass sends the scratch whole.
 * Whether it was one of the passes kept here: one that held
 * nothing of the scratch is none a later pass builds on. Nothing
 * is kept, and `held` answered, while another process packs a pass
 * of the session's, which would write over what was kept here.
 */
export function passLanded(passing: Passing, pass: number): boolean | "held" {
	const letGo = packsHeld(passing);
	if (letGo === undefined) return "held";
	try {
		const sent = keptOf(passing);
		if (sent === undefined || pass > sent.pass || sent.bare) return false;
		// What passes between the two named gone is no longer kept.
		const lower = pass < sent.landed;
		keep(passing, lower ? { ...sent, landed: 0 } : landedAt(sent, pass));
		return true;
	} finally {
		letGo();
	}
}

/**
 * Packs the last pass of `passing`'s scratch into the staging
 * folder `into`, after the pass numbered `stands`, which its
 * carry's order says stands at the machine it goes to: what its
 * done file says of it, and the archive's name where one is to be
 * placed. Why there is no last pass, where there is none, so the
 * carry packs its scratch whole: no pass sent there is kept, the
 * one that stands is none this machine could build on, what
 * changed since goes in no one archive, a file was left out of it,
 * or another process packs a pass of its session's now.
 */
export async function lastPass(
	passing: Passing,
	into: string,
	stands: number,
	limits: Partial<Limits> = {},
): Promise<Last | string> {
	const letGo = packsHeld(passing);
	if (letGo === undefined) return HELD_BY_ANOTHER;
	try {
		return await lastAlone(passing, into, stands, limits);
	} finally {
		letGo();
	}
}

/** A disk read as one with room, for the last pass ({@link lastPass}). */
const NO_LINE = async () => ({ used: 0, free: Number.MAX_SAFE_INTEGER });

/** A last pass packed: what its done file says, and what is placed. */
export interface Last {
	readonly said: InLast;
	readonly placed: readonly string[];
}

/** Packs as {@link lastPass} does, the passes held for this process alone. */
async function lastAlone(
	passing: Passing,
	into: string,
	stands: number,
	limits: Partial<Limits>,
): Promise<Last | string> {
	const held = { ...LIMITS, ...limits };
	const { scratch, machine, session, to } = passing;
	const kept = keptOf(passing);
	const named = `pass ${stands}, which its order says stands at ${to},`;
	if (kept === undefined) return `this machine keeps no pass it sent ${to}`;
	if (kept.bare) return `${named} held nothing of its scratch`;
	if (stands < kept.landed) {
		return `${named} is earlier than pass ${kept.landed}, kept as landed there`;
	}
	const sent = landedAt(kept, stands);
	if (sent.landed !== stands) return `${named} is none this machine sent`;
	const walk = await walked(passing, held);
	if (walk === undefined) return "its scratch holds nothing";
	const changed = changedSince(walk.now, sent);
	if (changed.after !== stands) {
		return `${named} is none a pass after it could build on`;
	}
	const going = goingIn(walk, changed);
	if (!fitsOne(going, held)) return "what changed since goes in no one archive";
	const pass = nextPass(sent);
	const folder = partsFolderOf(scratch, machine);
	const part = (n: number) => aheadPartOf(session, pass, n);
	const names = { folder, session, machine, part };
	const one = {
		...held,
		disk: NO_LINE,
		part: { bytes: held.one.archiveBytes, entries: held.one.entries },
	};
	const name = scratchArchiveOf(session);
	let sends: Sending | string;
	try {
		await earlierTakenOut(names);
		sends = await sending(names, going, passing, one, walk.now);
		if (typeof sends !== "string" && sends.unsent.size > 0) {
			// Its part may hold a file the sum can't speak for.
			const [first] = sends.stayed;
			sends = `it left out ${sends.unsent.size} of what changed, ${first?.path} among them (${first?.why})`;
		} else if (typeof sends !== "string") {
			const [archive] = sends.wrote.parts;
			keep(passing, sentAfter(sent, walk.now, changed, { to, pass }));
			if (archive !== undefined) {
				await moved(join(folder, archive.file), join(into, name));
			}
		}
	} catch (error) {
		sends = `it couldn't be packed (${messageOf(error)})`;
	}
	if (typeof sends === "string") {
		// Whatever of it was written is no part a node sends.
		await earlierTakenOut(names).catch(() => undefined);
		return sends;
	}
	const { wrote } = sends;
	const [archive] = wrote.parts;
	const whole = wholeOf(
		[...walk.now]
			.filter(([, one]) => one.signature !== A_FOLDER)
			.map(([path, one]) => [path, one.size] as const),
	);
	const { after, gone } = changed;
	const said = {
		...(archive === undefined ? {} : { file: name }),
		files: wrote.files,
		bytes: wrote.bytes,
		...packedSaid([...walk.stayed, ...sends.stayed]),
		ahead: { after, gone, ...whole },
	};
	return { said, placed: archive === undefined ? [] : [name] };
}

/** What of a carry the packing of its scratch after a pass reads. */
interface LeavingAfter {
	readonly scratch?: string | undefined;
	readonly quest: string;
	readonly session: { readonly id: string };
	/** The pass that stands at the machine it goes to, where one does. */
	readonly ahead?: AheadStands | undefined;
	readonly hiddenGoes?: boolean | undefined;
}

/**
 * Packs the carry's scratch into the staging folder `into` after
 * the pass ahead `carrying` names, less the trees that `went` and
 * those `left` ({@link lastPass}). Nothing where the carry names no
 * pass; and why, where there is no last pass or one couldn't be
 * packed: its scratch then goes whole ({@link packedLeaving}).
 */
export async function packedAfter(
	carrying: LeavingAfter,
	into: string,
	[went, left]: readonly [readonly string[], readonly string[]],
	limits: Partial<Limits> = {},
): Promise<Last | string | undefined> {
	const { scratch, quest, ahead, hiddenGoes } = carrying;
	if (scratch === undefined || ahead === undefined) return undefined;
	const session = carrying.session.id;
	const { from: machine, to, pass } = ahead;
	const trees = { taken: went, left, hiddenGoes };
	const passing = { scratch, quest, session, machine, to, ...trees };
	try {
		return await lastPass(passing, into, pass, limits);
	} catch (error) {
		// Whatever kept it from being packed, the scratch goes whole.
		return `it couldn't be packed (${messageOf(error)})`;
	}
}

/** A scratch packed whole, as scratch-parts-packed.ts's `packedWhole` says one. */
type PackedWhole = NonNullable<Awaited<ReturnType<typeof packedWhole>>>;

/** What a done file says of a scratch packed whole after a pass was named. */
type WholeSaid = PackedWhole["said"] & {
	/** Why it went whole, where its order named a pass it could follow. */
	readonly aheadNot?: string;
};

/**
 * Packs a leaving carry's scratch into the staging folder `into`:
 * what changed since the pass ahead its order names, where one
 * stands ({@link packedAfter}), and whole otherwise, as it always
 * has (scratch-parts-packed.ts's `packedWhole`). A carry whose
 * order named a pass and that goes whole all the same costs its
 * move the seconds a pass was sent to save, so its done file says
 * why under `aheadNot`, as `partsNot` and `gzippedNot` say theirs.
 */
export async function packedLeaving(
	carrying: LeavingAfter & Parameters<typeof packedWhole>[0],
	into: string,
	trees: readonly [readonly string[], readonly string[]],
	limits: Partial<Limits> = {},
): Promise<
	| Last
	| { readonly said: WholeSaid; readonly placed: readonly string[] }
	| undefined
> {
	const after = await packedAfter(carrying, into, trees, limits);
	if (after !== undefined && typeof after !== "string") return after;
	const whole = await packedWhole(carrying, into, trees, limits);
	if (after === undefined || whole === undefined) return whole;
	return { ...whole, said: { ...whole.said, aheadNot: after } };
}

/**
 * Whether `going` goes in one archive as the machine it lands on
 * lays one: within its entries and its bytes, no file past the
 * largest it lays.
 */
function fitsOne(going: readonly Going[], held: Limits): boolean {
	const part = { bytes: held.one.archiveBytes, entries: held.one.entries };
	return (
		splitOf(going, part).length <= 1 &&
		going.every((one) => one.size <= held.one.fileBytes)
	);
}

/** Moves the file at `from` to `to`, by a copy where a disk lies between. */
async function moved(from: string, to: string): Promise<void> {
	try {
		await rename(from, to);
	} catch (error) {
		if (errnoOf(error) !== "EXDEV") throw error;
		await copyFile(from, to);
		await rm(from, { force: true });
	}
}
