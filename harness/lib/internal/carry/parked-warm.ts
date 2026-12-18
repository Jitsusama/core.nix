/**
 * A parked session's cache carry laid on the machine it lands on: the
 * last request it sent, when its cache entry was last refreshed and
 * how many warms it has had (../cache/warming-carry.ts), with the
 * warms sent while it was parked, so its next wake there reads its
 * cache as it would have where it left.
 *
 * The carry crosses as the file it lay in, beside the done file, and
 * is laid through the carry's own reader and writer, so its fields
 * are the carry's as they stood: `refreshedAt`, by which a neighbour
 * on the same budget learns from the folder's listing that it is due,
 * `warms`, which is never begun again, and `drawsOn`. Its file is
 * given the time of that refresh, and is its owner's alone. The warms
 * sent while it was parked replace what the folder held for the
 * session: they are every one its next start has yet to write into
 * its log.
 *
 * Both files lie in the hypha's scratch, which a fenced command of
 * the hypha can write, and are laid where a pi and its neighbours
 * read them outside any fence. So each is read only where a plain
 * file stands in a handover no folder of which is a link, never
 * waited on as a pipe would be, no further than the share carries a
 * file, and a carry only while it unzips within
 * {@link MOST_UNZIPPED}. And a carry is laid only as its own writer
 * would have left it: with no header that could carry a credential,
 * since a neighbour sends every header it holds; sent and refreshed
 * at moments a clock holds, the one no later than the other and
 * neither past now by more than two machines' clocks differ, since
 * its file is timed by them and its neighbours judge it due by that
 * time; and with a whole count of warms. No more warms sent while
 * parked are laid than {@link MOST_WARMS}.
 *
 * A parked session's entry is kept warm by a live session that draws
 * on the same budget (../cache/neighbours.ts), and by nobody where
 * none does: a warm sent on another key reads nothing, writes the
 * whole prompt anew and stands the machine's lookers down. So a carry
 * is laid only where one would warm it, and the landing says why not
 * otherwise ({@link Unwarmed}): a carry that names a budget, where a
 * live session here draws on that budget and looks; one that names
 * the default of the machine it left, where this machine's node says
 * that machine was made by the machine that made this one, and a live
 * session here draws on this machine's default and looks; one that
 * names none, as a host's own does, never. The node vouches for the
 * two machines, never for a cache: that two such machines' defaults
 * are one budget is the cache carry's own rule, from moves clocked
 * between two of them. No word of the pack's says either, since a
 * fenced command can write the handover. The warms sent while it was
 * parked are laid whichever it is: they are spend its log has yet to
 * record.
 *
 * Both files are looked for before either is read, so a landing that
 * looks again for one still to come reads and unzips nothing until
 * both have landed. Nothing is laid until both read as these say, so
 * a session never wakes on half of what its park kept; where the
 * writing itself fails part way, what was written stays, and the
 * session lands awake on a pi that takes it up or lets it lapse.
 *
 * Only a wake whose first request comes out byte for byte as the
 * carry's last reads its cache, so a landing in another folder or on
 * another harness build wakes cold whatever is laid here.
 */

import { lstatSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { readPlainAll } from "../../core/work/plain-file.ts";
import {
	addPendingWarm,
	pendingWarmsDir,
	takePendingWarms,
	type WarmingCarry,
	warmingCarryDir,
	warmingCarryFile,
	warmingCarryIn,
	withoutCredentials,
	writeWarmingCarry,
} from "../cache/warming-carry.ts";
import { isRecord } from "../record.ts";
import { SHARE_LARGEST_FILE } from "./handover.ts";
import { messageOf } from "./message.ts";
import type { NamedBeside, ParkedCame } from "./parked-said.ts";
import { noneThere } from "./record-reads.ts";
import { unlinked } from "./stage.ts";

/**
 * The most a carry's file unzips to and is still laid: it holds one
 * request, which no model takes at a size near this, so a file that
 * unzips past it is no carry and is never held whole in memory.
 */
export const MOST_UNZIPPED = 256 * 1024 * 1024;

/**
 * The most warms sent while a session was parked that are laid: a
 * park is warmed a dozen times at most after its last request, so a
 * file of more lines than this is none a host wrote.
 */
const MOST_WARMS = 1024;

/**
 * How far past this machine's clock a carry's last refresh may lie
 * and still be laid: what two machines' clocks differ by, and no
 * more.
 */
const CARRY_AHEAD_MS = 5 * 60_000;

/** Where a parked session's cache carry comes from and is laid. */
export interface WarmLanding {
	/** The handover folder its done file lies in. */
	readonly handover: string;
	readonly session: string;
	readonly parked: Pick<ParkedCame, "warm" | "pendingWarms">;
	/** The folder carries are kept in; this machine's unless given. */
	readonly warming?: string;
	/** The folder warms sent while parked wait in; this machine's unless given. */
	readonly pending?: string;
	/** The moment it is laid; this machine's clock unless given. */
	readonly now?: number;
	/**
	 * Whether a live session here draws on the budget named, this
	 * machine's default where it is null, and looks for parked
	 * neighbours to warm; none does unless given.
	 */
	readonly looks?: (drawsOn: string | null) => boolean;
	/**
	 * Whether this machine's node says the machine the session left
	 * was made by the machine that made this one; it doesn't unless
	 * given.
	 */
	readonly madeAlike?: boolean;
}

/**
 * Why a carry its park kept isn't laid here, so nothing warms the
 * session where it landed: it names no budget; it names the default
 * of the machine it left, which is this machine's only between two
 * worker machines of one maker; or no live session here draws on the
 * budget it names.
 */
export type Unwarmed =
	| "names none"
	| "not one maker's rooms"
	| "none here draws on it";

/** What laying a parked session's cache carry came to. */
export type WarmLaid =
	| {
			readonly kind: "laid";
			/** Whether a carry was laid: none where its park kept none. */
			readonly carry: boolean;
			/** Why the carry its park kept wasn't laid, where it wasn't. */
			readonly unwarmed?: Unwarmed;
			/** How many warms sent while it was parked were laid. */
			readonly warms: number;
	  }
	/** A file its done file names hasn't landed whole yet. */
	| { readonly kind: "lacking"; readonly file: string }
	| { readonly kind: "refused"; readonly why: string };

/** A file named beside the done file as it read, or why it didn't. */
type Read =
	| { readonly kind: "read"; readonly held: Buffer }
	| { readonly kind: "lacking"; readonly file: string }
	| { readonly kind: "refused"; readonly why: string };

/** How the bytes a file holds stand against those its done file says. */
function against(
	named: NamedBeside,
	bytes: number,
): Exclude<Read, { kind: "read" }> | undefined {
	if (named.bytes === undefined || bytes === named.bytes) return undefined;
	if (bytes < named.bytes) return { kind: "lacking", file: named.file };
	return {
		kind: "refused",
		why: `${named.file} beside its done file holds ${bytes} bytes where its done file says ${named.bytes}`,
	};
}

/**
 * Looks at the file `named` in `handover`, reading none of it: nothing
 * where a plain file of the bytes its done file says stands there, or
 * why it isn't read yet, or at all.
 */
function lookBeside(
	handover: string,
	named: NamedBeside,
): Exclude<Read, { kind: "read" }> | undefined {
	try {
		const file = lstatSync(join(handover, named.file));
		if (file.isFile()) return against(named, file.size);
		return {
			kind: "refused",
			why: `${named.file} beside its done file is no plain file, so it isn't read`,
		};
	} catch (error) {
		if (noneThere(error)) return { kind: "lacking", file: named.file };
		return {
			kind: "refused",
			why: `${named.file} beside its done file couldn't be looked at`,
		};
	}
}

/** Reads the file `named` in `handover`, whole and plain, or says why not. */
function readBeside(handover: string, named: NamedBeside): Read {
	const file = join(handover, named.file);
	const held = readPlainAll(file, SHARE_LARGEST_FILE);
	if (held === undefined) {
		return {
			kind: "refused",
			why: `${named.file} beside its done file couldn't be read as a plain file of at most ${SHARE_LARGEST_FILE} bytes`,
		};
	}
	// It may have been written over since it was looked at.
	return against(named, held.length) ?? { kind: "read", held };
}

/**
 * Whether `carry` says times and a count its own writer could have
 * left by `now`: sent, then refreshed, at moments a clock holds, the
 * refresh no further past `now` than {@link CARRY_AHEAD_MS}, and
 * warmed a whole number of times.
 */
function couldBeWritten(carry: WarmingCarry, now: number): boolean {
	return (
		Number.isFinite(carry.at) &&
		Number.isFinite(carry.refreshedAt) &&
		carry.at >= 0 &&
		carry.at <= carry.refreshedAt &&
		carry.refreshedAt <= now + CARRY_AHEAD_MS &&
		Number.isSafeInteger(carry.warms) &&
		carry.warms >= 0
	);
}

/**
 * Why nothing here would warm `carry`, so it isn't laid; nothing where
 * a live session here draws on the budget it names and looks.
 */
function unwarmedHere(
	carry: WarmingCarry,
	landing: Pick<WarmLanding, "looks" | "madeAlike">,
): Unwarmed | undefined {
	const { drawsOn } = carry;
	if (drawsOn === undefined) return "names none";
	if (drawsOn === null && landing.madeAlike !== true) {
		return "not one maker's rooms";
	}
	return landing.looks?.(drawsOn) ? undefined : "none here draws on it";
}

/** The records `held` says, a line each; a line that is none is passed over. */
function warmsIn(held: Buffer): Record<string, unknown>[] {
	return held
		.toString("utf8")
		.split("\n")
		.flatMap((line) => {
			try {
				const record: unknown = line === "" ? undefined : JSON.parse(line);
				return isRecord(record) ? [record] : [];
			} catch {
				// A line cut short as it was appended says nothing.
				return [];
			}
		});
}

/**
 * Lays the cache carry and the warms sent while parked that the done
 * file of `landing`'s session names. It answers what was laid; that
 * a file it names hasn't landed whole, for its caller to look again,
 * having read neither; or why one is refused, having laid nothing
 * unless it is the laying itself that failed.
 */
export function layWarm(landing: WarmLanding): WarmLaid {
	const { handover, session, parked } = landing;
	try {
		unlinked(handover);
	} catch (error) {
		return {
			kind: "refused",
			why: `nothing beside its done file is read: ${messageOf(error).replace(/\.$/, "")}`,
		};
	}
	for (const named of [parked.warm, parked.pendingWarms]) {
		const stands = named && lookBeside(handover, named);
		if (stands !== undefined) return stands;
	}
	let carry: WarmingCarry | undefined;
	let unwarmed: Unwarmed | undefined;
	if (parked.warm !== undefined) {
		const read = readBeside(handover, parked.warm);
		if (read.kind !== "read") return read;
		const held = warmingCarryIn(read.held, session, MOST_UNZIPPED);
		if (held === null) {
			return {
				kind: "refused",
				why: `${parked.warm.file} beside its done file is no cache carry of session ${session}`,
			};
		}
		if (!couldBeWritten(held, landing.now ?? Date.now())) {
			return {
				kind: "refused",
				why: `${parked.warm.file} beside its done file says times, or a count of warms, that no carry written by now holds`,
			};
		}
		unwarmed = unwarmedHere(held, landing);
		if (unwarmed === undefined) {
			carry = { ...held, headers: withoutCredentials(held.headers) };
		}
	}
	let warms: Record<string, unknown>[] | undefined;
	if (parked.pendingWarms !== undefined) {
		const read = readBeside(handover, parked.pendingWarms);
		if (read.kind !== "read") return read;
		warms = warmsIn(read.held);
		if (warms.length > MOST_WARMS) {
			return {
				kind: "refused",
				why: `${parked.pendingWarms.file} beside its done file holds more warms than a park has, ${MOST_WARMS} at most`,
			};
		}
	}
	try {
		if (carry !== undefined) {
			const dir = landing.warming ?? warmingCarryDir();
			writeWarmingCarry(dir, carry);
			const refreshed = new Date(carry.refreshedAt);
			utimesSync(warmingCarryFile(dir, session), refreshed, refreshed);
		}
		if (warms !== undefined) {
			const dir = landing.pending ?? pendingWarmsDir();
			// What the folder held is of an earlier stay: these are all of them.
			takePendingWarms(dir, session);
			for (const warm of warms) addPendingWarm(dir, session, warm);
		}
	} catch (error) {
		return {
			kind: "refused",
			why: `its cache carry couldn't be laid: ${messageOf(error)}`,
		};
	}
	return {
		kind: "laid",
		carry: carry !== undefined,
		...(unwarmed === undefined ? {} : { unwarmed }),
		warms: warms?.length ?? 0,
	};
}
