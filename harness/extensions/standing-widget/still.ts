/**
 * A session at rest with work owed is given a turn of its own
 * (lib/mesh/still.ts says why), by the same look that says a flow
 * reading (flow.ts) and only where that says nothing: its last run
 * ended on a `Waiting:` line an hour or more ago and no background
 * job of its own is out, which would wake it by ending.
 *
 * What costs least is read first: the session's own log, then its
 * jobs, then the mesh for the address it signs with, and only past
 * those the record. Each turn is
 * kept in the mesh folder's record of strains before it is asked,
 * `stands` with how long it rested, so a turn given is always
 * counted, and after it `needed` naming the cell itself as the one
 * that took it, or `unneeded` with why where no turn came of it.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../lib/internal/paths.ts";
import { aStopStands, stopsPlace } from "../../lib/internal/pineapple/stops.ts";
import type { BranchReader } from "../../lib/internal/session/branch-walk.ts";
import {
	endingOf,
	lastRun,
	restingLine,
	type SaidEntry,
} from "../../lib/internal/session/ending.ts";
import { askOwnFlow } from "../../lib/internal/session/own-flow-ask.ts";
import { findJobHost } from "../../lib/jobs/host.ts";
import { sessionAddress } from "../../lib/mesh/address.ts";
import { takeTurn } from "../../lib/mesh/own-flow.ts";
import {
	MOST_WAKES_A_DAY,
	stillDue,
	stillInLog,
	stillKey,
	stillSaid,
	stillsInDay,
} from "../../lib/mesh/still.ts";
import {
	keepStrain,
	STOPPED,
	type StrainLine,
	strainsKept,
	strainTime,
	strainWhy,
} from "../../lib/mesh/strain.ts";

/** A run that ended on a `Waiting:` line, and when. */
export interface Rest {
	/** What the line names, without its label. */
	readonly line: string;
	/** When the run ended, in milliseconds. */
	readonly since: number;
}

/** A session entry with the time pi stamped it. */
interface TimedEntry extends SaidEntry {
	readonly timestamp?: unknown;
}

/** A session's log, as the rest is read from it. */
export type RestLog = BranchReader<TimedEntry>;

/**
 * The rest `log` says its session is in: its last run ended on a
 * `Waiting:` line, since when that was said, or since `now` where its
 * entry holds no time. Nothing where its last run ended any other way
 * or is still under way, and nothing where the log can't be walked.
 */
export function restOf(log: RestLog, now: number): Rest | undefined {
	try {
		const run = lastRun(log);
		if (!run || endingOf(run.text) !== "waiting") return undefined;
		const line = restingLine(run.text);
		if (!line) return undefined;
		const stamped = log.getEntry(run.id)?.timestamp;
		const at = typeof stamped === "string" ? Date.parse(stamped) : Number.NaN;
		return { line, since: Number.isFinite(at) ? Math.min(at, now) : now };
	} catch {
		// A log this can't walk says no rest.
		return undefined;
	}
}

/** Where a turn for a session at rest is judged from. */
export interface StillPlaces {
	/** The folder every session of the machine takes its turn in (flow.ts). */
	readonly flow: string;
	/** The mesh folder, where the record of strains is kept. */
	readonly mesh: string;
	/** Whether a stop of the person's stands, or can't be read. */
	readonly stopStands: () => boolean;
	/** How many background jobs of the session's own are out. */
	readonly jobs: () => number;
}

/** Where a session of this pi is judged from, its turns taken in `flow`. */
export function stillPlaces(pi: ExtensionAPI, flow: string): StillPlaces {
	return {
		flow,
		mesh: stateDir("mesh-workflow"),
		stopStands: () => aStopStands(stopsPlace(process.env)),
		jobs: () => findJobHost(pi.events)?.pending?.() ?? 0,
	};
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/** A turn to give, and how to keep what came of it. */
export interface StillTold {
	readonly said: string;
	/** Keeps that the turn was asked. It never throws. */
	readonly given: () => Promise<void>;
	/** Keeps that no turn came of it, and `why`. It never throws. */
	readonly lost: (why: string) => Promise<void>;
}

/**
 * The turn `at.session` is owed at rest at `at.now`, its `stands`
 * line kept: nothing where its log says no rest, a job of its own is
 * out, the turn is due later or it was given its turns in a row or
 * its day's, where it is paused or the mesh names no address it signs
 * with, where a stop of the person's stands (kept once), where another
 * session of the machine took a turn within the pace, or where the
 * record can't be read or kept, since nothing is asked that the
 * record doesn't hold.
 */
export async function stillAtRest(
	places: StillPlaces,
	bus: Bus,
	at: {
		readonly session: string;
		readonly log: RestLog;
		readonly entries: readonly unknown[];
		readonly now: number;
	},
): Promise<StillTold | undefined> {
	const rest = restOf(at.log, at.now);
	if (rest === undefined || places.jobs() > 0) return undefined;
	const mesh = askOwnFlow(bus, at.session, undefined);
	if (mesh === undefined || mesh.paused) return undefined;
	// Only a word put to an address of its own ends a row of turns.
	const own = [sessionAddress(at.session), mesh.cell];
	const due = stillDue(rest.since, stillInLog(at.entries, own), at.now);
	if (due === undefined || due > at.now) return undefined;
	const strain = stillKey(mesh.cell);
	const lines = await strainsKept(places.mesh, at.now);
	if (stillsInDay(lines, [strain], at.now) >= MOST_WAKES_A_DAY) {
		return undefined;
	}
	const why = strainWhy(rest.line);
	const keep = (more: Partial<StrainLine> & Pick<StrainLine, "moved">) =>
		keepStrain(places.mesh, at.now, {
			at: strainTime(at.now),
			strain,
			...more,
		});
	if (places.stopStands()) {
		const newest = lines.filter((one) => one.strain === strain).at(-1);
		const said = newest?.held === true && newest.why === STOPPED;
		if (!said) await keep({ moved: "unneeded", why: STOPPED, held: true });
		return undefined;
	}
	if (!takeTurn(places.flow, at.now)) return undefined;
	await keep({
		moved: "stands",
		rested: Math.round((at.now - rest.since) / 1000),
		why,
	});
	const after = (more: Partial<StrainLine> & Pick<StrainLine, "moved">) =>
		keep(more).catch(() => {
			// The `stands` line already counts the turn.
		});
	return {
		said: stillSaid({
			minutes: Math.floor((at.now - rest.since) / 60_000),
			line: rest.line,
		}),
		given: () => after({ moved: "needed", took: mesh.cell, why }),
		lost: (lostWhy) => after({ moved: "unneeded", why: strainWhy(lostWhy) }),
	};
}

/**
 * Gives the session `ctx` is the turn it is owed at rest, where one
 * is, as a line of its own, and keeps what came of it. `atRest` is
 * the look's own reading of rest (flow.ts), asked again here since
 * the judging took a while and a run may have begun.
 */
export async function stillLook(
	still: StillPlaces,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	atRest: (ctx: ExtensionContext) => boolean,
): Promise<void> {
	const owed = await stillAtRest(still, pi.events, {
		session: ctx.sessionManager.getSessionId(),
		log: ctx.sessionManager,
		entries: ctx.sessionManager.getBranch(),
		now: Date.now(),
	});
	if (owed === undefined) return;
	if (!atRest(ctx)) {
		await owed.lost("a run began as it was read");
		return;
	}
	try {
		pi.sendUserMessage(owed.said);
	} catch (error) {
		await owed.lost(error instanceof Error ? error.message : String(error));
		return;
	}
	await owed.given();
}
