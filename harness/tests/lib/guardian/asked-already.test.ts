/**
 * One act, one ask: the same act asked again while its first asking
 * stands is refused, and the person is asked nothing new.
 *
 * A script's call met an approval panel and the script moved to the
 * background as a job. Its session took the job for hung, stopped it
 * and made the same call again, which asked the person a second time
 * for the one thing. A session that makes the call again without the
 * stop would have two panels up for one act, and one yes could not
 * say which call it ran.
 *
 * So the act is summed as a hold sums it, by its guard, title and
 * body, and a second asking of it in the session is refused at once,
 * in words that name where the first stands. Nothing is shared: the
 * yes runs the act once, in the call that asked first.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { withCallSignal } from "../../../lib/core/exec/call-signal.ts";
import { approvalUnder, askedUnguarded } from "../../../lib/guardian/apply.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import {
	type Asked,
	resetUnanswered,
	standingAsks,
	takeBackStanding,
} from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import {
	onWants,
	sessionWants,
	type WantEvent,
	waitedOn,
} from "../../../lib/internal/session/wants.ts";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { announceJobHost, jobStopReason } from "../../../lib/jobs/index.ts";
import { until } from "../../support/until.ts";
import { declareApproval } from "./declared-approval.ts";

const GUARD = "t-asked-already";
const OTHER_GUARD = "t-asked-already-other";
const TITLE = "Send message to #ops";
const BODY = "the pumps are back";

/** The conversation calling: one per test process, as each pi has its own. */
const SESSION = `test-${process.pid}`;

/** How long a panel's row or a stop gets to be seen. */
const WITHIN_MS = 2_000;

/** What the guards reported, newest last. */
let reports: GuardReport[];

/** What the session's wants said on their bus, newest last. */
let heard: WantEvent[];

const disposers: (() => void)[] = [];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	reports = [];
	setGuardReportSink((report) => reports.push(report));
	declareApproval(GUARD);
	declareApproval(OTHER_GUARD);
	heard = [];
	const bus = createEventBus();
	disposers.push(onWants(bus, (want) => heard.push(want)));
	const wants = sessionWants();
	wants.bind(bus);
	disposers.push(() => wants.unbind(bus));
});

afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/** One asking: whether its panel was shown, a pick of it and what it came to. */
interface Asking {
	shown: boolean;
	/** Answer it as a key in its window does. */
	pick: (answer: string) => void;
	answer: Promise<Asked<string | null>>;
}

/**
 * Asks a yes for the act under its guard, with a panel that raises the
 * session's approval want at once, as a panel nobody is at does. A
 * panel still up as its test ends is rejected, so no row outlives it.
 */
function asked(act: { guard?: string; title?: string; body?: string } = {}) {
	const title = act.title ?? TITLE;
	const approval = approvalUnder(
		act.guard ?? GUARD,
		title,
		() => act.body ?? BODY,
	);
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	const made: Asking = {
		shown: false,
		pick: () => {},
		answer: Promise.resolve({ answer: null }),
	};
	made.answer = approval.asked((closer) => {
		made.shown = true;
		closer.shown?.();
		const shown = new Promise<string | null>((resolve) => {
			made.pick = resolve;
			closer.signal.addEventListener("abort", () => resolve(null));
		});
		return waitedOn("approval", title, shown, sessionWants(), 0);
	});
	disposers.push(() => made.pick("reject"));
	return made;
}

/** Whether the session's presence says it waits on a yes. */
const rowStands = (): boolean => sessionWants().stands?.("approval") === true;

/** Once the panel's want is raised, which a panel does a tick after it opens. */
const rowUp = () => until("the panel's row to stand", rowStands, WITHIN_MS);

/** What a refused asking told its call, or a failure saying it was asked. */
async function refusal(asking: Asking): Promise<string> {
	const came = await asking.answer;
	if (!("takenBack" in came)) throw new Error("it was asked, not refused");
	return came.takenBack;
}

/**
 * A script whose one call asks the person a yes for the act, handed
 * off as a job at once. Answers once it is a job, with the job's stop
 * and what the guard told the script's call. A script that asks
 * `twice` makes the same call again as a job, its first still up.
 */
async function scriptAsking(twice = false) {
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
	disposers.push(() => {
		for (const job of jobs) job.abort(jobStopReason("agent"));
	});
	const told: unknown[] = [];
	let first: Asking | undefined;
	await runOrHandOff({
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
		afterMs: 10,
		run: async (): Promise<AgentToolResult<undefined>> => {
			first = asked();
			if (twice) {
				await until("the script to be a job", () => jobs.length > 0);
				told.push(await asked().answer);
			}
			told.push(await first.answer);
			return { content: [{ type: "text", text: "done" }], details: undefined };
		},
	});
	if (!first) throw new Error("the script asked nothing");
	return { jobs, told, first };
}

describe("the same act asked again while its first asking stands", () => {
	it("shows no second panel and raises nothing new", async () => {
		const first = asked();
		await rowUp();
		const said = heard.length;

		const second = asked();
		await refusal(second);

		expect(second.shown, "no second panel").toBe(false);
		expect(heard, "the session's wants said nothing new").toHaveLength(said);
		expect(standingAsks(), "one asking stands").toEqual([
			{ title: TITLE, guard: GUARD, since: expect.any(Number) },
		]);
		expect(first.shown, "the first panel stands").toBe(true);
	});

	it("is refused at once, saying the first asking still stands and to wait for it", async () => {
		asked();
		await rowUp();

		const told = await refusal(asked());

		expect(told).toBe(
			`Not asked again (${TITLE}): the ${GUARD} guard's first asking of this same act still stands unanswered, under a call of this session that has not answered yet, so the person was asked nothing new and nothing was sent. Their yes runs the act once, in the call that asked first. Wait for that call's answer, or take its asking back with the away tool (withdraw: ${TITLE}) where the act is no longer wanted, and make the call again only then.`,
		);
	});

	it("names the job its first asking stands under, to wait for or to stop", async () => {
		await scriptAsking();
		await rowUp();

		const told = await refusal(asked());

		expect(told).toBe(
			`Not asked again (${TITLE}): the ${GUARD} guard's first asking of this same act still stands unanswered, under background script j1, so the person was asked nothing new and nothing was sent. Their yes runs the act once, in j1. Wait for j1's result, which arrives as a message of its own, or stop j1 with the jobs tool where the act is no longer wanted, and make the call again only then.`,
		);
	});

	it("is told it asked already where the job that asks makes the call again", async () => {
		const { told } = await scriptAsking(true);
		await until(
			"the script's second call to be refused",
			() => told.length > 0,
		);

		expect(told).toEqual([
			{
				takenBack: `Not asked again (${TITLE}): the ${GUARD} guard's first asking of this same act still stands unanswered, asked earlier by this same background script j1, so the person was asked nothing new and nothing was sent. Their yes runs the act once, in the asking made first. This second asking ran nothing: where the act is wanted twice, make the second once the first has answered.`,
			},
		]);
	});

	it("is told it asked already where one call asks twice before it is a job", async () => {
		let second: Asking | undefined;
		void withCallSignal(
			new AbortController().signal,
			async () => {
				asked();
				await rowUp();
				second = asked();
			},
			{ standing: [] },
		);
		await until("the second asking", () => second !== undefined, WITHIN_MS);
		if (!second) throw new Error("the call never asked again");

		expect(await refusal(second)).toBe(
			`Not asked again (${TITLE}): the ${GUARD} guard's first asking of this same act still stands unanswered, asked earlier in this same call, so the person was asked nothing new and nothing was sent. Their yes runs the act once, in the asking made first. This second asking ran nothing: where the act is wanted twice, make the second once the first has answered.`,
		);
	});

	it("is counted as a refusal of its guard's, drawn nowhere", async () => {
		asked();
		await rowUp();
		reports.length = 0;

		const told = await refusal(asked());

		expect(reports).toEqual([
			{ guard: GUARD, kind: "refused", title: TITLE, body: told },
		]);
	});

	it("shares no answer: one yes runs the act once, in the call that asked first", async () => {
		const first = asked();
		await rowUp();
		const second = asked();
		await refusal(second);

		first.pick("approve");

		expect(await first.answer).toEqual({ answer: "approve" });
		expect(await second.answer, "the second stays refused").toEqual({
			takenBack: expect.stringContaining("Not asked again"),
		});
	});

	it("is asked anew once the first has been answered", async () => {
		const first = asked();
		await rowUp();
		first.pick("approve");
		await first.answer;

		const again = asked();
		await until("the panel to be shown", () => again.shown, WITHIN_MS);

		expect(standingAsks(), "the one asking is the new one").toHaveLength(1);
	});

	it("is asked anew once its session has taken the first back", async () => {
		const first = asked();
		await rowUp();

		takeBackStanding(TITLE);

		expect(await refusal(first)).toContain("this session took it back");
		const again = asked();
		await until("the panel to be shown", () => again.shown, WITHIN_MS);
		expect(standingAsks(), "the one asking is the new one").toHaveLength(1);
	});

	it("is asked anew once the first's panel has thrown", async () => {
		const approval = approvalUnder(GUARD, TITLE, () => BODY);
		if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
		const threw = approval.asked(() => Promise.reject(new Error("no screen")));
		await expect(threw).rejects.toThrow("no screen");

		const again = asked();
		await until("the panel to be shown", () => again.shown, WITHIN_MS);

		expect(standingAsks(), "the one asking is the new one").toHaveLength(1);
	});
});

describe("an act a byte apart from the one that stands", () => {
	it.each([
		["another body", { body: `${BODY}.` }],
		["another title", { title: `${TITLE} ` }],
		["another guard", { guard: OTHER_GUARD }],
	])("is another act and is asked: %s", async (_what, act) => {
		asked();
		await rowUp();

		const other = asked(act);
		await until("the second panel to be shown", () => other.shown, WITHIN_MS);

		expect(standingAsks()).toHaveLength(2);
	});

	it("is asked where its gate hands over no body, since a title tells no act from another", async () => {
		const show = (closer: { signal: AbortSignal }) =>
			new Promise<null>((resolve) => {
				closer.signal.addEventListener("abort", () => resolve(null));
			});
		const bare = () => {
			const approval = approvalUnder(GUARD, TITLE);
			if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
			return approval.asked;
		};
		void bare()(show);

		let shown = false;
		void bare()((closer) => {
			shown = true;
			return show(closer);
		});

		expect(shown, "a gate with no body asks each time").toBe(true);
		takeBackStanding(TITLE);
		takeBackStanding(TITLE);
	});

	it("is asked where its gate names no guard, which sums no act", async () => {
		const show = (closer: { signal: AbortSignal }) =>
			new Promise<null>((resolve) => {
				closer.signal.addEventListener("abort", () => resolve(null));
			});
		void askedUnguarded(TITLE)(show);

		let shown = false;
		void askedUnguarded(TITLE)((closer) => {
			shown = true;
			return show(closer);
		});

		expect(shown, "a gate with no guard asks each time").toBe(true);
	});
});

describe("a job stopped with its asking standing", () => {
	it("takes its asking down, so the same act made again is asked", async () => {
		const { jobs, told } = await scriptAsking();
		await rowUp();

		jobs[0]?.abort(jobStopReason("agent"));

		expect(standingAsks(), "the asking came down with its job").toEqual([]);
		await until("the row to leave", () => !rowStands(), WITHIN_MS);
		await until("the script's call to be refused", () => told.length > 0);
		const again = asked();
		await until("the panel to be shown", () => again.shown, WITHIN_MS);
		expect(standingAsks(), "and the one asking is the new one").toHaveLength(1);
	});

	it("takes it down where the call was stopped with no job yet", async () => {
		const call = new AbortController();
		let first: Asking | undefined;
		void withCallSignal(call.signal, async () => {
			first = asked();
			await first.answer;
		});
		await rowUp();

		call.abort();

		expect(standingAsks()).toEqual([]);
		const again = asked();
		await until("the panel to be shown", () => again.shown, WITHIN_MS);
		expect(standingAsks(), "the one asking is the new one").toHaveLength(1);
	});
});
