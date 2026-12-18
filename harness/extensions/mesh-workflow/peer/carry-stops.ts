/**
 * What a carry's close stops among the session's background jobs, an
 * ordered one's (ordered-carry.ts) and the person's own (pausing.ts):
 * which of them are waits it names, and the end it leaves of each
 * for the session's start where it lands.
 *
 * A fleet or a round is carried with the session, not stopped, and a
 * job known only by a label cut short can't be told a wait, so
 * neither is named. A job its keeper runs again where the session
 * lands, as a timer is, is stopped for good only where nothing could
 * be left of it, and is named then.
 *
 * An ordered carry is refused while a command still at work is out,
 * so its close stops waits alone, and beside them the command that
 * only waited and asked the carry of the session itself, whose claim
 * that carry set aside (leases/own-ask.ts): its end is left as a
 * wait's is, in words of its own, and no note names it as a wait to
 * start again. The person's Carry asks nothing of the jobs, so its
 * close stops a command at work too, and leaves its end beside the
 * waits' ({@link worksAmong}).
 */

import { wholeWait } from "../../../lib/internal/priority/only-waits.ts";
import { waitProgramHere } from "../../../lib/internal/priority/wait-programs.ts";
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
	/**
	 * Judged by its whole command, as it was handed off, to only wait
	 * and ask the session's own carry
	 * (lib/internal/priority/asks-carry.ts).
	 */
	readonly asks?: boolean;
}

/**
 * Those of `running` that read as waits the close stops for good, a
 * program this machine names as one counted (wait-programs.ts), and
 * with them those that only wait and ask the session's own carry,
 * which lose as little.
 */
export function waitsAmong(
	running: readonly StoppingJob[],
): readonly StoppingJob[] {
	return running.filter(
		(job) =>
			job.asks === true ||
			job.waits === true ||
			(job.waits === undefined && wholeWait(job.label, waitProgramHere)),
	);
}

/**
 * Those of `running` a close stops for good that read as no wait: a
 * command still at work, or one whose label is cut too short to tell.
 */
export function worksAmong(
	running: readonly StoppingJob[],
): readonly StoppingJob[] {
	const waits = new Set(waitsAmong(running));
	return running.filter((job) => job.waits !== false && !waits.has(job));
}

/**
 * What a carry's end says of a command that only waited, of one at
 * work, and of one that only waited and asked the session's own carry.
 */
const SAID = {
	ask: [
		"that only waited and asked this session's own carry",
		"Ask again here only where it would have asked for another carry than the one that brought the session here.",
	],
	wait: [
		"that only waited",
		"Start it again here if this session still waits on what it watched; a file, a unit or a process of the machine it left is only there.",
	],
	work: [
		"still at work",
		"Run it again here if this session still wants what it would have said; what it had done on the machine it left is only there.",
	],
} as const;

/**
 * The end of each wait a carry to `to` stops, as its session reads it
 * where it lands, and of each of `works`, the commands at work it
 * stops; one with no id has nowhere to be said under.
 */
export function stoppedEnds(
	waits: readonly StoppingJob[],
	to: string,
	works: readonly StoppingJob[] = [],
): readonly LeftEnd[] {
	const ends = (jobs: readonly StoppingJob[], said: readonly string[]) =>
		jobs.flatMap(({ id, label, asks }) => {
			if (id === undefined) return [];
			const [as, then] = asks === true ? SAID.ask : said;
			return [
				{
					jobId: id,
					label,
					text: `The carry to ${to} stopped \`${label}\`, a background command ${as}: it did not come with the session and ended with no result. ${then}`,
				},
			];
		});
	return [...ends(waits, SAID.wait), ...ends(works, SAID.work)];
}

/**
 * The labels a carry's note names as stopped: `waits`, and each job
 * of `running` that is run again from what the carry leaves, where
 * `left` says it left nothing, as for a session nobody can name or a
 * log that can't be written. Nothing is run again where it lands
 * then, so a timer is a wait the close stops. A command that asked
 * the session's own carry is named by its end alone: a note that
 * names waits to start again would have it ask again.
 */
export function namedStopped(
	waits: readonly StoppingJob[],
	running: readonly StoppingJob[],
	left: boolean,
): readonly string[] {
	const unleft = left ? [] : running.filter((job) => job.again === true);
	return [...waits.filter((job) => job.asks !== true), ...unleft].map(
		(job) => job.label,
	);
}
