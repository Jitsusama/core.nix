/**
 * The claim one laying of a session's scratch holds against another,
 * across processes.
 *
 * `pi-carry lays` is asked for one session by more than one asker:
 * its pi as a turn begins, and its machine's node as the last part of
 * the scratch lands, so an idle session's parts are laid with no turn
 * of its own. Both read the same record as unlaid, and the second
 * laid over the first what the first had laid. So each asking takes
 * this claim first and the second waits for the first to end, then
 * reads the record anew and finds the scratch laid.
 *
 * The claim is a file among the scratch's arrivals, made with `wx`
 * and kept fresh by its time: a thread of its own touches it every
 * few seconds, since a laying of gigabytes keeps the process's own
 * thread for many seconds and a timer there would never run. One
 * nothing has freshened for {@link STALE_MS} is what a killed laying
 * left, and is taken over. It is told by its time and not by a pid,
 * because a node runs the laying in a fence of its own, where the
 * other asker's pid names nothing.
 *
 * What it doesn't do: bound the wait on a holder that keeps its claim
 * fresh, which is whoever asked's to do, as a pi stops its asking
 * after a while; or hold anything up where the claim can't be
 * written, as on a scratch with no arrivals' folder: the laying then
 * goes on unclaimed, as every laying did before this.
 */

import { randomUUID } from "node:crypto";
import {
	linkSync,
	readFileSync,
	renameSync,
	statSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { Worker } from "node:worker_threads";
import { newestArrival } from "./arrival-from.ts";

/** How often a held claim is freshened. */
const EVERY_MS = 2_000;
/** A claim nothing has freshened for this long was left by a laying that died. */
const STALE_MS = 15_000;
/** How long an asker waits between looks at a claim another holds. */
const PAUSE_MS = 250;

/**
 * What freshens a claim, on a thread of its own: plain script, since
 * a thread started from words is read as none other, reaching node's
 * modules through `process.getBuiltinModule`, which a thread has
 * under either module type.
 */
const FRESHENS = `
const { workerData } = process.getBuiltinModule("node:worker_threads");
const { utimesSync } = process.getBuiltinModule("node:fs");
setInterval(() => {
	try {
		const now = new Date();
		utimesSync(workerData.claim, now, now);
	} catch {
		// Gone or taken away: nothing left to freshen.
	}
}, workerData.every);
`;

/**
 * Keeps the file at `claim` fresh every `everyMs`, on a thread of
 * its own, until what it answers is called: for a claim here, and
 * for the hold on a session's passes ahead (scratch-ahead-held.ts),
 * which is told by its time as a claim is.
 */
export function freshened(claim: string, everyMs: number = EVERY_MS) {
	const freshens = new Worker(FRESHENS, {
		eval: true,
		workerData: { claim, every: everyMs },
	});
	freshens.unref();
	return () => void freshens.terminate();
}

/** Where the claim on laying `session`'s scratch lies, under `scratch`. */
export function claimOf(scratch: string, session: string): string {
	return join(scratch, "arrivals", `${session}.laying`);
}

/** Whether the file at `path` was written or freshened within `staleMs`; nothing where none is there. */
function freshAt(path: string, staleMs: number): boolean | undefined {
	try {
		return Date.now() - statSync(path).mtimeMs <= staleMs;
	} catch {
		return undefined;
	}
}

/**
 * Takes away the claim at `claim` that nothing freshened, by moving
 * it aside first: between the look that judged it left and this,
 * another asker may have taken it over and made its own, and taking
 * that one away by name would let two lay at once. One moved aside
 * that is fresh after all is put back.
 */
function takenOver(claim: string, staleMs: number): void {
	const aside = `${claim}.${randomUUID()}`;
	try {
		renameSync(claim, aside);
	} catch {
		// Gone already: whoever held it gave it back, or another took it over.
		return;
	}
	try {
		if (freshAt(aside, staleMs) === true) linkSync(aside, claim);
	} catch {
		// Another made its own meanwhile, which stands.
	}
	try {
		unlinkSync(aside);
	} catch {
		// Nothing to take away.
	}
}

/**
 * Takes the claim on laying `session`'s scratch, which lies with its
 * newest arrival under `workspaces`, as {@link layingClaimed} does;
 * nothing is claimed for a session that names none or came nowhere
 * here, since nothing of its would be laid.
 */
export async function layingClaimedFor(
	workspaces: string,
	session: string | undefined,
): Promise<() => void> {
	const newest =
		session === undefined ? undefined : newestArrival(session, workspaces);
	if (session === undefined || newest === undefined) return () => {};
	return layingClaimed(claimOf(join(workspaces, newest.under), session));
}

/**
 * Takes the claim at `claim`, waiting for as long as another holds
 * it fresh, and answers what gives it back, which takes away only a
 * claim that is still this one's. Where it can't be written for any
 * reason but another holding it, nothing is claimed and what it
 * answers does nothing.
 */
export async function layingClaimed(
	claim: string,
	at: {
		readonly everyMs?: number;
		readonly staleMs?: number;
		readonly pauseMs?: number;
	} = {},
): Promise<() => void> {
	const staleMs = at.staleMs ?? STALE_MS;
	const mine = randomUUID();
	for (;;) {
		try {
			writeFileSync(claim, mine, { flag: "wx" });
			break;
		} catch (error) {
			if ((error as NodeJS.ErrnoException).code !== "EEXIST") return () => {};
		}
		if (freshAt(claim, staleMs) === false) takenOver(claim, staleMs);
		else await later(at.pauseMs ?? PAUSE_MS);
	}
	const stop = freshened(claim, at.everyMs);
	return () => {
		stop();
		try {
			if (readFileSync(claim, "utf8") === mine) unlinkSync(claim);
		} catch {
			// Taken over and given back since: nothing of this one's is left.
		}
	};
}
