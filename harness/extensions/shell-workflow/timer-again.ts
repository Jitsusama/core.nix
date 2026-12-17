/**
 * A bash call that is only a timer, run again where its session lands.
 *
 * A carry to another machine closes the session, which stops every
 * command it has out, and the shell that slept is that machine's. A
 * timer's whole meaning is a time, though, so its call says how any
 * machine takes it up (`JobCarry.anywhere`): its command, when it
 * started and when its limit ends it. The carry leaves that in the
 * session's log (job-workflow's moved.ts), and the session's start
 * where it lands runs the command again under the job it had, with the
 * sleep and the limit it had left. Its end is said as the call's own
 * would have been, counted from its first start, so the session wakes
 * when its timer was due and never on its move.
 *
 * What is run is judged a timer again where it is taken up
 * (lib/internal/priority/timed-wait.ts, which reads a sleep until a
 * clock time and a loop until one beside a plain sleep): a log arrives
 * through a quest's handover, which a fenced command may write, and
 * nothing a record there says is run on its word.
 *
 * A wait on a program the machine's setting names
 * (lib/internal/priority/wait-programs.ts) goes the same road, and is
 * taken up only where the landing machine names the same program with
 * the same text: its limit's seconds are what it has left, and what
 * it waits on reaches that machine by whoever named it there. What
 * runs there is the text that machine read and summed, never the path
 * opened again; a machine that names no such program runs nothing and
 * says which program it lacks, so its session starts the wait again
 * or lets it go.
 */

import type { AgentToolResult } from "@earendil-works/pi-coding-agent";
import {
	isTimedWait,
	type ProgramText,
	timedWaitAgain,
	waitProgramOf,
} from "../../lib/internal/priority/timed-wait.ts";
import { waitProgramHere } from "../../lib/internal/priority/wait-programs.ts";
import { isCarriedShell } from "../../lib/internal/shell/carried.ts";
import {
	isTimerWork,
	TIMER_WORK,
	type TimerWork,
} from "../../lib/internal/shell/timer-work.ts";
import {
	finishWhenSettled,
	keepInTemp,
	spoken,
} from "../../lib/jobs/hand-off.ts";
import type { CarriedWork, JobCarry } from "../../lib/jobs/index.ts";
import type { Taking } from "../../lib/jobs/take-up.ts";

const MS_PER_SECOND = 1000;

/**
 * When a call started at `startedAt` with `timeout` seconds is ended by
 * its limit, or nothing for a call with none that counts.
 */
function deadlineOf(
	startedAt: number,
	timeout: number | undefined,
): number | undefined {
	if (timeout === undefined || !Number.isFinite(timeout) || timeout <= 0)
		return undefined;
	const deadline = startedAt + timeout * MS_PER_SECOND;
	return Number.isFinite(deadline) ? deadline : undefined;
}

/**
 * What any machine runs the call of `command` again from, started at
 * `startedAt` under a limit of `timeout` seconds; nothing for a
 * command that is no timer, nor a wait on a program `program` says
 * only waits on this machine.
 */
export function timerWorkOf(
	command: string,
	startedAt: number,
	timeout: number | undefined,
	program: ProgramText = waitProgramHere,
): TimerWork | undefined {
	if (!isTimedWait(command, program)) return undefined;
	const deadline = deadlineOf(startedAt, timeout);
	return {
		kind: TIMER_WORK,
		command,
		startedAt,
		...(deadline !== undefined ? { deadline } : {}),
	};
}

/**
 * How a timer's call is carried: to a process of this machine as
 * `carry()` carries its shell, with `timer` beside it so whoever takes
 * the shell up still knows it for one, and to any machine as `timer`,
 * until `ended` says its work is over.
 */
export function timerCarry(
	timer: TimerWork,
	carry: () => JobCarry | undefined,
	ended: () => boolean = () => false,
): JobCarry {
	return {
		what() {
			const work = carry()?.what();
			return isCarriedShell(work) ? { ...work, timer } : work;
		},
		handed: () => carry()?.handed(),
		anywhere: () => (ended() ? undefined : timer),
	};
}

/** What running a timer again needs from the session it landed in. */
export interface TimerRunner {
	/**
	 * Run `command` as the session's bash runs one, under `signal` and
	 * a limit of `timeout` seconds where it has one.
	 */
	readonly run: (
		command: string,
		timeout: number | undefined,
		signal: AbortSignal,
	) => Promise<AgentToolResult<unknown>>;
	/** How the call run under `signal` moves on within this machine. */
	readonly carryOf?: (signal: AbortSignal) => JobCarry | undefined;
	/** The job's label for a command, as its first call gave it. */
	readonly label: (command: string) => string;
	/**
	 * The conversation it landed in, whose output files are named for
	 * it; asked as its run ends, since a timer may be taken up before
	 * the session it landed in has said which it is.
	 */
	readonly session: () => string;
	readonly now?: () => number;
	/** Keep a finished timer's output somewhere the model can read it. */
	readonly keep?: (name: string, text: string) => string;
	/** The text of a program that only waits here, unless its setting's. */
	readonly program?: ProgramText;
}

/**
 * What is said of a wait on the program at `path` that landed where
 * the machine names no such program: it ended where its session left,
 * and only its session can say whether to wait again.
 */
function unnamedHere(label: string, path: string): string {
	return `\`${label}\` was waiting on ${path} when this session moved here, and was stopped by the move. This machine's own setting names no program at that path whose text here has the sum it gives, so it was not run again: run it again yourself if what it waited on still matters.`;
}

/**
 * How `work` is run again here, or nothing when it is no timer, which
 * leaves it said as not taken up: never run on a record's word alone.
 */
export function takeUpTimer(
	work: CarriedWork,
	runner: TimerRunner,
): Taking | undefined {
	if (!isTimerWork(work)) return undefined;
	const program = runner.program ?? waitProgramHere;
	const label = runner.label(work.command);
	if (!isTimedWait(work.command, program)) {
		// A wait in every word but its program, which this machine does
		// not name: nothing is run, and what is said names the program.
		const path = waitProgramOf(work.command);
		if (path === undefined) return undefined;
		return {
			start(job) {
				job.finish({ summary: unnamedHere(label, path), failed: true });
			},
		};
	}
	const now = runner.now ?? Date.now;
	let ended = false;
	let under: AbortSignal | undefined;
	return {
		// It moves on again as it came: from its first start, so the
		// sleep it has left is counted the same at every landing.
		carry: timerCarry(
			work,
			() => (under ? runner.carryOf?.(under) : undefined),
			() => ended,
		),
		start(job) {
			const at = now();
			const spent = at - work.startedAt;
			const left = work.deadline === undefined ? undefined : work.deadline - at;
			if (left !== undefined && left <= 0) {
				// Its limit passed while it was on its way: said as that
				// limit would have said it, and nothing is run.
				ended = true;
				job.finish({
					summary: `\`${label}\` ran out of time after ${spoken(spent)} and was stopped.`,
					failed: true,
				});
				return;
			}
			// The program's text is read here, once, and what is run is
			// that text: nothing is opened between this and the run.
			const command = timedWaitAgain(work.command, spent, program, at);
			if (command === undefined) {
				// Judged a wait as it was taken up and no longer one now, as
				// where the machine's setting or its program's text changed
				// between: never run as the record wrote it.
				ended = true;
				const path = waitProgramOf(work.command);
				job.finish({
					summary:
						path === undefined
							? `\`${label}\` was waiting when this session moved here, but it no longer reads as a wait here, so it was not run again.`
							: unnamedHere(label, path),
					failed: true,
				});
				return;
			}
			under = job.signal;
			const running = runner.run(
				command,
				left === undefined ? undefined : Math.ceil(left / MS_PER_SECOND),
				job.signal,
			);
			const settled = () => {
				ended = true;
			};
			running.then(settled, settled);
			finishWhenSettled(job, running, {
				label,
				input: { command: work.command },
				startedAt: work.startedAt,
				now,
				fileName: `${work.startedAt}-${job.id}`,
				keep: (name, text) => {
					const session = runner.session();
					const keep = runner.keep ?? keepInTemp(session, "pi-bash");
					return keep(`${session}-${name}`, text);
				},
			});
		},
	};
}
