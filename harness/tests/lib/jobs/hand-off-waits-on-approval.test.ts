/**
 * A job whose call stands at an approval panel says so, in words.
 *
 * A script's call met an approval panel and the script moved to the
 * background as a job, which said only that it was still running. Its
 * session took it for hung, stopped it and made the call again, and
 * the person was asked twice for one thing. The job's state now reads
 * what it waits on for as long as the panel stands: in the line that
 * says it moved, and wherever its state is asked after.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder, askedUnguarded } from "../../../lib/guardian/apply.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	type AskInTime,
	resetUnanswered,
} from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { announceJobHost, type JobSpec } from "../../../lib/jobs/index.ts";
import { until } from "../../support/until.ts";
import { declareApproval } from "../guardian/declared-approval.ts";

const GUARD = "t-waits-on-approval";
const OTHER_GUARD = "t-waits-on-approval-other";

/** The conversation calling: one per test process, as each pi has its own. */
const SESSION = `test-${process.pid}`;

const disposers: (() => void)[] = [];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	setGuardReportSink(() => {});
	declareApproval(GUARD);
	declareApproval(OTHER_GUARD);
});

afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/** A guard's asker for `title`, or a failure where it would not ask. */
function under(guard: string, title: string): AskInTime {
	const approval = approvalUnder(guard, title, () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	return approval.asked;
}

/**
 * A script handed off as a job after `afterMs`, whose work asks the
 * person a yes through each of `askers` at once, each panel standing
 * until the test picks it, and runs on until the test ends. Answers
 * once it is a job, with what the call said as it moved, its job's
 * spec and the panels' picks.
 */
async function scriptAsking(askers: readonly AskInTime[], afterMs = 10) {
	const bus = createEventBus();
	const specs: JobSpec[] = [];
	disposers.push(
		announceJobHost(bus, {
			start(spec) {
				specs.push(spec);
				return {
					id: `j${specs.length}`,
					signal: new AbortController().signal,
					finish: () => {},
					onDelivered: () => {},
					withdraw: () => false,
				};
			},
		}),
	);
	const picks: ((answer: string) => void)[] = [];
	let end: () => void = () => {};
	const ended = new Promise<void>((resolve) => {
		end = resolve;
	});
	disposers.push(() => {
		for (const pick of picks) pick("reject");
		end();
	});
	const answer = await runOrHandOff({
		kind: "codemode",
		label: "a script",
		noun: "background script",
		stopping: (jobId) => `Stop it with ${jobId}.`,
		filePrefix: "pi-test",
		session: SESSION,
		nested: false,
		signal: undefined,
		onUpdate: undefined,
		bus,
		afterMs,
		run: async (): Promise<AgentToolResult<undefined>> => {
			await Promise.all([
				ended,
				...askers.map((asked) =>
					asked(
						() =>
							new Promise<string>((resolve) => {
								picks.push(resolve);
							}),
					),
				),
			]);
			return { content: [{ type: "text", text: "done" }], details: undefined };
		},
	});
	const [said] = answer.content;
	return {
		handOff: said?.type === "text" ? said.text : "",
		spec: () => specs[0],
		picks,
	};
}

describe("a script moved to the background with its call at an approval panel", () => {
	it("says in the line that it moved what it waits on, and that it is not hung", async () => {
		const job = await scriptAsking([under(GUARD, "Send message to #ops")]);

		const lines = job.handOff.split("\n");

		expect(lines[0]).toBe(
			"Still running after 0 seconds, so it now runs as background script j1. Its result will arrive as a message of its own when it ends.",
		);
		expect(lines[1]).toBe(
			`It waits on the person's approval of ${GUARD}, and goes on once they answer: it is not hung. Do not stop it to make its call again; stop it only where what it asks is no longer wanted.`,
		);
	});

	it("says so as its job's state for as long as the panel stands", async () => {
		const job = await scriptAsking([under(GUARD, "Send message to #ops")]);

		const standing = job.spec()?.waitsOn?.();
		job.picks[0]?.("approve");
		await until(
			"the answered panel to leave",
			() => job.spec()?.waitsOn?.() === undefined,
		);

		expect(standing).toBe(`waits on the person's approval of ${GUARD}`);
	});

	it("names each guard whose panel stands, once", async () => {
		const job = await scriptAsking([
			under(GUARD, "Send message to #ops"),
			under(OTHER_GUARD, "Send message to #dev"),
			under(GUARD, "Send message to #help"),
		]);

		expect(job.spec()?.waitsOn?.()).toBe(
			`waits on the person's approval of ${GUARD} and ${OTHER_GUARD}`,
		);
	});

	it("names a gate with no guard by what it asks a yes for", async () => {
		const job = await scriptAsking([askedUnguarded("Merge the change")]);

		expect(job.spec()?.waitsOn?.()).toBe(
			`waits on the person's approval of "Merge the change"`,
		);
	});

	it("says nothing of a panel its work has yet to reach", async () => {
		const job = await scriptAsking([]);

		expect(job.handOff).not.toContain("waits on");
		expect(job.spec()?.waitsOn?.()).toBeUndefined();
	});
});

describe("a call that asks outside any call that may move", () => {
	it("is no job's wait", async () => {
		const job = await scriptAsking([]);
		let pick: (answer: string) => void = () => {};
		disposers.push(() => pick("reject"));

		void under(
			GUARD,
			"Send message to #ops",
		)(
			() =>
				new Promise<string>((resolve) => {
					pick = resolve;
				}),
		);

		expect(job.spec()?.waitsOn?.()).toBeUndefined();
	});
});
