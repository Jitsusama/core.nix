/**
 * The ledger's shedding as one run settles it (the library's shed.ts
 * says what is kept and what is left): by hand, in no session, and on
 * the terms every run that writes the ledger anew is held to
 * (anew.ts): a cap on what the drives may write, room beside the
 * ledger, the keepers' lease, the machine's stops, and one record of
 * what it did beside the ledger.
 *
 * A night's run is the one that nobody watches (`settleNight`). It
 * begins only where the ledger is reckoned to give back 4 GiB or
 * more, as the disk's owner ruled a rebuild worth its writes, under a
 * cap reckoned from what the ledger would keep and only where the run
 * is reckoned to fit it, once a night, and after a try that left the
 * ledger as it was only once twice as long has passed. Nothing in the
 * harness starts it: a machine's timer does, where one is laid.
 */

import { existsSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import {
	type GivesBack,
	givesBack,
	SHED_SUFFIX,
	type ShedTable,
	shedLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import {
	type AnewDeps,
	type AnewSettled,
	keptBytes,
	putInTimes,
	settleAnew,
	type TermsRecord,
} from "./anew.ts";
import { LEDGER_NAME } from "./keeper.ts";
import { homeStops } from "./shed-stops.ts";

/** The record of the last shedding, beside the ledger. */
export const SHED_NAME = "ledger-shed.json";

/** What a run said of itself. */
export interface ShedRecord extends TermsRecord {
	readonly before: { readonly calls: string; readonly turns: string };
	/** Each table's rows shed; none where the run ended before the ledger changed. */
	readonly tables: readonly ShedTable[];
}

/** How a run ended. */
export type ShedSettled =
	| Exclude<AnewSettled<ShedRecord>, { kind: "ran" }>
	| { readonly kind: "shed"; readonly record: ShedRecord };

/**
 * Shed the ledger in `dir` on those terms, and say what was done, in
 * the record `recordName` beside it.
 */
export async function settleShed(
	dir: string,
	deps: AnewDeps = {},
	recordName = SHED_NAME,
): Promise<ShedSettled> {
	const settled = await settleAnew(dir, deps, {
		recordName,
		noun: "shedding",
		done: "shed",
		suffix: SHED_SUFFIX,
		run: (ledger, now, asks) =>
			shedLedger(ledger, {
				now,
				...(deps.pieceRows === undefined ? {} : { pieceRows: deps.pieceRows }),
				...asks,
			}),
		said: (shed) => ({ before: shed.before, tables: shed.tables }),
	});
	return settled.kind === "ran"
		? { kind: "shed", record: settled.record }
		: settled;
}

/** What the last night's run was begun with, beside the ledger. */
export const NIGHT_NAME = "ledger-night.json";

/**
 * The record of the last night's shedding, beside the ledger: not
 * under the name a run by hand keeps, since an install from before
 * the ledger was shed by writing it anew reads a record of that name
 * with `tables` in it as leave to shed in place each day, and nobody
 * is there at night to see that none runs.
 */
export const NIGHT_SHED_NAME = "ledger-shed-night.json";

/** What a shedding must be reckoned to give back before a night's run begins: 4 GiB. */
export const WORTH_BYTES = 4 * 1024 ** 3;

/**
 * A night's cap: this many times what the ledger is reckoned to keep,
 * and these bytes beside for the machine's other writes, as the
 * disk's owner ruled once home's drives had written five times what
 * its ledger kept.
 */
const CAP_TIMES = 5.5;
const CAP_SPARE_BYTES = 6_000_000_000;

/** How long a night's run goes on before it ends with the ledger as it was. */
const NIGHT_AT_MOST_MS = 60 * 60_000;

/** How long after a night's try the next may begin: under a day, so each night has one. */
const TRY_EVERY_MS = 20 * 60 * 60_000;

/**
 * How often that wait doubles, once for each try in a row that began
 * and left the ledger as it was: to 32 times at the most, 27 days.
 */
const WAIT_DOUBLINGS = 5;

/** What a night's run is given beside a run's terms. */
export interface NightDeps extends AnewDeps {
	/** What a shedding must give back to be begun; 4 GiB unless set. */
	readonly worthBytes?: number;
}

/** How a night's run ended. */
export type NightSettled =
	| { readonly kind: "none" }
	/**
	 * A try was begun at `at`, too lately for another: `failed` tries in
	 * a row began and left the ledger as it was, and each doubled the wait.
	 */
	| { readonly kind: "tried"; readonly at: string; readonly failed: number }
	/** The ledger would give back less than a run is worth. */
	| { readonly kind: "small"; readonly gives: GivesBack }
	/**
	 * The drives are reckoned to write `needs` bytes for it, past its
	 * cap: the new file, and putting it in at what this machine's last
	 * one took.
	 */
	| {
			readonly kind: "over";
			readonly gives: GivesBack;
			readonly capBytes: number;
			readonly needs: number;
	  }
	| {
			readonly kind: "ran";
			readonly gives: GivesBack;
			readonly capBytes: number;
			readonly settled: ShedSettled;
	  };

/** The night's note in `dir` as it stands; nothing where none does. */
function noteKept(dir: string): string | undefined {
	try {
		return readFileSync(join(dir, NIGHT_NAME), "utf8");
	} catch {
		// No try yet.
		return undefined;
	}
}

/**
 * When the last night's try began by the note `kept`, and how many in
 * a row began and left the ledger as it was; nothing where none reads.
 */
function lastTry(
	kept: string | undefined,
): { at: string; failed: number } | undefined {
	try {
		const said: { at?: unknown; failed?: unknown } = JSON.parse(kept ?? "");
		if (typeof said.at !== "string") return undefined;
		const failed = Number(said.failed);
		return { at: said.at, failed: failed > 0 ? Math.floor(failed) : 0 };
	} catch {
		// No try yet, or a note cut short: none is counted.
		return undefined;
	}
}

/**
 * Shed the ledger in `dir` as a night's run does, with nobody
 * watching: only where no try was begun this night, the shedding is
 * reckoned to give back what makes it worth its writes, and its
 * writes are reckoned to fit its cap. The try is noted before it
 * begins, and as one that left the ledger as it was, so one that is
 * killed or fails is still the night's one and still counted: each
 * such try in a row doubles the wait before the next, since what
 * ended it may end the next the same way, having written as much.
 * One that shed the ledger is noted so once it ends, and one that
 * wrote nothing, since it was refused or found the lease held, spent
 * no try: the note is put back as it stood.
 */
export async function settleNight(
	dir: string,
	deps: NightDeps = {},
): Promise<NightSettled> {
	const ledger = join(dir, LEDGER_NAME);
	if (!existsSync(ledger)) return { kind: "none" };
	const now = (deps.now ?? Date.now)();
	const kept = noteKept(dir);
	const last = lastTry(kept);
	const failed = last?.failed ?? 0;
	if (last !== undefined) {
		const since = now - Date.parse(last.at);
		const wait = TRY_EVERY_MS * 2 ** Math.min(failed, WAIT_DOUBLINGS);
		// A note from a time still to come is a clock's mistake, and
		// holds nothing off.
		if (since >= 0 && since < wait) {
			return { kind: "tried", at: last.at, failed };
		}
	}
	const gives = await givesBack(ledger, now);
	if (gives.bytes < (deps.worthBytes ?? WORTH_BYTES)) {
		return { kind: "small", gives };
	}
	const keeps = Math.max(
		0,
		(await keptBytes(dir)) - (gives.bytes - gives.free),
	);
	const capBytes = Math.ceil(CAP_TIMES * keeps) + CAP_SPARE_BYTES;
	// Known before a byte is written: a run that would build its file
	// and end at the last ask is not begun.
	const needs = Math.ceil((1 + putInTimes(dir)) * keeps);
	if (needs > capBytes) return { kind: "over", gives, capBytes, needs };
	const at = new Date(now).toISOString();
	const note = (count: number): void =>
		writeWhole(
			join(dir, NIGHT_NAME),
			`${JSON.stringify({ at, gives, capBytes, failed: count })}\n`,
		);
	note(failed + 1);
	const settled = await settleShed(
		dir,
		{ atMostMs: NIGHT_AT_MOST_MS, ...deps, capBytes },
		NIGHT_SHED_NAME,
	);
	if (settled.kind === "shed") {
		if (settled.record.whole) note(0);
	} else if (kept === undefined) {
		rmSync(join(dir, NIGHT_NAME), { force: true });
	} else {
		writeWhole(join(dir, NIGHT_NAME), kept);
	}
	return { kind: "ran", gives, capBytes, settled };
}

/** What a run by hand is asked. */
export interface AskedByHand {
	capBytes?: number;
	minutes?: number;
	/** What the drives have written, where it is not the machine's own count. */
	drivesWrote?: () => number | undefined;
	/** What the run reads with the lease held, before it begins and after it ends. */
	held?: AnewDeps["held"];
}

/** What a run on this machine is given: what was asked, and this machine's stops. */
export function depsHere(asked: AskedByHand): AnewDeps {
	const stops = homeStops();
	return {
		pause: stops.pause,
		waits: stops.waits,
		stops: stops.reads,
		...(asked.capBytes === undefined ? {} : { capBytes: asked.capBytes }),
		...(asked.drivesWrote === undefined
			? {}
			: { drivesWrote: asked.drivesWrote }),
		...(asked.minutes === undefined
			? {}
			: { atMostMs: asked.minutes * 60_000 }),
		...(asked.held === undefined ? {} : { held: asked.held }),
	};
}

/**
 * Shed the ledger in `dir`, the package's own unless given, as a
 * night's run does, ending or resting as this machine's stops say.
 */
export async function nightHere(
	asked: Pick<AskedByHand, "minutes"> = {},
	dir = stateDir("observability"),
): Promise<NightSettled> {
	return await settleNight(dir, depsHere(asked));
}

/**
 * Shed the ledger in `dir`, the package's own unless given, under the
 * cap it is told and ending or resting as this machine's stops say.
 */
export async function shedHere(
	asked: AskedByHand = {},
	dir = stateDir("observability"),
): Promise<ShedSettled> {
	return await settleShed(dir, depsHere(asked));
}
