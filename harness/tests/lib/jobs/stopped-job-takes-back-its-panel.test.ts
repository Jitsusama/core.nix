/**
 * A job stopped takes back the panel its work asked the person on.
 *
 * On 17 December a script asked for a yes to a write through a
 * guard at 16:39:42Z, moved to the background as a job a minute
 * later and was stopped by its session at 17:13:26Z. The row its
 * panel raised stood on the person's list until 17:15:55Z, when the
 * process ended: a yes given in those 149 seconds went to a call no
 * longer there. The work runs under the signal its job's stop fires,
 * and a guard's panel follows that signal.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	standingAsks,
} from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { sessionWants, waitedOn } from "../../../lib/internal/session/wants.ts";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { announceJobHost, jobStopReason } from "../../../lib/jobs/index.ts";
import { until } from "../../support/until.ts";

const GUARD = "t-job-panel";
const TITLE = "Send message to #ops";

/** The conversation calling: one per test process, as each pi has its own. */
const SESSION = `test-${process.pid}`;

/** How long a stop gets to reach the work. */
const WITHIN_MS = 2_000;

const disposers: (() => void)[] = [];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	setGuardReportSink(() => {});
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
});

afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/** Whether the session's presence says it waits on a yes. */
const rowStands = (): boolean => sessionWants().stands?.("approval") === true;

/**
 * A script whose one call asks the person a yes under a guard, as a
 * write through a gateway does, handed off as a job after `afterMs`.
 * Answers once it is a job, with the job's stop, the call's own and
 * what the guard told the script's call.
 */
async function scriptAsking(afterMs = 10) {
	const bus = createEventBus();
	const jobs: AbortController[] = [];
	disposers.push(
		announceJobHost(bus, {
			start() {
				const controller = new AbortController();
				jobs.push(controller);
				return {
					id: `j${jobs.length}`,
					signal: controller.signal,
					finish: () => {},
					onDelivered: () => {},
					withdraw: () => false,
				};
			},
		}),
	);
	const call = new AbortController();
	const told: unknown[] = [];
	disposers.push(() => {
		call.abort();
		for (const job of jobs) job.abort(jobStopReason("agent"));
	});
	await runOrHandOff({
		kind: "codemode",
		label: "a script",
		noun: "background script",
		stopping: (jobId) => `Stop it with ${jobId}.`,
		filePrefix: "pi-test",
		session: SESSION,
		nested: false,
		signal: call.signal,
		onUpdate: undefined,
		bus,
		afterMs,
		run: async (): Promise<AgentToolResult<undefined>> => {
			const approval = approvalUnder(GUARD, TITLE, () => "hi");
			if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
			told.push(
				await approval.asked((closer) => {
					closer.shown?.();
					const shown = new Promise<null>((resolve) => {
						closer.signal.addEventListener("abort", () => resolve(null));
					});
					return waitedOn("approval", TITLE, shown, sessionWants(), 0);
				}),
			);
			return { content: [{ type: "text", text: "done" }], details: undefined };
		},
	});
	return { jobs, call, told };
}

describe("a script that asked the person a yes and moved to the background", () => {
	it("keeps its panel and its row through the call's own Escape", async () => {
		const { jobs, call } = await scriptAsking();
		expect(jobs, "it moved to a job").toHaveLength(1);

		await until("the panel's row to stand", rowStands, WITHIN_MS);

		call.abort();

		expect(rowStands(), "the job still asks").toBe(true);
		expect(standingAsks()).toEqual([{ title: TITLE, guard: GUARD }]);
	});

	it("loses both the second its job is stopped", async () => {
		const { jobs, told } = await scriptAsking();
		await until("the panel's row to stand", rowStands, WITHIN_MS);

		jobs[0]?.abort(jobStopReason("agent"));

		expect(standingAsks(), "the panel is taken back at the stop").toEqual([]);
		await until("the row to leave", () => !rowStands(), WITHIN_MS);
		await until("the call to be refused", () => told.length > 0, WITHIN_MS);
		expect(told[0]).toEqual({
			takenBack: expect.stringContaining(
				"the call was stopped while its panel stood",
			),
		});
	});
});
