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
 * the hypha can write: each is read only where a plain file stands
 * there, never through a link nor waited on as a pipe would be, no
 * further than the share carries a file, and a carry only while it
 * unzips within {@link MOST_UNZIPPED}. Nothing is laid until both
 * read, so a session never wakes on half of what its park kept.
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
	writeWarmingCarry,
} from "../cache/warming-carry.ts";
import { isRecord } from "../record.ts";
import { SHARE_LARGEST_FILE } from "./handover.ts";
import { messageOf } from "./message.ts";
import type { NamedBeside, ParkedCame } from "./parked-said.ts";
import { noneThere } from "./record-reads.ts";

/**
 * The most a carry's file unzips to and is still laid: it holds one
 * request, which no model takes at a size near this, so a file that
 * unzips past it is no carry and is never held whole in memory.
 */
export const MOST_UNZIPPED = 256 * 1024 * 1024;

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
}

/** What laying a parked session's cache carry came to. */
export type WarmLaid =
	| {
			readonly kind: "laid";
			/** Whether a carry was laid: none where its park kept none. */
			readonly carry: boolean;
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

/** Reads the file `named` in `handover`, whole and plain, or says why not. */
function readBeside(handover: string, named: NamedBeside): Read {
	const file = join(handover, named.file);
	try {
		if (!lstatSync(file).isFile()) {
			return {
				kind: "refused",
				why: `${named.file} beside its done file is no plain file, so it isn't read`,
			};
		}
	} catch (error) {
		if (noneThere(error)) return { kind: "lacking", file: named.file };
		return {
			kind: "refused",
			why: `${named.file} beside its done file couldn't be looked at`,
		};
	}
	const held = readPlainAll(file, SHARE_LARGEST_FILE);
	if (held === undefined) {
		return {
			kind: "refused",
			why: `${named.file} beside its done file couldn't be read as a plain file of at most ${SHARE_LARGEST_FILE} bytes`,
		};
	}
	if (named.bytes === undefined || held.length === named.bytes) {
		return { kind: "read", held };
	}
	if (held.length < named.bytes) return { kind: "lacking", file: named.file };
	return {
		kind: "refused",
		why: `${named.file} beside its done file holds ${held.length} bytes where its done file says ${named.bytes}`,
	};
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
 * file of `landing`'s session names, both or neither. It answers what
 * was laid; that a file it names hasn't landed whole, for its caller
 * to look again; or why one is refused, having laid nothing.
 */
export function layWarm(landing: WarmLanding): WarmLaid {
	const { handover, session, parked } = landing;
	let carry: WarmingCarry | undefined;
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
		carry = held;
	}
	let warms: Record<string, unknown>[] | undefined;
	if (parked.pendingWarms !== undefined) {
		const read = readBeside(handover, parked.pendingWarms);
		if (read.kind !== "read") return read;
		warms = warmsIn(read.held);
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
		warms: warms?.length ?? 0,
	};
}
