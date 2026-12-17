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
 * cap reckoned from what the ledger would keep, once a night, and
 * not while a keeper's pass is due. Nothing in the harness starts it:
 * a machine's timer does, where one is laid.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
	type GivesBack,
	givesBack,
	type ShedTable,
	shedLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import {
	type AnewDeps,
	type AnewSettled,
	keptBytes,
	settleAnew,
	type TermsRecord,
} from "./anew.ts";
import { LEDGER_NAME, passDue, readStamp } from "./keeper.ts";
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

/** Shed the ledger in `dir` on those terms, and say what was done. */
export async function settleShed(
	dir: string,
	deps: AnewDeps = {},
): Promise<ShedSettled> {
	const settled = await settleAnew(dir, deps, {
		recordName: SHED_NAME,
		noun: "shedding",
		done: "shed",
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

/** What a night's run is given beside a run's terms. */
export interface NightDeps extends AnewDeps {
	/** What a shedding must give back to be begun; 4 GiB unless set. */
	readonly worthBytes?: number;
	/** Whether a keeper's pass is due in `dir` at `now`; by its stamp unless set. */
	readonly passIsDue?: (dir: string, now: number) => boolean;
}

/** How a night's run ended. */
export type NightSettled =
	| { readonly kind: "none" }
	/** A try was begun within the night, at `at`. */
	| { readonly kind: "tried"; readonly at: string }
	/** A keeper's pass is due, and the run waits for it. */
	| { readonly kind: "due" }
	/** The ledger would give back less than a run is worth. */
	| { readonly kind: "small"; readonly gives: GivesBack }
	| {
			readonly kind: "ran";
			readonly gives: GivesBack;
			readonly capBytes: number;
			readonly settled: ShedSettled;
	  };

/** When the last night's try in `dir` began; nothing where none reads. */
function triedAt(dir: string): string | undefined {
	try {
		const kept: { at?: unknown } = JSON.parse(
			readFileSync(join(dir, NIGHT_NAME), "utf8"),
		);
		return typeof kept.at === "string" ? kept.at : undefined;
	} catch {
		// No try yet, or a note cut short: none is counted.
		return undefined;
	}
}

/**
 * Shed the ledger in `dir` as a night's run does, with nobody
 * watching: only where no try was begun this night, no keeper's pass
 * is due, so the ledger is as current as its sessions' logs, and the
 * shedding is reckoned to give back what makes it worth its writes.
 * The try is noted before it begins, so one that ends early, is
 * refused or fails is still the night's one.
 */
export async function settleNight(
	dir: string,
	deps: NightDeps = {},
): Promise<NightSettled> {
	const ledger = join(dir, LEDGER_NAME);
	if (!existsSync(ledger)) return { kind: "none" };
	const now = (deps.now ?? Date.now)();
	const tried = triedAt(dir);
	if (tried !== undefined && now - Date.parse(tried) < TRY_EVERY_MS) {
		return { kind: "tried", at: tried };
	}
	const due = deps.passIsDue ?? ((at, when) => passDue(readStamp(at), when));
	if (due(dir, Date.now())) return { kind: "due" };
	const gives = await givesBack(ledger, now);
	if (gives.bytes < (deps.worthBytes ?? WORTH_BYTES)) {
		return { kind: "small", gives };
	}
	const keeps = Math.max(
		0,
		(await keptBytes(dir)) - (gives.bytes - gives.free),
	);
	const capBytes = Math.ceil(CAP_TIMES * keeps) + CAP_SPARE_BYTES;
	writeWhole(
		join(dir, NIGHT_NAME),
		`${JSON.stringify({ at: new Date(now).toISOString(), gives, capBytes })}\n`,
	);
	const settled = await settleShed(dir, {
		atMostMs: NIGHT_AT_MOST_MS,
		...deps,
		capBytes,
	});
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
