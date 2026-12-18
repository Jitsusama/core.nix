/**
 * A session that ends for a start that follows leaves its hypha's
 * list as it stands, and says so in a file of this machine's own.
 *
 * A seat on a worker machine starts again, on its own conversation,
 * each time its node lays another harness. Its end wrote its session
 * detached and its start, seconds later, wrote it attached under the
 * new process: two writes of the file its machine keeps beside the
 * hypha's README, each laid whole by mycelium on every machine the
 * hypha is shared with. On the machine every worker shares through, a
 * ten-minute read counted 51 such pairs from fourteen machines, of 435
 * files laid there. The first of each pair says what is untrue seconds
 * later and is read by nobody who acts on it in between: a session
 * that left for its own start still holds its hypha, as its presence,
 * parked, says.
 *
 * So an end that knows its start follows writes no detach. It knows
 * where it asked to be started again on the log it runs on and was
 * told it would be (`RESTART_ASK`, answered `restarting`): a rollover
 * starts again on a fresh log, which is another session, and its end
 * detaches as before. In the detach's place it leaves a file here
 * naming the session, the process that left and the hypha it is
 * listed on.
 *
 * The start that follows takes its file: where it settled on the same
 * hypha its attach has written the new process over the old, and where
 * it settled on another, or on none, the old listing is detached then.
 * A start that never comes is caught by the next session to start on
 * this machine, any hypha's: a file older than
 * {@link START_COMES_WITHIN_MS} is a session whose start did not
 * follow, and it is detached as its own end would have detached it,
 * only where its list still names the process that left. The time is
 * counted from the machine's boot where that is the later: a machine
 * stopped with its sessions between an end and a start comes back with
 * every file as old as its stop was long, and the first session back
 * would detach each of the others moments before its own start. Under a lay
 * a node starts its machine's seats one after another, so the next
 * start is seconds or minutes off. Until it comes, every reader that
 * asks after the process (`session-liveness.ts`) reads it gone, this
 * machine's own record of the session says it parked, and one that
 * reads the list's word alone reads the session attached.
 *
 * Known wrong: on a machine where no session starts again, as one
 * whose every seat failed to, nothing detaches, and the lists say
 * attached until a session starts there.
 */

import { mkdirSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import {
	captureSessionIdentity,
	detachSessionIfOwner,
} from "../../../lib/core/quest/lifecycle.ts";
import {
	type Booted,
	machineBooted,
} from "../../../lib/internal/machine/booted.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { atomicWriteFile } from "../../../lib/internal/quest/io.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	isRestartAsk,
	type RestartAsk,
} from "../../../lib/internal/session/park.ts";
import { releaseSessionOnShutdown } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";

/**
 * How long a start may take to follow before its session is read as
 * one that never started: a seat's start takes 3 to 30 seconds by the
 * read above, and a machine under load several times that.
 */
export const START_COMES_WITHIN_MS = 5 * 60_000;

/** A session that ended for a start to follow, as its file says it. */
export interface StartAwaited {
	readonly session: string;
	/** The process that left, as the hypha's list names it. */
	readonly instanceId: string;
	/** The folder of the hypha whose list names it. */
	readonly questDir: string;
	/** When it left, as an ISO time. */
	readonly at: string;
}

/** What a session id may be, so one names a file here and nothing else. */
const SAFE_SESSION_ID = /^[A-Za-z0-9._-]+$/;

/** Where this machine keeps a file for each session whose start is awaited. */
export function startsAwaitedDir(): string {
	return join(stateDir("quest-workflow"), "starts-awaited");
}

/** The file of `session`, or nothing for an id that names no file. */
function fileOf(session: string): string | undefined {
	if (!SAFE_SESSION_ID.test(session)) return undefined;
	return join(startsAwaitedDir(), `${session}.json`);
}

/** What a file's `text` says, or nothing where it is no such file. */
function awaitedIn(text: string): StartAwaited | undefined {
	let value: unknown;
	try {
		value = JSON.parse(text);
	} catch {
		return undefined;
	}
	if (!isRecord(value)) return undefined;
	const { session, instanceId, questDir, at } = value;
	if (typeof session !== "string" || !SAFE_SESSION_ID.test(session)) {
		return undefined;
	}
	if (typeof instanceId !== "string" || typeof questDir !== "string") {
		return undefined;
	}
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	return { session, instanceId, questDir, at };
}

/**
 * Say that `left` ended for a start that follows. Answers whether it
 * is said: an end whose word couldn't be written detaches as before.
 */
export function awaitStart(
	left: Omit<StartAwaited, "at">,
	now: Date = new Date(),
): boolean {
	const file = fileOf(left.session);
	if (file === undefined) return false;
	try {
		mkdirSync(startsAwaitedDir(), { recursive: true });
		const said: StartAwaited = { ...left, at: now.toISOString() };
		atomicWriteFile(file, `${JSON.stringify(said)}\n`);
		return true;
	} catch {
		// A state folder that can't be written: the end detaches instead.
		return false;
	}
}

/** Whether `session`'s end said a start follows, and none has taken it. */
export function startAwaited(session: string): StartAwaited | undefined {
	const file = fileOf(session);
	if (file === undefined) return undefined;
	try {
		const said = awaitedIn(readFileSync(file, "utf8"));
		// A file that names another session than its own name says nothing.
		return said?.session === session ? said : undefined;
	} catch {
		// No file: its end detached, or its start took it.
		return undefined;
	}
}

/** Take a session's file away, once what it stood for is settled. */
function settled(session: string): void {
	const file = fileOf(session);
	if (file === undefined) return;
	try {
		rmSync(file, { force: true });
	} catch {
		// A state folder that can't be written held no file to take.
	}
}

/** Detach `awaited` where its hypha's list still names the process that left. */
function detach(awaited: StartAwaited): boolean {
	try {
		const done = detachSessionIfOwner(
			awaited.questDir,
			awaited.session,
			awaited.instanceId,
		);
		return done.ok && done.detached;
	} catch {
		// Its hypha's folder went meanwhile: no list is left to say it in.
		return false;
	}
}

/**
 * The last ask each session of this process made to be started again,
 * held as it was sent: whoever starts it answers by writing
 * `restarting` on it, after this hears it, and takes that back the
 * same way where the process stayed up.
 */
const asked = new Map<string, RestartAsk>();

/**
 * The start of `session` came, settled on the hypha at `questDir` or
 * on none, in the process `instanceId` names. Its file goes, and the
 * listing its end left is detached as its end would have detached it:
 * which changes nothing where the start's attach wrote this process
 * over the one that left, and detaches one that settled elsewhere or
 * attached nothing. A start in the process that said it would leave,
 * on the hypha it is listed on, never left, and stays as listed.
 * What it asked before this start is over with it. Answers whether it
 * detached.
 */
export function startCame(
	session: string,
	questDir: string | null,
	instanceId: string,
): boolean {
	asked.delete(session);
	const awaited = startAwaited(session);
	if (awaited === undefined) return false;
	const neverLeft =
		awaited.questDir === questDir && awaited.instanceId === instanceId;
	const detached = !neverLeft && detach(awaited);
	settled(session);
	return detached;
}

/** Hear a session ask to be started again (`RESTART_ASK`'s payload). */
export function restartAsked(data: unknown): void {
	if (isRestartAsk(data)) asked.set(data.session, data);
}

/**
 * A session's ask is over: its end was taken back and it runs on, so
 * a later end is the end it says it is and no start is awaited for it.
 */
export function restartOver(session: string): void {
	asked.delete(session);
	settled(session);
}

/**
 * Whether `session`, running on the log at `log`, ends for its own
 * start to follow: it asked to be started again on that same log and
 * was told it will be.
 */
export function endsForItsStart(
	session: string,
	log: string | undefined,
): boolean {
	const ask = asked.get(session);
	return (
		log !== undefined && ask?.restarting === true && ask.sessionFile === log
	);
}

/**
 * A session's process ends: detach it on the loaded hypha, unless it
 * ends for its own start to follow, which is then awaited instead.
 * Every road an end takes comes here (pi's shutdown, a signal, a
 * host's stamp), each with the log the session runs on.
 */
export function releaseAtEnd(
	state: QuestState,
	session: string,
	log: string | undefined,
): void {
	if (state.questDir && endsForItsStart(session, log)) {
		const { instanceId } = captureSessionIdentity(session);
		const left = { session, instanceId, questDir: state.questDir };
		if (awaitStart(left)) return;
	}
	releaseSessionOnShutdown(state, session);
}

/**
 * Detach each session whose start never came: one that at `now` has
 * been awaited longer than {@link START_COMES_WITHIN_MS}, counted from
 * its file's time or from when the machine `booted`, whichever is the
 * later; a machine that won't say when it booted counts from the file
 * alone. A file that can't be read as one goes too, since nothing can
 * act on it. Answers the sessions it detached.
 */
export function releaseStartsThatNeverCame(
	now: Date = new Date(),
	booted: Booted = machineBooted,
): string[] {
	let names: string[];
	try {
		names = readdirSync(startsAwaitedDir());
	} catch {
		// No folder: no end here ever awaited a start.
		return [];
	}
	const released: string[] = [];
	const sinceBoot = booted() ?? 0;
	for (const name of names) {
		if (!name.endsWith(".json")) continue;
		const session = name.slice(0, -".json".length);
		const awaited = startAwaited(session);
		if (awaited === undefined) {
			settled(session);
			continue;
		}
		const awaitedSince = Math.max(Date.parse(awaited.at), sinceBoot);
		if (now.getTime() - awaitedSince <= START_COMES_WITHIN_MS) continue;
		if (detach(awaited)) released.push(awaited.session);
		settled(awaited.session);
	}
	return released;
}
