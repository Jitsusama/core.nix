/**
 * Whether a wake of a session landed parked would come back as that
 * session, asked before anything is asked of its node.
 *
 * A landing names the session's wake as a parking pi names its own,
 * `pi --session ID`, and a worker machine's launcher makes that start:
 * read from pi's sessions folder and begun in the hold's folder,
 * unless the launcher says more of itself. Every session a landing
 * parks is one a carry brought, whose record lies in a folder of its
 * own beneath that one. So a wake finds it only where the launcher
 * keeps a conversation across a start and begins a carried one in the
 * folder it arrived in; elsewhere it would open an empty conversation,
 * or stop at pi's question of whether to fork one, at a terminal
 * nobody is at (the reasons, with their days, are in
 * ../reload/laid.ts and ../session/worker-clock.ts). A session's own
 * pi parks only where this holds (extensions/park-workflow), and a
 * landing that parks in its place is held to the same, by the same
 * readers.
 *
 * Where a carried start begins is the launcher's own question, put to
 * `pi-carry begins` by name. A landing is that program, run from the
 * hold its launcher started, so it answers the question itself
 * (begins.ts) and starts nothing. Not seen: a harness laid between
 * the landing and the wake, whose pi-carry might answer otherwise.
 */

import { onRoom } from "../away/room.ts";
import { sessionsDir } from "../paths.ts";
import { BEGINS_CARRIED, KEEPS_SESSIONS, startMisses } from "../reload/laid.ts";
import { launcherFile, launcherSays } from "../reload/launcher-says.ts";
import { wakeAstray } from "../session/worker-clock.ts";
import { beginsOf } from "./begins.ts";

/** A session a carry laid here, about to be parked with no pi started. */
export interface LaidToPark {
	readonly session: string;
	/** Its log, as the arrival placed it. */
	readonly log: string;
	/** The folder it arrived in. */
	readonly cwd: string;
	readonly home: string;
	/** What the landing runs with: its node's socket and its launcher's words. */
	readonly env: NodeJS.ProcessEnv;
}

/**
 * Why a wake of `laid` on this machine would not come back as the
 * session it is, or nothing where everything read says it would. Off
 * a worker machine it is nothing: no node keeps a hold there, which
 * the landing refuses next. What the launcher says is read now, from
 * the file at `saysAt` or, where none is laid, from `laid.env`.
 */
export function wakeStrays(
	laid: LaidToPark,
	saysAt: string = launcherFile(),
): string | undefined {
	const { session, log, cwd, home, env } = laid;
	if (!onRoom(env)) return undefined;
	if (!launcherSays(KEEPS_SESSIONS, env, saysAt)) {
		return "its machine keeps no record across a start, so a wake would open an empty one";
	}
	const reads = sessionsDir(home);
	const begins = launcherSays(BEGINS_CARRIED, env, saysAt)
		? { session, asks: (asked: string) => begunIn(reads, asked) }
		: undefined;
	return (
		startMisses(log, reads, begins) ??
		wakeAstray(
			{
				args: [],
				folder: cwd,
				record: log,
				reads,
				...(begins === undefined ? {} : { begins }),
			},
			env,
			saysAt,
		)
	);
}

/** The folder `pi-carry begins` says a start by `session`'s id begins in. */
function begunIn(sessions: string, session: string): string | undefined {
	const begins = beginsOf(sessions, session);
	return begins !== undefined && "folder" in begins ? begins.folder : undefined;
}
