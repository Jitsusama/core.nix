/**
 * The jobs a session is holding: running, finished and waiting to be
 * said, or said and gone.
 *
 * A job is held from `start` until its result is in the session, so its
 * producer can keep showing progress until then and the person can see
 * it in the list. The registry owns each job's stop, so stopping the
 * session stops everything it started.
 */

import {
	type CarriedWork,
	type Job,
	type JobFinished,
	type JobHold,
	type JobHost,
	type JobOutcome,
	type JobSaid,
	type JobSpec,
	jobStopReason,
	type RunningJob,
} from "../../lib/jobs/index.ts";
import type { JobResult } from "./outbox.ts";

/**
 * The most of a summary said to the model. A producer puts the whole
 * output somewhere and names it in the summary; this bounds one that
 * did not.
 */
export const MAX_SUMMARY_CHARS = 4_000;

/**
 * How many ended jobs a registry keeps for a read after their end: as
 * many as a session is likely to ask after, each a label and the end of
 * what its work said.
 */
export const ENDED_KEPT = 16;

/** A job that has ended, as a read after its end says it. */
export interface JobEnd {
	readonly kind: string;
	readonly label: string;
	/** True when the agent stopped it here, so no message said its end. */
	readonly stopped?: true;
	/** What its work said, where its producer held it. */
	readonly said?: JobSaid;
}

/** One job as the list shows it. */
export interface JobEntry {
	readonly id: string;
	readonly spec: JobSpec;
	readonly state: "running" | "finished";
	/**
	 * When this registry opened it, in ms: kept as the registry is handed
	 * on at a reload or a rollover, so its work's start survives both.
	 */
	readonly startedAt: number;
}

/**
 * The state a job whose work is under way is said in: what it waits
 * on, where its call stands at an approval panel, and `running`
 * otherwise. A registry carried from older code holds specs that say
 * nothing of what they wait on.
 */
export function runningState(spec: JobSpec): string {
	const waits = typeof spec.waitsOn === "function" ? spec.waitsOn() : undefined;
	return waits ?? "running";
}

/** A running job handed to another process, as that process takes it up. */
export interface CarriedJob {
	readonly id: string;
	readonly kind: string;
	readonly label: string;
	readonly toolCallId?: string;
	readonly work: CarriedWork;
}

/** The registry, which is also the host producers are handed. */
export interface Jobs extends JobHost {
	list(): readonly JobEntry[];
	/** Stop a job for the person, saying so to the model. */
	stop(id: string): void;
	/**
	 * Stop a job for the agent, whose tool call is told how it went, so
	 * nothing more is said: `stopped`, or why it was not.
	 */
	stopForAgent(id: string): AgentStop;
	/**
	 * How the job once held as `id` ended, and what its work said where
	 * its producer held that, for one of the last `ENDED_KEPT` to end
	 * here; nothing for a job still running or one never held. Asking
	 * changes nothing.
	 */
	endOf(id: string): JobEnd | undefined;
	/** These results are in the session: tell their producers and let go. */
	delivered(isWaiting: (id: string) => boolean): void;
	/** The session ended: stop everything and accept nothing more. */
	close(): void;
	/** A job under the id `id`, as another process carried it here. */
	adopt(id: string, spec: JobSpec): Job;
	/** Ids another process gave, which new jobs pass so none is said twice. */
	reserve(ids: readonly string[]): void;
	/**
	 * The session moves to another process: hand on every running job that
	 * can be carried, letting it go unstopped, and say what each was.
	 */
	carryOut(): readonly CarriedJob[];
	/**
	 * The running jobs that hold a move, since they can't be carried, or
	 * whose work `carriable` refuses. Where the session is `leaving` the
	 * machine, a job whose work any machine takes up holds nothing: it
	 * is left in the log and run again where the session lands.
	 */
	holds(
		carriable?: (work: CarriedWork) => boolean,
		leaving?: boolean,
	): readonly JobHold[];
	/** The jobs whose work is still under way, oldest first. */
	running(): readonly RunningJob[];
}

/** What came of an agent's stop. */
export type AgentStop = "stopped" | "finished" | "unknown";

interface Held {
	readonly spec: JobSpec;
	readonly controller: AbortController;
	readonly listeners: (() => void)[];
	readonly startedAt: number;
	finished: boolean;
}

/**
 * What a finished job says, bounded: both its ends, cut in the middle.
 * A summary opens on how the work ended and closes on where the rest of
 * it is kept, so a cut that kept only its start took the file's name
 * off the very summaries long enough to need one.
 */
function bounded(outcome: JobOutcome): string {
	const text = outcome.failed ? `Failed. ${outcome.summary}` : outcome.summary;
	if (text.length <= MAX_SUMMARY_CHARS) return text;
	const half = MAX_SUMMARY_CHARS / 2;
	const left = text.length - MAX_SUMMARY_CHARS;
	return `${text.slice(0, half)}\n[${left} characters left out here, to keep to ${MAX_SUMMARY_CHARS}]\n${text.slice(-half)}`;
}

/**
 * A registry whose finished jobs go to `post`, telling `changed` each
 * time. `retract` takes a posted result back if it has not gone out.
 * `ended` hears each job's work end, once, including the jobs a closing
 * session stops, whose results nobody will say. `now` stamps each
 * job's start as it opens.
 */
export function createJobs(
	post: (result: JobResult) => void,
	changed: () => void,
	retract: (jobId: string) => boolean = () => false,
	ended: (finished: JobFinished) => void = () => {},
	now: () => number = Date.now,
): Jobs {
	const held = new Map<string, Held>();
	// The jobs that ended here, oldest first, for a read after their end.
	const past = new Map<string, JobEnd>();
	let next = 1;
	let closed = false;

	const remember = (id: string, end: JobEnd) => {
		past.delete(id);
		past.set(id, end);
		for (const oldest of past.keys()) {
			if (past.size <= ENDED_KEPT) break;
			past.delete(oldest);
		}
	};

	const end = (id: string, spec: JobSpec, failed: boolean) => {
		ended({
			jobId: id,
			kind: spec.kind,
			...(spec.toolCallId !== undefined ? { toolCallId: spec.toolCallId } : {}),
			failed,
		});
	};

	const finish = (id: string, outcome: JobOutcome) => {
		if (closed) return;
		const job = held.get(id);
		if (!job || job.finished) {
			// Its end is said already, by a stop here or the person's: only
			// what its work said, which arrives once that work is down, is
			// still wanted, for a read of what the stop cut short.
			const was = past.get(id);
			if (was && was.said === undefined && outcome.said !== undefined) {
				past.set(id, { ...was, said: outcome.said });
			}
			return;
		}
		job.finished = true;
		const { kind, label } = job.spec;
		remember(id, {
			kind,
			label,
			...(outcome.said !== undefined ? { said: outcome.said } : {}),
		});
		post({ jobId: id, label, text: bounded(outcome) });
		end(id, job.spec, outcome.failed === true);
		changed();
	};

	const reserve = (ids: readonly string[]) => {
		for (const id of ids) {
			const number = Number(/^j(\d+)$/.exec(id)?.[1]);
			if (Number.isInteger(number)) next = Math.max(next, number + 1);
		}
	};

	const open = (id: string, spec: JobSpec): Job => {
		const controller = new AbortController();
		const job: Held = {
			spec,
			controller,
			listeners: [],
			startedAt: now(),
			finished: false,
		};
		if (closed) controller.abort(jobStopReason("session"));
		else held.set(id, job);
		// Work run again under the id it had is read as it runs, not as it ended.
		past.delete(id);
		changed();
		return {
			id,
			signal: controller.signal,
			finish: (outcome) => finish(id, outcome),
			onDelivered: (listener) => {
				job.listeners.push(listener);
			},
			withdraw: () => {
				if (!job.finished || !held.has(id) || !retract(id)) return false;
				held.delete(id);
				// What it said stopped being true, so no read says it either.
				past.delete(id);
				// Nothing will be said, so whatever showed it waiting can go.
				for (const listener of job.listeners.splice(0)) listener();
				changed();
				return true;
			},
		};
	};

	return {
		start: (spec) => open(`j${next++}`, spec),
		adopt(id, spec) {
			reserve([id]);
			return open(id, spec);
		},
		reserve,
		carryOut() {
			const carried: CarriedJob[] = [];
			for (const [id, job] of held) {
				if (job.finished) continue;
				const work = job.spec.carry?.what();
				if (work === undefined) continue;
				job.spec.carry?.handed();
				// Let go unstopped and unended: its end is said where it went.
				held.delete(id);
				const { kind, label, toolCallId } = job.spec;
				carried.push({
					id,
					kind,
					label,
					...(toolCallId !== undefined ? { toolCallId } : {}),
					work,
				});
			}
			if (carried.length > 0) changed();
			return carried;
		},
		holds: (carriable = () => true, leaving = false) =>
			[...held]
				.filter(([, job]) => {
					if (job.finished) return false;
					// Presence says such a job is laid again, so it must hold no
					// carry that leaves: a timer whose shell isn't kept was said
					// movable and then refused each order (council, 16 December).
					if (leaving && job.spec.carry?.anywhere?.() !== undefined)
						return false;
					const work = job.spec.carry?.what();
					return work === undefined || !carriable(work);
				})
				.map(([id, job]) => ({
					id,
					kind: job.spec.kind,
					label: job.spec.label,
				})),
		// Held covers both: a job leaves only once its result is said.
		pending: () => held.size,
		running: () =>
			[...held]
				.filter(([, job]) => !job.finished)
				.map(([id, job]) => ({
					id,
					kind: job.spec.kind,
					label: job.spec.label,
					// Asked as it is listed, since what any machine takes up
					// changes as the work goes on.
					...(job.spec.carry?.anywhere?.() !== undefined
						? { again: true as const }
						: {}),
				})),
		list: () =>
			[...held].map(([id, job]) => ({
				id,
				spec: job.spec,
				state: job.finished ? "finished" : "running",
				startedAt: job.startedAt,
			})),
		stop(id) {
			const job = held.get(id);
			if (!job || job.finished) return;
			finish(id, { summary: "Stopped by the person before it finished." });
			job.controller.abort(jobStopReason("person"));
		},
		stopForAgent(id) {
			const job = held.get(id);
			if (!job) return "unknown";
			if (job.finished) return "finished";
			// Finished and let go before the abort, so the producer's own
			// finish, arriving once its work is down, is ignored.
			job.finished = true;
			held.delete(id);
			remember(id, {
				kind: job.spec.kind,
				label: job.spec.label,
				stopped: true,
			});
			// The work stops first, then whoever holds a lease on it hears it
			// end: a lease let go while the work ran would hand its place on.
			job.controller.abort(jobStopReason("agent"));
			end(id, job.spec, true);
			for (const listener of job.listeners.splice(0)) listener();
			changed();
			return "stopped";
		},
		endOf: (id) => past.get(id),
		delivered(isWaiting) {
			for (const [id, job] of held) {
				if (!job.finished || isWaiting(id)) continue;
				held.delete(id);
				for (const listener of job.listeners.splice(0)) listener();
			}
			changed();
		},
		close() {
			closed = true;
			for (const [id, job] of held) {
				job.controller.abort(jobStopReason("session"));
				// Stopped now, and its answer will be ignored, so this is its end.
				if (!job.finished) end(id, job.spec, true);
			}
			held.clear();
		},
	};
}
