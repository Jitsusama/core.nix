/**
 * What of a park goes with a session carried at rest, so the machine
 * it lands on can park it again with no pi started.
 *
 * A parked session's move woke it on the machine it left only to be
 * told to pack itself, and started a second pi where it landed: 10.5
 * to 15.3 s a move on six real legs of 18 December 2026, and a model
 * turn each. Packed where it lies (pack-parked.ts) and parked again
 * where it lands, neither pi starts. For that its done file says
 * `landsParked: true`, the one value a landing or a node reads, and
 * under `parked` what a park keeps that a wake needs:
 *
 * - the marker's fields that mean the same on another machine: the
 *   addresses it answers to, when it parked, the idle limit it parked
 *   under and whether it goes on with a run. Its log's place, its
 *   folder, its boot and its process are the landing's own to say;
 * - the wake file the pack read here, which names nothing on the
 *   machine it lands on and is said only so a reader can tell a park
 *   its node held, which names none, from one a launcher held;
 * - a timed wake as the instant its will names, never a count begun
 *   again, with the will's cell and last flow, since a start at that
 *   instant is told it was its timed wake only by a will kept where
 *   it starts (own-wake.ts's `takeWoken`);
 * - the cache carry, copied as it lay beside the done file, and the
 *   warms sent while it was parked. A carry holds the last request as
 *   it was sent, which the session's log beside it holds too, so in a
 *   handover it is read by whoever reads that log.
 *
 * All of it crosses a folder the session's fenced commands write, as
 * its log does. So what lies beside a done file, and what the done
 * file says, is such a command's word as much as the pack's: a
 * landing sends, records and marks nothing from it unjudged, takes a
 * carry's headers from the harness's own list and a session's
 * addresses from its node.
 *
 * A carry a neighbour is sending the warm of is rewritten when the
 * warm comes back (the compaction workflow's warm-neighbours.ts), so
 * a copy taken meanwhile would land a refresh behind and be warmed
 * twice. The session stays for that pack. A neighbour's claim is
 * named for the carry's present writing; one on an earlier writing
 * is a warm that came back, and one older than a send can last is a
 * carry nobody of that budget can warm, which keeps its claim for
 * good and must not keep its session here for good.
 *
 * That guards the moment of the copy and no longer. The marker here
 * says parked until the settle retires it, so a neighbour may warm
 * the carry left here once more while the session moves: what lands
 * is then a refresh behind, and that warm is paid for and lost. A
 * warm is due about once an hour and a move takes seconds.
 *
 * The two files are written in the carry's own staging folder and
 * placed with its done file (carry-away.ts), so the share never
 * finds one that no done file names, and a carry that fails leaves
 * none. The pack removes nothing here: where the carry fails, the
 * session is parked as it was.
 */

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { willOf } from "../../mesh/own-wake.ts";
import { CARRY_SUFFIX, nameFor } from "../cache/warming-carry.ts";
import { isGone } from "../files/errno.ts";
import type { Parked } from "../session/park-marker.ts";
import { SHARE_TAKES } from "./log-copy.ts";

/** What a done file says of its session's park. */
export interface ParkedSaid {
	/** The mesh addresses it answers to, its signature first. */
	readonly addresses: readonly string[];
	/** When it parked, as an ISO time. */
	readonly parkedAt: string;
	/** The idle limit it parked under, where its marker held one. */
	readonly afterMs?: number;
	/** It parked between turns of a run and goes on at its next start. */
	readonly goesOn?: true;
	/** The wake file its marker named on the machine it left, for that machine's settle alone. */
	readonly wake?: string;
	/** A timed wake's instant, as an ISO time. */
	readonly wakesAt?: string;
	/** The address that will signs with, said where {@link wakesAt} is. */
	readonly willCell?: string;
	/** When what last flowed to it was written, in milliseconds, said where {@link wakesAt} is. */
	readonly willSince?: number;
	/** The flags a session that packed itself was started with, which say its model. */
	readonly flags?: readonly string[];
	/** Its cache carry, a file beside the done file. */
	readonly warm?: string;
	/** That file's bytes as it was written, which tell a whole one from one still landing. */
	readonly warmBytes?: number;
	/** The warms sent while it was parked, a file beside the done file. */
	readonly pendingWarms?: string;
	/** That file's bytes as it was written. */
	readonly pendingWarmsBytes?: number;
}

/** What a done file says of a session that lands parked. */
export interface ParkedHandover {
	/** The landing parks it and starts no pi. */
	readonly landsParked?: true;
	readonly parked?: ParkedSaid | undefined;
}

/** What staging a park left in a carry's staging folder. */
export interface ParkStaged {
	/** What the done file says of it. */
	readonly said: Required<ParkedHandover>;
	/** The files staged, which are placed with the done file. */
	readonly placed: readonly string[];
}

/** What a carry is given of a session that lands parked. */
export interface ParkedCarried {
	/**
	 * Stages what its park keeps in the carry's staging folder, which
	 * it is given ({@link parkedAlong}); it throws {@link ParkStays}
	 * where the park can't go now, and the carry then places nothing.
	 * The carry calls it once its trees are known to go, reads what it
	 * answers `said` only as it gathers its done file's words, and
	 * `placed` only as it places them: a session at rest that packs
	 * itself answers both late, by whether it rests still
	 * (extensions/mesh-workflow's carrying).
	 */
	readonly park?: ((folder: string) => ParkStaged) | undefined;
}

/** This machine's folders a park is read from. */
export interface ParkedFrom {
	/** Where cache carries lie. */
	readonly warming: string;
	/** Where the warms sent while a session was parked wait. */
	readonly pending: string;
	/** Where neighbours claim a carry's warm. */
	readonly claims: string;
	/** Where a session's will, its timed wake, is kept. */
	readonly flow: string;
	readonly now?: () => number;
}

/**
 * How long a claim on a carry's present writing keeps its session
 * here: longer than a warm's send lasts, which is a model call of one
 * token over a cached prompt.
 */
export const PARK_STAYS_WHILE_WARMED_MS = 2 * 60_000;

/** A park that can't be packed now; its session stays as it lies. */
export class ParkStays extends Error {
	constructor(why: string) {
		super(why);
		this.name = "ParkStays";
	}
}

/** The name a session's cache carry goes under, beside its done file. */
export const warmAlong = (session: string): string =>
	`${nameFor(session)}.warm${CARRY_SUFFIX}`;

/** The name its pending warms go under, beside its done file. */
export const pendingWarmsAlong = (session: string): string =>
	`${nameFor(session)}.warms-pending.jsonl`;

/** The names a session's park may go under beside its done file. */
export const parkFilesOf = (session: string): string[] => [
	warmAlong(session),
	pendingWarmsAlong(session),
];

/**
 * The mode the park's files are staged with: a done file's, which the
 * umask then narrows for both, as a scratch's archive is opened
 * (scratch-packed.ts). A machine's node may run as another account of
 * the handover folder's group, and its share passes over a file it
 * may not read: staged as the carry lay, its owner's alone, the done
 * file named a cache carry that never crossed.
 */
const AS_A_DONE_FILE = 0o666;

/**
 * Writes `held` in the staging folder `folder` as `name`, readable
 * as the done file beside it is, and never through a file already of
 * that name. A session at rest that packs itself stages its warming
 * by it too (rest-said.ts).
 */
export function stagedAs(folder: string, name: string, held: Buffer): void {
	writeFileSync(join(folder, name), held, {
		mode: AS_A_DONE_FILE,
		flag: "wx",
	});
}

/** When `file` was last written, or nothing where none is there. */
function writtenAt(file: string): number | undefined {
	try {
		return statSync(file).mtimeMs;
	} catch (error) {
		if (isGone(error)) return undefined;
		throw error;
	}
}

/** Whether a neighbour's send of the warm of `name`, written at `at`, may still be out. */
function warmIsOut(from: ParkedFrom, name: string, at: number): boolean {
	const now = (from.now ?? Date.now)();
	let claims: string[];
	try {
		claims = readdirSync(from.claims);
	} catch (error) {
		// No warm was ever claimed on this machine.
		if (isGone(error)) return false;
		throw error;
	}
	return claims
		.filter((claim) => claim.startsWith(`${name}.${Math.floor(at)}.`))
		.some((claim) => {
			const made = writtenAt(join(from.claims, claim));
			return made !== undefined && now - made < PARK_STAYS_WHILE_WARMED_MS;
		});
}

/** A file a pack staged to go beside the done file: its name there and its bytes. */
interface Copied {
	readonly name: string;
	readonly bytes: number;
}

/**
 * Stages the session's cache carry in `folder` as it lay, or nothing
 * where it kept none; one larger than `largest`, which the share
 * wouldn't take, keeps its session here.
 */
function warmCopied(
	session: string,
	from: ParkedFrom,
	folder: string,
	largest: number,
): Copied | undefined {
	const name = `${nameFor(session)}${CARRY_SUFFIX}`;
	const file = join(from.warming, name);
	const at = writtenAt(file);
	if (at === undefined) return undefined;
	if (warmIsOut(from, name, at)) {
		throw new ParkStays(
			`a neighbour is sending the warm of ${session}'s cache carry, which rewrites it, so it stays parked here for this carry`,
		);
	}
	const held = readFileSync(file);
	if (writtenAt(file) !== at) {
		throw new ParkStays(
			`${session}'s cache carry was written again while it was read, so it stays parked here for this carry`,
		);
	}
	if (held.length > largest) {
		throw new ParkStays(
			`${session}'s cache carry is ${held.length} bytes, more than the share takes (${largest}), so it stays parked here for this carry`,
		);
	}
	stagedAs(folder, warmAlong(session), held);
	return { name: warmAlong(session), bytes: held.length };
}

/** Stages the warms sent while it was parked in `folder`, or nothing where none wait. */
function pendingCopied(
	session: string,
	from: ParkedFrom,
	folder: string,
): Copied | undefined {
	let held: Buffer;
	try {
		held = readFileSync(join(from.pending, `${nameFor(session)}.jsonl`));
	} catch (error) {
		if (isGone(error)) return undefined;
		throw error;
	}
	stagedAs(folder, pendingWarmsAlong(session), held);
	return { name: pendingWarmsAlong(session), bytes: held.length };
}

/**
 * What goes with the session `marker` says is parked here: what its
 * done file says of the park, and its cache carry and its pending
 * warms staged in the carry's staging folder `folder`, to be placed
 * with that done file. Throws {@link ParkStays} where its carry can't
 * be copied now, or is larger than `largest`.
 */
export function parkedAlong(
	marker: Parked,
	from: ParkedFrom,
	folder: string,
	largest: number = SHARE_TAKES,
): ParkStaged {
	const { session } = marker;
	const warm = warmCopied(session, from, folder, largest);
	const pending = pendingCopied(session, from, folder);
	const will = willOf(from.flow, session);
	const placed = [warm, pending].flatMap((one) => (one ? [one.name] : []));
	const said: Required<ParkedHandover> = {
		landsParked: true,
		parked: {
			addresses: marker.addresses,
			parkedAt: marker.parkedAt,
			...(marker.afterMs === undefined ? {} : { afterMs: marker.afterMs }),
			...(marker.goesOn === true ? { goesOn: true } : {}),
			wake: marker.wake,
			...(will === undefined
				? {}
				: {
						wakesAt: will.wakes_at,
						willCell: will.cell,
						willSince: will.since,
					}),
			...(warm === undefined ? {} : { warm: warm.name, warmBytes: warm.bytes }),
			...(pending === undefined
				? {}
				: { pendingWarms: pending.name, pendingWarmsBytes: pending.bytes }),
		},
	};
	return { said, placed };
}
