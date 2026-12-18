/**
 * A settle and an arrival of one session, kept from working one
 * machine at once.
 *
 * A settle lets go what a session's carry left on this machine: its
 * trees and its hypha's temporary folder, and asked `--landed` the
 * scratch. It refuses where a pi here runs the session again, and an
 * arrival of that session back has no pi until it ends. So a settle
 * that ran while such an arrival was under way could judge a tree as
 * left and take it away as the arrival took it up as standing, and
 * the session began in a folder that was gone. While a carry waited
 * a day to be settled the two seldom met; a machine that settles in
 * the minutes after a move meets every move back inside them.
 *
 * So each lays a mark before it looks for the other's, which leaves
 * no order of the two in which neither sees the other. A settle that
 * finds an arrival's mark lets nothing go and says so, to be asked
 * again. An arrival that finds a settle's mark waits for that settle
 * to end before it reads a tree or the scratch, and is given up with
 * nothing laid where it has waited {@link WAITS_MS}.
 *
 * A mark is a file in this machine's state and not in the handover,
 * which a fenced command of the hypha writes. It is told by its time
 * and not by a pid, as a laying's claim is (scratch-lay-claim.ts): on
 * a cloud room an arrival runs in a pid namespace of its own, where a
 * settle's pid names nothing. A thread of its own freshens it, and
 * one nothing freshened for its kind's while ({@link SETTLE_STANDS_MS},
 * {@link ARRIVAL_STANDS_MS}) is what a process that died left. An arrival's mark is left to stand that long past the
 * arrival's end rather than taken away, since the session's pi isn't
 * up yet as its arrival ends, and a settle sees only a pi.
 *
 * What it doesn't do: keep two settles of one carry apart, which is
 * their asker's to do; mark an arrival where the folder of marks
 * can't be written, which goes on unmarked and still waits on a
 * settle's; or reach a fence that keeps this machine's state from
 * what runs in it. A mark names a hypha and a session and nothing of
 * who wrote it, so a fenced command that can write this state, as one
 * on a cloud room can, may lay a mark for any session and keep it
 * fresh for as long as it runs: that session's settles here let
 * nothing go meanwhile, and its arrivals here are given up after
 * their wait.
 */

import { randomUUID } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	statSync,
	unlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { stateDir } from "../paths.ts";
import { freshened } from "./scratch-lay-claim.ts";
import type { LandedWays } from "./settle-scratch-here.ts";

/** Which work on a session's place here a mark says is under way. */
export type Work = "settling" | "arriving";

/** One session's marks, and the folder they lie in. */
export interface Apart {
	/** The folder marks lie in ({@link apartDir}). */
	readonly dir: string;
	readonly hypha: string;
	readonly session: string;
}

/** How often a mark is freshened and looked for, where a test says. */
export interface Paced {
	readonly everyMs?: number;
	/** How long an unfreshened mark stands, in place of its kind's while. */
	readonly standsMs?: number;
	readonly pauseMs?: number;
	readonly waitsMs?: number;
}

/** How long a settle's mark nothing freshened still stands: as long as a laying's claim. */
const SETTLE_STANDS_MS = 15_000;
/**
 * How long an arrival's mark nothing freshened still stands, which
 * covers the seconds between an arrival's end and its pi's own record.
 */
const ARRIVAL_STANDS_MS = 60_000;
/** How long an arrival waits between looks at a settle's mark. */
const PAUSE_MS = 100;
/** How long an arrival waits on a settle before it is given up. */
const WAITS_MS = 600_000;
/** A mark unfreshened this long is taken away by whoever reads it. */
const SWEPT_MS = 3_600_000;

/** The folder this machine's marks lie in: its own state, beside what its settles keep. */
export function apartDir(): string {
	return join(stateDir("carry-settle"), "apart");
}

function startOf({ hypha, session }: Apart, work: Work): string {
	return `${hypha}.${session}.${work}.`;
}

/**
 * Whether `work` on the session's place here is under way: a mark of
 * it stands that was laid or freshened within `standsMs`. A folder
 * that isn't there or can't be listed holds none. One left longer
 * than {@link SWEPT_MS} is taken away as it is passed.
 */
export function underWay(
	apart: Apart,
	work: Work,
	standsMs: number = work === "settling" ? SETTLE_STANDS_MS : ARRIVAL_STANDS_MS,
): boolean {
	let names: string[];
	try {
		names = readdirSync(apart.dir);
	} catch {
		// No folder of marks: none was ever laid here.
		return false;
	}
	const start = startOf(apart, work);
	const now = Date.now();
	let stands = false;
	for (const name of names.filter((one) => one.startsWith(start))) {
		const mark = join(apart.dir, name);
		try {
			const age = now - statSync(mark).mtimeMs;
			if (age <= standsMs) stands = true;
			else if (age > SWEPT_MS) unlinkSync(mark);
		} catch {
			// Taken away since the listing: its work has ended.
		}
	}
	return stands;
}

/** A mark this process laid, and the two ways it ends. */
export interface Mark {
	/** Takes the mark away, as its work ends with nothing more to come. */
	readonly away: () => void;
	/** Leaves the mark to stand its while from now, freshened no more. */
	readonly lingers: () => void;
}

/**
 * Lays this process's mark of `work`, kept fresh on a thread of its
 * own until one of the ways it answers is called; nothing where the
 * mark can't be written.
 */
export function marked(
	apart: Apart,
	work: Work,
	everyMs?: number,
): Mark | undefined {
	const mark = join(apart.dir, `${startOf(apart, work)}${randomUUID()}`);
	try {
		mkdirSync(apart.dir, { recursive: true });
		writeFileSync(mark, work, { flag: "wx" });
	} catch {
		// Its folder can't be written: the caller says what follows.
		return undefined;
	}
	const stop = freshened(mark, everyMs);
	return {
		away: () => {
			stop();
			try {
				unlinkSync(mark);
			} catch {
				// Swept already: nothing of this one's is left.
			}
		},
		lingers: () => {
			stop();
			try {
				const now = new Date();
				utimesSync(mark, now, now);
			} catch {
				// Swept already: it stands no longer, as it would soon.
			}
		},
	};
}

/** Why a settle lets nothing go while an arrival of `session` is under way. */
export function arrivalUnderWay(session: string): string {
	return `This machine has an arrival of session ${session} under way, so nothing its carry left here is let go by this ask; it is asked again once that arrival has ended.`;
}

/** Why a settle lets nothing go where its mark can't be laid in `dir`. */
export function unmarked(session: string, dir: string): string {
	return `This machine couldn't write, in ${dir}, the mark that keeps a settle and an arrival of session ${session} apart, so nothing its carry left here is let go; ask again once that folder can be written.`;
}

/**
 * Runs `settles` under this process's mark of a settle, and answers
 * what it did; or, where an arrival of the session is under way or
 * the mark can't be laid, runs nothing and answers why untold.
 */
export async function settlesApart<T>(
	apart: Apart,
	settles: () => Promise<T>,
	paced: Paced = {},
): Promise<T | { readonly untold: string }> {
	const mark = marked(apart, "settling", paced.everyMs);
	if (mark === undefined) {
		return { untold: unmarked(apart.session, apart.dir) };
	}
	try {
		if (underWay(apart, "arriving", paced.standsMs)) {
			return { untold: arrivalUnderWay(apart.session) };
		}
		return await settles();
	} finally {
		mark.away();
	}
}

/**
 * `ways` with its letting-go of a scratch run as {@link settlesApart}
 * runs a settle, by the marks in `dir`.
 */
export function shedApart(
	ways: LandedWays,
	dir: string = apartDir(),
): LandedWays {
	return {
		...ways,
		shed: (asking) => {
			const { hypha, session } = asking;
			return settlesApart({ dir, hypha, session }, () => ways.shed(asking));
		},
	};
}

/**
 * Lays this process's mark of an arrival, then waits for as long as a
 * settle of the session is under way, calling `waiting` once where
 * it waits at all. Answers what to call as the arrival ends, or why
 * it is `held`, having waited `waitsMs` on a settle that didn't end.
 */
export async function arrivesApart(
	apart: Apart,
	paced: Paced = {},
	waiting: () => void = () => {},
): Promise<{ readonly ends: () => void } | { readonly held: string }> {
	const mark = marked(apart, "arriving", paced.everyMs);
	const waitsMs = paced.waitsMs ?? WAITS_MS;
	const until = Date.now() + waitsMs;
	let said = false;
	while (underWay(apart, "settling", paced.standsMs)) {
		if (Date.now() >= until) {
			mark?.away();
			return {
				held: `This machine has had a settle of session ${apart.session} under way for the ${Math.round(waitsMs / 1000)} s this arrival waited, so nothing of the arrival was laid; carry the session here again once that settle has ended.`,
			};
		}
		if (!said) waiting();
		said = true;
		await later(paced.pauseMs ?? PAUSE_MS);
	}
	return { ends: () => mark?.lingers() };
}

/**
 * {@link arrivesApart} for `pi-carry arrive` on this machine: answers
 * what to call as the process ends, and where the arrival is held,
 * says its `failed` line as an arrival says one and ends the process.
 */
export async function arrivingApartHere(
	hypha: string,
	session: string,
): Promise<() => void> {
	const came = await arrivesApart({ dir: apartDir(), hypha, session }, {}, () =>
		process.stderr.write(
			`pi-carry: a settle of session ${session} is under way here; this arrival waits for it to end\n`,
		),
	);
	if ("ends" in came) return came.ends;
	process.stderr.write(
		`${JSON.stringify({ kind: "failed", why: came.held })}\n`,
	);
	return process.exit(1);
}
