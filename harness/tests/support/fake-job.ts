/**
 * Jobs as a job host hands them out, for cases that start background
 * work with no job-workflow loaded: each records what it is told, and
 * every one a case made is stopped when the case ends, as a session's
 * end stops it, so no watch polls on into the next case.
 */

import { afterEach } from "vitest";
import {
	type Job,
	type JobOutcome,
	jobStopReason,
} from "../../lib/jobs/index.ts";

/** A job, what it was finished with, and what stops it. */
export interface FakeJob {
	readonly job: Job;
	readonly outcomes: JobOutcome[];
	readonly controller: AbortController;
}

/** What one test file makes its jobs with, and undoes after each case. */
export interface FakeJobs {
	/** A job named `id`, recording what it says. */
	fakeJob(id: string): FakeJob;
	/** What to undo once the case ends, after its jobs are stopped. */
	readonly disposers: (() => void)[];
}

/**
 * The fake jobs of the test file that calls this, at its top level:
 * it lays the file's own `afterEach`.
 */
export function fakeJobs(): FakeJobs {
	const controllers: AbortController[] = [];
	const disposers: (() => void)[] = [];
	afterEach(() => {
		for (const controller of controllers.splice(0))
			controller.abort(jobStopReason("session"));
		for (const dispose of disposers.splice(0)) dispose();
	});
	return {
		fakeJob(id) {
			const controller = new AbortController();
			controllers.push(controller);
			const outcomes: JobOutcome[] = [];
			const job: Job = {
				id,
				signal: controller.signal,
				finish: (outcome) => outcomes.push(outcome),
				onDelivered: () => {},
				withdraw: () => false,
			};
			return { job, outcomes, controller };
		},
		disposers,
	};
}
