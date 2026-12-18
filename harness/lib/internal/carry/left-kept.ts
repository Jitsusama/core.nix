/**
 * What the asks of one carry said, kept between them by the machine
 * its session left, for the record that machine writes of the
 * session (left-record.ts).
 *
 * A record is made of two asks that know nothing of each other: a
 * settle of the whole carry, which says what became of its trees,
 * and a letting-go of its scratch (settle-scratch.ts), which is
 * handed what its landing said and says what of the scratch stays.
 * Either may come first, and a record made of one alone could only
 * say the other's half is unknown. So each keeps what it was told
 * and what it said, under the carry it is of, and a record is made
 * of both.
 *
 * It is kept in the machine's own state, beside what its settles
 * said and took (settle-temp.ts), one file a session, and not beside
 * the record in the hypha's scratch, where a fenced command of the
 * hypha can write. What is kept of another carry of the session,
 * one whose done file bears another stamp, reads as nothing and is
 * written over; so does a file that is no such record, a link, or
 * one past {@link KEPT_LIMIT}. Of a settle only the lines a record
 * reads are kept: each tree's, a failure's and its end.
 */

import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import type { LandingHanded, ScratchShed } from "./left-record.ts";
import type { SettleLine } from "./settle.ts";

/** The most of a kept file that is read: a landing's word is 256 KiB at most. */
const KEPT_LIMIT = 2 * 1024 * 1024;

/** A hypha's or a session's id as a file's name may hold it. */
const NAMED = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** What a tree's settling can come to. */
const TREE_DID = ["let go", "gone", "stays", "kept"] as const;

/** What a letting-go of the scratch was handed, and what it said. */
export interface LandedSaid {
	readonly handed: LandingHanded;
	readonly shed: ScratchShed;
}

/** What the asks of one carry said, as the machine left keeps it. */
export interface LeftKept {
	/** The carry it is of, as its done file is stamped. */
	readonly carry: string;
	/** The newest letting-go of its scratch. */
	readonly landed?: LandedSaid | undefined;
	/** The lines a record reads of the newest settle of the whole carry. */
	readonly settled?: readonly SettleLine[] | undefined;
}

/** The file `session`'s asks are kept in under `state`, where both names are plain. */
function keptAt(
	state: string,
	hypha: string,
	session: string,
): string | undefined {
	return NAMED.test(hypha) && NAMED.test(session)
		? join(state, "left", `${hypha}.${session}.json`)
		: undefined;
}

/** The lines of `lines` that a record reads, in their order. */
export function settledRead(lines: readonly SettleLine[]): SettleLine[] {
	return lines.filter(
		({ kind }) => kind === "tree" || kind === "settled" || kind === "failed",
	);
}

const text = (one: unknown): one is string => typeof one === "string";

/** One kept line of a settle, or nothing where it is none a record reads. */
function lineIn(one: unknown): SettleLine | undefined {
	if (!isRecord(one)) return undefined;
	const { kind, path, did, why, session } = one;
	if (kind === "tree" && text(path)) {
		const became = TREE_DID.find((word) => word === did);
		if (became === undefined) return undefined;
		return { kind, path, did: became, ...(text(why) ? { why } : {}) };
	}
	if (kind === "settled" && text(session) && typeof one.let === "number") {
		return { kind, session, let: one.let };
	}
	return kind === "failed" && text(why) ? { kind, why } : undefined;
}

/** A settle's kept lines, or nothing where one of them is no such line. */
function settledIn(kept: unknown): SettleLine[] | undefined {
	if (!Array.isArray(kept)) return undefined;
	const lines = kept.flatMap((one) => lineIn(one) ?? []);
	return lines.length === kept.length ? lines : undefined;
}

/** What a letting-go said, or nothing where `kept` is no such thing. */
function shedIn(kept: unknown): ScratchShed | undefined {
	if (!isRecord(kept) || !Array.isArray(kept.entries)) return undefined;
	const entries = kept.entries.flatMap((one) => {
		if (!isRecord(one) || !text(one.path) || !text(one.did)) return [];
		const { path, did, why } = one;
		return [{ path, did, ...(text(why) ? { why } : {}) }];
	});
	if (entries.length !== kept.entries.length) return undefined;
	const { stays, taken } = kept;
	const summed =
		isRecord(taken) && typeof taken.bytes === "number" && text(taken.sha256)
			? { bytes: taken.bytes, sha256: taken.sha256 }
			: undefined;
	// An archive by its name, or the parts a scratch went in by their count.
	const archive =
		summed === undefined || !isRecord(taken)
			? undefined
			: text(taken.file)
				? { file: taken.file, ...summed }
				: typeof taken.parts === "number"
					? { parts: taken.parts, ...summed }
					: undefined;
	return {
		entries,
		...(text(stays) ? { stays } : {}),
		...(archive === undefined ? {} : { taken: archive }),
	};
}

/** A letting-go as it was kept, or nothing where `kept` is none whole. */
function landedIn(kept: unknown): LandedSaid | undefined {
	if (!isRecord(kept) || !isRecord(kept.handed)) return undefined;
	const { on, arrival } = kept.handed;
	const shed = shedIn(kept.shed);
	if (!text(on) || shed === undefined) return undefined;
	return { handed: { on, arrival }, shed };
}

/**
 * What the asks of `session`'s carry stamped `carry` said, as kept
 * under `state`; nothing where none is kept, or what is kept is of
 * another carry or can't be read as one.
 */
export function keptOf(
	state: string,
	hypha: string,
	session: string,
	carry: string,
): LeftKept | undefined {
	const file = keptAt(state, hypha, session);
	if (file === undefined) return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(readPlain(file, KEPT_LIMIT) ?? "");
	} catch {
		// Not there, cut short or not JSON: nothing is kept of this carry.
		return undefined;
	}
	if (!isRecord(kept) || kept.carry !== carry) return undefined;
	const landed = landedIn(kept.landed);
	const settled = settledIn(kept.settled);
	return {
		carry,
		...(landed === undefined ? {} : { landed }),
		...(settled === undefined ? {} : { settled }),
	};
}

/**
 * Keeps `kept` for `session` under `state`, over whatever was kept
 * of it before. Throws where it can't be written, and keeps nothing
 * where either name is none a file's name may hold.
 */
export function keepLeft(
	state: string,
	hypha: string,
	session: string,
	kept: LeftKept,
): void {
	const file = keptAt(state, hypha, session);
	if (file !== undefined) writeWhole(file, `${JSON.stringify(kept)}\n`);
}
