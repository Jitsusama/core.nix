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
 * - the wake file the pack read here, which only this machine's
 *   settle reads, to retire that marker and no later one;
 * - a timed wake as the instant its will names, never a count begun
 *   again;
 * - the cache carry, copied as it lay beside the done file, and the
 *   warms sent while it was parked. A carry holds the last request as
 *   it was sent, so it is its owner's alone wherever it lies.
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
 * The pack removes nothing here: where the carry then fails, the
 * session is parked as it was. What it copied into the handover is
 * taken back where no done file comes to name it.
 */

import { randomUUID } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { willOf } from "../../mesh/own-wake.ts";
import { CARRY_SUFFIX, nameFor } from "../cache/warming-carry.ts";
import { isGone } from "../files/errno.ts";
import type { Parked } from "../session/park-marker.ts";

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

/** What a carry is given, and its done file says, of a session that lands parked. */
export interface ParkedCarried {
	/** The landing parks it and starts no pi. */
	readonly landsParked?: true;
	readonly parked?: ParkedSaid | undefined;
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

/** What a done file says of `carrying`'s park: both halves, or neither. */
export function parkedSaid(carrying: ParkedCarried): ParkedCarried {
	const { landsParked, parked } = carrying;
	return landsParked === true && parked !== undefined
		? { landsParked, parked }
		: {};
}

/**
 * Where a pack stages what it places in the handover `into`: under
 * `tmp/` of the hypha's own scratch, which no archive of the scratch
 * packs and no share reads, and which a run in the session's fence
 * can write where it can't write the folder beside the scratches.
 */
export const stagingOfPack = (into: string): string =>
	join(dirname(dirname(into)), "tmp", ".carrying");

/** Puts `held` in `into` as `name`, whole or not at all, its owner's alone. */
function placed(into: string, name: string, held: Buffer): void {
	const staging = stagingOfPack(into);
	mkdirSync(staging, { recursive: true, mode: 0o700 });
	const staged = join(staging, `${name}.${randomUUID()}`);
	writeFileSync(staged, held, { mode: 0o600 });
	renameSync(staged, join(into, name));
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

/** A file a pack placed beside the done file: its name there and its bytes. */
interface Copied {
	readonly name: string;
	readonly bytes: number;
}

/** Copies the session's cache carry into `into` as it lay, or nothing where it kept none. */
function warmCopied(
	session: string,
	from: ParkedFrom,
	into: string,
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
	placed(into, warmAlong(session), held);
	return { name: warmAlong(session), bytes: held.length };
}

/** Copies the warms sent while it was parked into `into`, or nothing where none wait. */
function pendingCopied(
	session: string,
	from: ParkedFrom,
	into: string,
): Copied | undefined {
	let held: Buffer;
	try {
		held = readFileSync(join(from.pending, `${nameFor(session)}.jsonl`));
	} catch (error) {
		if (isGone(error)) return undefined;
		throw error;
	}
	placed(into, pendingWarmsAlong(session), held);
	return { name: pendingWarmsAlong(session), bytes: held.length };
}

/**
 * What goes with the session `marker` says is parked here: what its
 * done file says of the park, its cache carry and its pending warms
 * copied into the handover `into`, which stands. Throws
 * {@link ParkStays}, having written nothing, where its carry can't be
 * copied now.
 */
export function parkedAlong(
	marker: Parked,
	from: ParkedFrom,
	into: string,
): Required<ParkedCarried> {
	const { session } = marker;
	const warm = warmCopied(session, from, into);
	const pending = pendingCopied(session, from, into);
	const wakesAt = willOf(from.flow, session)?.wakes_at;
	return {
		landsParked: true,
		parked: {
			addresses: marker.addresses,
			parkedAt: marker.parkedAt,
			...(marker.afterMs === undefined ? {} : { afterMs: marker.afterMs }),
			...(marker.goesOn === true ? { goesOn: true } : {}),
			wake: marker.wake,
			...(wakesAt === undefined ? {} : { wakesAt }),
			...(warm === undefined ? {} : { warm: warm.name, warmBytes: warm.bytes }),
			...(pending === undefined
				? {}
				: { pendingWarms: pending.name, pendingWarmsBytes: pending.bytes }),
		},
	};
}

/** Takes away what {@link parkedAlong} copied into `into` for `session`, where no done file came to name it. */
export function parkTakenBack(into: string, session: string): void {
	for (const name of [warmAlong(session), pendingWarmsAlong(session)]) {
		rmSync(join(into, name), { force: true });
	}
}
