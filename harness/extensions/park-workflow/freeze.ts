/**
 * A park on a room that asks to be frozen where it stands in place of
 * quitting, and takes up at the thaw as a start after a park does.
 *
 * The watch has said the park, written its marker and had its node
 * mark the hold by the time it comes here (watch.ts). What follows is
 * one order, and each step's place in it is what keeps a frozen
 * program a parked one that may be ended at any instant:
 *
 * 1. A seat that runs another harness than its node laid quits as
 *    before: its node ends frozen programs only for a harness laid
 *    since they froze, and a wake from a park starts on the one laid.
 * 2. The bus is told it freezes (lib/internal/session/freeze.ts), and
 *    every write a quit would have made is waited on, the hang-up of
 *    each connection to its node among them. One that fails or takes
 *    longer than {@link WRITES_WITHIN_MS} falls to the quit, whose
 *    shutdown writes it.
 * 3. Its node is asked (lib/mesh/own-freeze.ts). A refusal, a node
 *    from before the ask, no socket and no answer in the bound each
 *    fall to the quit, with one entry in its log saying which
 *    ({@link FREEZE_FELL}), so a day's falls can be counted.
 * 4. Thawed, it is the same process: the bus is told, the park watch
 *    starts as at any start, which finds the marker and says it woke,
 *    a harness laid meanwhile is started on at once, and its screen is
 *    drawn whole.
 *
 * Nothing here stops what a quit stops: the session's timers, its
 * steering and its screen run on through the thaw.
 */

import { fileURLToPath } from "node:url";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { messageOf } from "../../lib/internal/carry/message.ts";
import { laidElsewhere } from "../../lib/internal/reload/laid.ts";
import {
	type StartAgain,
	startAgainOf,
} from "../../lib/internal/reload/start-again.ts";
import {
	type Freezing,
	SESSION_FREEZING,
	SESSION_THAWED,
	type Thawed,
} from "../../lib/internal/session/freeze.ts";
import { askFreeze, type Freeze } from "../../lib/mesh/own-freeze.ts";
import type { Bus } from "./watch.ts";

/** The entry a session's log keeps of a freeze that fell to a quit. */
export const FREEZE_FELL = "park-freeze-fell";

/** The entry its log keeps of what a thaw couldn't take up. */
export const THAW_FAILED = "park-thaw-failed";

/**
 * How long the writes a quit would have made may take before the
 * freeze is given up for the quit, which makes them itself.
 */
export const WRITES_WITHIN_MS = 5_000;

/** Which way a freeze fell to the quit. */
export type Fall =
	/** It runs another harness than its node laid. */
	| "behind"
	/** A write a quit makes failed, or outlasted its bound. */
	| "unwritten"
	/** Its node refused. */
	| "refused"
	/** Its node is from before the ask. */
	| "older-node"
	/** No worker socket, or none that takes a connection. */
	| "unasked"
	/** No answer in the bound while it ran. */
	| "unanswered";

/** What a freeze is given of the session and the park. */
export interface Freezes {
	readonly env: NodeJS.ProcessEnv;
	readonly session: string;
	readonly ctx: ExtensionContext;
	readonly bus: Bus;
	/** Quit to park, as before the ask. */
	readonly quit: () => void;
	/** Take back a park whose quit failed, as the watch does. */
	readonly undo: (error: unknown) => void;
	/** Start the park watch as any start does. */
	readonly begin: () => void;
	/** Write an entry to the session's log. */
	readonly log: (customType: string, data: Record<string, unknown>) => void;
	/** Ask its node; {@link askFreeze} unless given. */
	readonly ask?: (env: NodeJS.ProcessEnv) => Promise<Freeze>;
	/** The harness laid, where it is another than this pi runs. */
	readonly laidElsewhere?: () => string | undefined;
	/** What answers an ask to start again on the harness laid. */
	readonly startAgain?: () => StartAgain | undefined;
	/** Draw the screen whole; a resize said to pi unless given. */
	readonly redraw?: () => void;
	readonly writesWithinMs?: number;
}

/** The harness this extension was loaded from. */
const RUNS = fileURLToPath(new URL("../..", import.meta.url));

/**
 * Freeze the session in place of quitting, and take up at the thaw;
 * or quit as before, saying in its log which way the freeze fell.
 * Answers once the session has thawed and taken up, or its quit is
 * asked.
 */
export async function freezeOrQuit(f: Freezes): Promise<"thawed" | Fall> {
	const fall = (which: Fall, why: string): Fall => {
		try {
			f.log(FREEZE_FELL, { fall: which, why, at: new Date().toISOString() });
		} catch {
			// A log that can't be written to counts one fall fewer; it quits.
		}
		try {
			f.quit();
		} catch (error) {
			try {
				f.undo(error);
			} catch {
				// The undo says in the window what it couldn't take back, and
				// thrown out of here it would end the process.
			}
		}
		return which;
	};
	const behind = (f.laidElsewhere ?? (() => laidElsewhere(RUNS)))();
	if (behind !== undefined) {
		return fall("behind", `its node laid another harness, ${behind}`);
	}
	const unwritten = await written(f);
	if (unwritten !== undefined) return fall("unwritten", unwritten);
	const answer = await (f.ask ?? askFreeze)(f.env);
	if (answer.kind === "refused") {
		return fall(answer.older ? "older-node" : "refused", answer.why);
	}
	if (answer.kind !== "thawed") return fall(answer.kind, answer.why);
	await thaw(f, answer.frozenMs);
	return "thawed";
}

/**
 * Tell the bus the session freezes and wait for every write a quit
 * would have made. Answers why not all of them are made, or nothing.
 */
async function written(f: Freezes): Promise<string | undefined> {
	const freezing: Freezing = { session: f.session, ctx: f.ctx, before: [] };
	try {
		f.bus.emit(SESSION_FREEZING, freezing);
	} catch (error) {
		return messageOf(error);
	}
	const withinMs = f.writesWithinMs ?? WRITES_WITHIN_MS;
	let late: ReturnType<typeof setTimeout> | undefined;
	const bound = new Promise<"late">((resolve) => {
		late = setTimeout(() => resolve("late"), withinMs);
	});
	try {
		const made = await Promise.race([Promise.all(freezing.before), bound]);
		return made === "late"
			? `what a quit writes wasn't written in ${Math.round(withinMs / 1000)} s`
			: undefined;
	} catch (error) {
		return messageOf(error);
	} finally {
		clearTimeout(late);
	}
}

/**
 * Take up as the same process runs again: whoever heard the freeze
 * first, then the park watch as any start runs it, then a harness laid
 * meanwhile, then the screen. A step that fails is said in the log and
 * never keeps the next from running.
 */
async function thaw(f: Freezes, frozenMs: number): Promise<void> {
	const failed = (step: string, error: unknown) => {
		try {
			f.log(THAW_FAILED, {
				step,
				why: messageOf(error),
				at: new Date().toISOString(),
			});
		} catch {
			// With no log to write to, only the note is lost.
		}
	};
	const thawed: Thawed = {
		session: f.session,
		ctx: f.ctx,
		frozenMs,
		after: [],
	};
	try {
		f.bus.emit(SESSION_THAWED, thawed);
	} catch (error) {
		failed("told", error);
	}
	for (const step of await Promise.allSettled(thawed.after)) {
		if (step.status === "rejected") failed("taken up", step.reason);
	}
	try {
		f.begin();
	} catch (error) {
		failed("watch", error);
	}
	// A wake from a park starts on the harness laid; its node ends the
	// frozen at a lay, so this is only the lay it had yet to read.
	if ((f.laidElsewhere ?? (() => laidElsewhere(RUNS)))() !== undefined) {
		try {
			await (f.startAgain ?? (() => startAgainOf(f.ctx)))()?.now(
				undefined,
				undefined,
				true,
			);
		} catch (error) {
			failed("laid", error);
		}
	}
	try {
		(f.redraw ?? (() => process.stdout.emit("resize")))();
	} catch (error) {
		failed("drawn", error);
	}
}
