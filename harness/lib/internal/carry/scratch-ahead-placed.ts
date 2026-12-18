/**
 * Places a scratch that was sent ahead of its carry
 * (scratch-ahead.ts), as the carry arrives.
 *
 * The passes sent while the session ran stand in a folder of the
 * harness's own (scratch-ahead-laid.ts). The carry brings the last
 * of them: its done file says, under `scratch.ahead`, which pass it
 * follows, the paths gone since, and what the scratch held in all
 * when its session's jobs were stopped: how many files, their
 * bytes, and the SHA-256 of each path with its size. What changed
 * since that pass came in the carry's one archive, beside the done
 * file.
 *
 * So the arrival takes the gone paths out of the folder, lays the
 * archive into it, and counts the folder against what the done file
 * says. Only a folder that holds those very files at those very
 * sizes is placed: each of its entries is moved into the scratch
 * (scratch-ahead-put.ts). A file standing newer in the scratch is
 * kept, as a laying keeps one, and said, and the one that came
 * stays in the folder, the only copy here of what the session left.
 * What the count said is in the arrival's word (`counted`) where
 * every file was placed: whoever turns the machine it left down
 * reads there that everything its done file named stands here, by
 * name and size, with no compare by hand. Where a file stayed it
 * says no count, and what stayed is named as needed.
 *
 * The folder may stand at a later pass than the one the carry
 * follows, as where the word that a pass landed was lost on its
 * way: the carry's last pass sends again all that a pass later
 * than the one it follows sent, and names again what it named
 * gone, and the count decides.
 *
 * A folder that doesn't hold up is left where it is, the scratch
 * untouched and named whole and needed: the pass its carry follows
 * doesn't stand here whole, or the count differs. The machine it
 * left still holds every file. An archive that hasn't come yet is
 * said as a laying says one, with the folder untouched, so
 * `pi-carry lays` places the scratch once it lands
 * (scratch-late.ts).
 *
 * A placing that a fault stops is one asked again. Until the first
 * file is moved every step can be made again, and nothing is
 * written down: the gone paths are gone, the archive lays over
 * itself, the count is a read. That the move began is written down
 * first, with the sum it counted ({@link Stands.placing}), so a
 * placing killed or stopped part-way is gone on with by the same
 * carry's arrival asked again, and by no other. What asking again
 * mends is said under the archive's name, as an archive that wasn't
 * there is, which is what `pi-carry lays` takes up: another process
 * holding the folder, a move stopped part-way, and, for a hand to
 * ask, a fault before it.
 *
 * What was placed is kept in this machine's state, by the carry
 * that brought it, as soon as its files are moved, so an arrival
 * of the same carry asked again says what the first did and not
 * that no pass stands. What tidying up after it couldn't do is said
 * beside it (`untidied`) and fails nothing.
 *
 * A carry whose done file names no pass packed its scratch whole,
 * so what its session's passes left here is a second copy of it:
 * the arrival takes it away ({@link aheadPlaced}).
 */

import { closeSync, lstatSync, mkdirSync, readFileSync } from "node:fs";
import { basename, dirname } from "node:path";
import { removeNamedIn } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import { scratchSaid } from "./arrival-record.ts";
import type { Synced } from "./disk-synced.ts";
import type { Handover } from "./handover.ts";
import { messageOf } from "./message.ts";
import { aheadFolderOf, GONE_MOST, isGonePath } from "./scratch-ahead.ts";
import {
	type HeldFolder,
	heldIn,
	letGo,
	nameIn,
	pathOf,
} from "./scratch-ahead-folders.ts";
import { HELD_BY_ANOTHER } from "./scratch-ahead-held.ts";
import {
	folderHeld,
	keepStands,
	laidNameOf,
	NO_PARTS_FOLDER,
	NOT_FLUSHED,
	partsHeld,
	passesDropped,
	passesKnown,
	type Stands,
	standsIn,
	syncedBy,
	takenOut,
} from "./scratch-ahead-laid.ts";
import { countedIn, type Put, put } from "./scratch-ahead-put.ts";
import { type Counted, type Whole, wholeIn } from "./scratch-counted.ts";
import { saidOf } from "./scratch-goes.ts";
import { isGzippedName } from "./scratch-gzipped.ts";
import {
	ARCHIVE_ABSENT,
	type Laying,
	layScratch,
	type ScratchLaid,
} from "./scratch-laid.ts";
import { scratchArchiveOf } from "./scratch-packed.ts";
import { recordOf } from "./scratch-parts-record.ts";
import { layCrossed } from "./scratch-unzipped.ts";

/** The name, in this machine's state, a scratch placed is kept under. */
const PLACED = "carry-ahead-placed";

/**
 * How the why of a scratch opens whose placing began to move its
 * files and was stopped: asked again, its arrival goes on.
 */
export const PLACING_CUT = "what was sent ahead was being placed and stopped";

/** What a done file says of the last pass its carry packed. */
export interface LastSaid extends Whole {
	/** The number of the pass it follows. */
	readonly after: number;
	/** The paths gone from the scratch since that pass. */
	readonly gone: readonly string[];
}

/**
 * A scratch laid from the passes sent ahead of its carry, with what
 * its folder was counted to hold before it was placed, where that
 * was what the done file says the scratch held in all and every
 * file of it was placed.
 */
export type PlacedAhead = ScratchLaid &
	Counted & {
		/**
		 * Why what the placing left wasn't tidied away, where it wasn't:
		 * the passes' folder or its record may still stand here, or what
		 * was moved may not be flushed to the disk yet.
		 */
		readonly untidied?: string;
	};

/** What placing a scratch sent ahead needs. */
export interface Placing {
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** The machine the session left. */
	readonly from: string;
	readonly session: string;
	/** The carry's archive, beside its done file, where it names one. */
	readonly archive?: string | undefined;
	readonly said: LastSaid;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** The carry that brought it, as its done file names it. */
	readonly carry?: string | undefined;
	/** Why it wasn't placed where its archive isn't there, in its arrival's words. */
	readonly absent?: string | undefined;
	/**
	 * Syncs the disk the scratch lies on whole, or false where none
	 * does and each file is flushed; the system's own left out.
	 */
	readonly synced?: Synced | false;
}

/** A carry's scratch to lay, which may have been sent ahead. */
export interface Carried {
	readonly handover: Handover;
	/** The quest's scratch folder here. */
	readonly scratch: string;
	/** The machine the session left. */
	readonly from: string;
	/** Where the carry's archive lies, where its done file names one. */
	readonly archive?: string | undefined;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** Why it wasn't laid where its archive isn't there. */
	readonly absent?: string | undefined;
}

/** Whether `count` is a whole number from none up. */
const isCount = (count: unknown): count is number =>
	typeof count === "number" && Number.isSafeInteger(count) && count >= 0;

/**
 * What `handover` says of a last pass, under its `scratch.ahead`;
 * why it is none a carry writes, so nothing is placed by it; or
 * nothing where its scratch went as a carry's always has.
 */
export function lastNamedIn(handover: Handover): LastSaid | string | undefined {
	const { scratch } = handover;
	if (!isRecord(scratch) || scratch.ahead === undefined) return undefined;
	const file = "its done file";
	if (!isRecord(scratch.ahead)) return `${file} names a pass in no shape`;
	const { after, gone, files, bytes, sha256 } = scratch.ahead;
	if (!isCount(after) || after < 1) {
		return `${file} names no pass its scratch follows`;
	}
	if (!Array.isArray(gone) || gone.length > GONE_MOST) {
		return `${file} names what is gone in no list a pass writes`;
	}
	if (!gone.every(isGonePath)) {
		return `${file} names as gone a path that is none of a scratch`;
	}
	const whole = wholeIn({ files, bytes, sha256 });
	if (whole === undefined) {
		return `${file} says no count or no sum of what its scratch holds`;
	}
	return { after, gone, ...whole };
}

/** The file what `placing` placed is kept in. */
function placedIn({ scratch, from, session }: Placing): string {
	return recordOf(scratch, from, session, PLACED);
}

/**
 * What an earlier arrival of `placing`'s carry placed, as it said
 * it; nothing where none did, or the one kept is another carry's or
 * of another sum than its done file says.
 */
function placedBefore(placing: Placing): PlacedAhead | undefined {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(placedIn(placing), "utf8"));
	} catch {
		// None was written, or one that is no record: none was placed.
		return undefined;
	}
	if (!isRecord(read) || placing.carry === undefined) return undefined;
	if (read.carry !== placing.carry) return undefined;
	if (read.sum !== placing.said.sha256) return undefined;
	const laid = scratchSaid(read.laid);
	return laid?.laid === true ? laid : undefined;
}

/** Keeps `laid` as what `placing`'s carry placed, where it names its carry. */
function keepPlaced(placing: Placing, laid: PlacedAhead): void {
	if (placing.carry === undefined) return;
	const file = placedIn(placing);
	mkdirSync(dirname(file), { recursive: true });
	const kept = { carry: placing.carry, sum: placing.said.sha256, laid };
	writeWhole(file, `${JSON.stringify(kept)}\n`, { durable: true });
}

/** The scratch named whole and needed, not laid, for `why`. */
function notLaid(why: string): PlacedAhead {
	return { laid: false, files: 0, bytes: 0, ...saidOf([{ path: "./", why }]) };
}

/**
 * The scratch of `session` not laid, for a `why` asking again may
 * mend: said under its archive's name, as an archive that wasn't
 * there is, whether or not its carry brought one, since that is
 * what `pi-carry lays` takes up (scratch-late.ts).
 */
function asksAgain(session: string, why: string): PlacedAhead {
	const path = scratchArchiveOf(session);
	return { laid: false, files: 0, bytes: 0, ...saidOf([{ path, why }]) };
}

/** Where what `placing`'s passes brought lies, as a why names it. */
const liesIn = ({ from, session }: Placing): string =>
	`bulk/${from}/${laidNameOf(session)}/`;

/**
 * Places the scratch `placing` names: the paths its last pass says
 * gone taken out of its folder, the carry's archive laid into it,
 * the folder counted against what the done file says, and then each
 * entry moved into the scratch. What was laid and what stayed, as a
 * laying says it, with the count; or the scratch named whole, not
 * laid, where the folder doesn't hold up, which then stays. Where
 * the pass doesn't stand and an earlier arrival of the same carry
 * placed it, what that one said; where the archive isn't there yet,
 * that, with nothing touched; and where another process holds the
 * folder or a fault stopped it, that, for an asking again to mend.
 */
export function placeAhead(placing: Placing): PlacedAhead {
	const { session } = placing;
	const lies = liesIn(placing);
	let held: (() => void) | undefined;
	try {
		held = folderHeld(placing);
		if (held === undefined) {
			return asksAgain(
				session,
				`${HELD_BY_ANOTHER}; what came lies in ${lies}`,
			);
		}
		return placedAlone(placing);
	} catch (error) {
		return asksAgain(
			session,
			`what was sent ahead couldn't be placed (${messageOf(error)}); what came lies in ${lies}`,
		);
	} finally {
		held?.();
	}
}

/** Whether a carry that follows pass `after` may be placed over what `stands`. */
function follows(stands: Stands, after: number): boolean {
	return stands.whole && stands.cut === undefined && stands.pass >= after;
}

/** Places as {@link placeAhead} does, the folder held for this process alone. */
function placedAlone(placing: Placing): PlacedAhead {
	const { said, archive } = placing;
	const stands = standsIn(placing);
	const lies = liesIn(placing);
	const resumes = stands.cut !== undefined && stands.placing === said.sha256;
	if (!(resumes || follows(stands, said.after))) {
		const before = placedBefore(placing);
		if (before !== undefined) return before;
		const stood = stands.pass === 0 ? "none" : `pass ${stands.pass}`;
		const how = stands.whole ? "" : ", and not whole";
		return notLaid(
			`its carry follows pass ${said.after} of those sent ahead, and ${stood} stands here${how}; what came lies in ${lies}`,
		);
	}
	if (
		!resumes &&
		archive !== undefined &&
		lstatSync(archive, { throwIfNoEntry: false }) === undefined
	) {
		const why = placing.absent ?? ARCHIVE_ABSENT;
		const lacked = [{ path: basename(archive), why }];
		return { laid: false, files: 0, bytes: 0, ...saidOf(lacked) };
	}
	const parts = partsHeld(placing);
	if (parts === undefined) {
		return notLaid(`${NO_PARTS_FOLDER}; what came lies in ${lies}`);
	}
	try {
		const not = resumes ? undefined : readied(parts, placing, stands);
		return not ?? movedIn(parts, placing);
	} finally {
		letGo(parts);
	}
}

/**
 * Makes the folder of `placing`'s passes, in the parts' folder
 * `parts`, what its done file says the scratch held: the gone paths
 * taken out, the carry's archive laid over it, the folder counted
 * and flushed, and that its move begins written down. Why it isn't
 * placed, where it doesn't hold up; each step before that last can
 * be made again.
 */
function readied(
	parts: HeldFolder,
	placing: Placing,
	stands: Stands,
): PlacedAhead | undefined {
	const { scratch, from, session, said, archive, now } = placing;
	const lies = liesIn(placing);
	const folder = nameIn(parts, laidNameOf(session));
	const synced = syncedBy(placing.synced);
	const kept = takenOut(folder, said.gone);
	const sure = synced === undefined ? { durable: true as const } : {};
	const last =
		archive === undefined
			? undefined
			: layScratch({ archive, scratch: folder, now, own: true, ...sure });
	const unlaid = [...kept, ...(last?.stayed ?? [])];
	if (last?.laid === false || last?.more !== undefined || unlaid.length > 0) {
		const named = unlaid.map(({ path, why }) => `${path} (${why})`);
		return asksAgain(
			session,
			`what changed since pass ${said.after} wasn't laid whole over it: ${named.join(", ")}; what came lies in ${lies}`,
		);
	}
	const counted = countedIn(folder);
	const { files, bytes, sha256 } = counted;
	if (
		counted.others > 0 ||
		files !== said.files ||
		bytes !== said.bytes ||
		sha256 !== said.sha256
	) {
		return notLaid(
			`what was sent ahead holds ${files} files and ${bytes} bytes here, where its done file says ${said.files} and ${said.bytes} or names them otherwise; it lies in ${lies}`,
		);
	}
	// By its path, which a program started for it can go by.
	if (synced?.(aheadFolderOf(scratch, from, session)) === false) {
		return asksAgain(session, `${NOT_FLUSHED}; what came lies in ${lies}`);
	}
	const cut = stands.pass + 1;
	keepStands(placing, { ...stands, whole: false, cut, placing: sha256 });
	return undefined;
}

/**
 * Moves what the folder of `placing`'s passes holds into its
 * scratch, the rest of it where an earlier placing was stopped, and
 * says what was laid and what stayed; then tidies up: the folder
 * taken away where nothing stayed in it, what was moved flushed,
 * and that no pass stands written down.
 */
function movedIn(parts: HeldFolder, placing: Placing): PlacedAhead {
	const { scratch, session, said } = placing;
	const name = laidNameOf(session);
	const placed: Put = { files: 0, bytes: 0, stayed: [] };
	try {
		// An earlier placing may have moved all of it, and taken it away.
		if (lstatSync(nameIn(parts, name), { throwIfNoEntry: false })) {
			const from = heldIn(name, parts);
			try {
				const to = heldIn(scratch);
				try {
					put(from, to, "", placed);
				} finally {
					closeSync(to.fd);
				}
			} finally {
				closeSync(from.fd);
			}
		}
	} catch (error) {
		return asksAgain(
			session,
			`${PLACING_CUT} (${messageOf(error)}); asked again, its arrival goes on from ${liesIn(placing)}`,
		);
	}
	const { files, bytes, sha256 } = said;
	const whole = placed.stayed.length === 0;
	const laid: PlacedAhead = {
		laid: true,
		files: files - placed.files,
		bytes: bytes - placed.bytes,
		...saidOf(placed.stayed),
		...(whole && { counted: { files, bytes, sha256 } }),
	};
	try {
		// Before the pass is kept as gone, so one is always there to read.
		keepPlaced(placing, laid);
		if (whole) removeNamedIn(pathOf(parts), name);
		if (syncedBy(placing.synced)?.(scratch) === false) {
			throw new Error(NOT_FLUSHED);
		}
		keepStands(placing, { pass: 0, whole: false });
		return laid;
	} catch (error) {
		return { ...laid, untidied: messageOf(error) };
	}
}

/**
 * Takes away what the passes of `carried`'s session left here,
 * where this machine keeps any: its carry packed its scratch whole,
 * so they are a second copy of it. Nothing is taken while another
 * process holds them, and what can't be taken fails no laying.
 */
function leftDropped({ scratch, from, handover }: Carried): void {
	const folder = { scratch, from, session: handover.session };
	try {
		if (!passesKnown(folder)) return;
		const held = folderHeld(folder);
		try {
			if (held !== undefined) passesDropped(folder);
		} finally {
			held?.();
		}
	} catch {
		// They stay, for a landing dropped to take away.
	}
}

/**
 * Places the scratch of the carry `carried` names where its done
 * file says it follows a pass sent ahead ({@link placeAhead}), and
 * says what came of it; nothing where its scratch went as a carry's
 * always has, which is then laid as one, with what its session's
 * passes left here taken away. A done file that names a pass in no
 * shape a carry writes, or an archive that crossed gzipped, which
 * no last pass does, has the scratch named whole and not laid.
 */
export function aheadPlaced(carried: Carried): PlacedAhead | undefined {
	const { handover, archive } = carried;
	const said = lastNamedIn(handover);
	if (said === undefined) {
		leftDropped(carried);
		return undefined;
	}
	if (typeof said === "string") {
		return notLaid(`${said}, so what was sent ahead wasn't placed`);
	}
	if (archive !== undefined && isGzippedName(basename(archive))) {
		return notLaid(
			"its done file names a gzipped archive after a pass sent ahead, as no carry writes one, so what was sent ahead wasn't placed",
		);
	}
	const { session } = handover;
	return placeAhead({ ...carried, session, said, carry: carryOf(handover.at) });
}

/**
 * Lays the archive `laying` names for the carry whose done file is
 * `handover`, from the machine `from`: placed after the passes sent
 * ahead where the done file says it follows one
 * ({@link aheadPlaced}), whether or not it brought an archive, and
 * laid as scratch-unzipped.ts's `layCrossed` lays one otherwise.
 */
export function layCarried(
	laying: Omit<Laying, "archive"> &
		Pick<Carried, "from" | "handover" | "archive">,
): ScratchLaid {
	const placed = aheadPlaced(laying);
	if (placed !== undefined) return placed;
	const { archive } = laying;
	if (archive === undefined) {
		return notLaid("its done file names no archive, and no pass sent ahead");
	}
	return layCrossed({ ...laying, archive });
}
