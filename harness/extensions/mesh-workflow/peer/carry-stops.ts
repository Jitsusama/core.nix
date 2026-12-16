/**
 * What an ordered carry's close stops among the session's background
 * jobs (ordered-carry.ts): which of them are waits it names, and the
 * end it leaves of each for the session's start where it lands.
 *
 * A fleet or a round is carried with the session, not stopped, and a
 * job known only by a label cut short can't be told a wait, so
 * neither is named. A job its keeper runs again where the session
 * lands, as a timer is, is stopped for good only where nothing could
 * be left of it, and is named then.
 */

import { wholeWait } from "../../../lib/internal/priority/only-waits.ts";
import type { LeftEnd } from "../../../lib/jobs/leaving.ts";

/** A background job running as a carried session closes. */
export interface StoppingJob {
	/** The job's id as the job list names it, where its end can be left. */
	readonly id?: string;
	/** As the job list names it, cut short where its command is long. */
	readonly label: string;
	/**
	 * Judged a wait by its whole command as it was handed off; false for
	 * one that runs no command, a fleet or a round, and left out where
	 * only its label can tell.
	 */
	readonly waits?: boolean;
	/**
	 * Run again by its keeper where the session lands, as a timer is,
	 * once the carry has left its work: named as no wait, and as a
	 * wait the close stops where nothing was left.
	 */
	readonly again?: boolean;
}

/** Those of `running` that read as waits the close stops for good. */
export function waitsAmong(
	running: readonly StoppingJob[],
): readonly StoppingJob[] {
	return running.filter(
		(job) =>
			job.waits === true || (job.waits === undefined && wholeWait(job.label)),
	);
}

/**
 * The end of each wait a carry to `to` stops, as its session reads it
 * where it lands; one with no id has nowhere to be said under.
 */
export function stoppedEnds(
	waits: readonly StoppingJob[],
	to: string,
): readonly LeftEnd[] {
	return waits.flatMap(({ id, label }) =>
		id === undefined
			? []
			: [
					{
						jobId: id,
						label,
						text: `The carry to ${to} stopped \`${label}\`, a background command that only waited: it did not come with the session and ended with no result. Start it again here if this session still waits on what it watched; a file, a unit or a process of the machine it left is only there.`,
					},
				],
	);
}

/**
 * The labels a carry's note names as stopped: `waits`, and each job
 * of `running` that is run again from what the carry leaves, where
 * `left` says it left nothing, as for a session nobody can name or a
 * log that can't be written. Nothing is run again where it lands
 * then, so a timer is a wait the close stops.
 */
export function namedStopped(
	waits: readonly StoppingJob[],
	running: readonly StoppingJob[],
	left: boolean,
): readonly string[] {
	const unleft = left ? [] : running.filter((job) => job.again === true);
	return [...waits, ...unleft].map((job) => job.label);
}
