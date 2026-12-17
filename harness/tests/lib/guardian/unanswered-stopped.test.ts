/**
 * A guard's panel is taken back in the second the call that asked is
 * stopped, and its session can take one back itself.
 *
 * On 17 December a script asked for a yes to a write through a
 * guard, moved to the background as a job and was stopped by its
 * session 34 minutes later. Its panel stood on, and its row on the
 * person's list with it, until the process ended 149 seconds after
 * the stop: nothing that stops a call told the panel. The session
 * asked the away tool to take it back twice, by a number and by a
 * name, and was told nothing was held, since a panel standing was
 * neither a held call nor a held act.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { withCallSignal } from "../../../lib/core/exec/call-signal.ts";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	standingAsks,
	takeBackStanding,
} from "../../../lib/guardian/unanswered.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { sessionWants, waitedOn } from "../../../lib/internal/session/wants.ts";
import type { PromptCloser } from "../../../lib/ui/types.ts";
import { until } from "../../support/until.ts";
import { declareApproval } from "./declared-approval.ts";

const GUARD = "t-stopped";
/** When a panel was asked: the clock's own, so any time at all. */
const ASKED_AT = expect.any(Number);

/** What the guard reported, newest last. */
let reports: GuardReport[];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	reports = [];
	setGuardReportSink((report) => reports.push(report));
	declareApproval(GUARD);
});

afterEach(() => {
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/** A panel asked under the guard, standing as a want until it comes down. */
interface Panel {
	closer?: PromptCloser;
	/** Answer it as a key in its window does. */
	pick: (answer: string) => void;
	answer: Promise<unknown>;
}

/**
 * Asks under the guard for `title` with a panel that raises the
 * session's approval want at once, as a panel nobody is at does, and
 * comes down by its closer or by a pick.
 */
function asked(title = "Send message to #ops"): Panel {
	const approval = approvalUnder(GUARD, title, () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	const made: Panel = { pick: () => {}, answer: Promise.resolve() };
	made.answer = approval.asked((closer) => {
		made.closer = closer;
		closer.shown?.();
		const shown = new Promise<string | null>((resolve) => {
			made.pick = resolve;
			closer.signal.addEventListener("abort", () => resolve(null));
		});
		return waitedOn("approval", title, shown, sessionWants(), 0);
	});
	return made;
}

/**
 * A panel asked inside a call that runs until the panel has answered,
 * as a script waits on the write it made.
 */
function askedIn(signal: AbortSignal): Panel {
	let panel: Panel | undefined;
	void withCallSignal(signal, async () => {
		panel = asked();
		await panel.answer;
	});
	if (!panel) throw new Error("the call asked nothing");
	return panel;
}

/** Whether the session's presence says it waits on a yes. */
const rowStands = (): boolean => sessionWants().stands?.("approval") === true;

/** Once the panel's want is raised, which a panel does a tick after it opens. */
const rowUp = () => until("the panel's row to stand", rowStands, 2_000);

describe("a guard's panel whose call is stopped", () => {
	it("comes down in that second, and its row with it", async () => {
		const call = new AbortController();
		const panel = askedIn(call.signal);
		await rowUp();

		call.abort();

		expect(panel.closer?.signal.aborted, "the panel is told").toBe(true);
		expect(await panel.answer).toEqual({
			takenBack: expect.stringContaining(
				"the call was stopped while its panel stood",
			),
		});
		expect(rowStands(), "the row left with the call").toBe(false);
		expect(standingAsks()).toEqual([]);
	});

	it("writes one entry that says how long it stood and that a stop took it", async () => {
		const call = new AbortController();
		const panel = askedIn(call.signal);
		await rowUp();

		call.abort();
		await panel.answer;

		expect(reports).toHaveLength(1);
		expect(reports[0]).toMatchObject({
			guard: GUARD,
			kind: "unanswered",
			answered: { road: "stop", waitedMs: expect.any(Number) },
		});
		expect(panel.closer?.guard, "the panel's entry is filed under it").toBe(
			GUARD,
		);
	});

	it("is refused in words that send nobody to wait for the person", async () => {
		const call = new AbortController();
		const panel = askedIn(call.signal);
		call.abort();

		const { takenBack } = (await panel.answer) as { takenBack: string };

		expect(takenBack).toContain("Not done (Send message to #ops)");
		expect(takenBack).toContain(
			"If it is still wanted, make the call again and they will be asked.",
		);
		expect(takenBack).not.toContain("until the person shows they are here");
	});

	it("is reported by its guard as unanswered, its call stopped", async () => {
		const call = new AbortController();
		const panel = askedIn(call.signal);
		call.abort();
		await panel.answer;

		expect(reports.at(-1)).toMatchObject({
			guard: GUARD,
			kind: "unanswered",
			title: "Send message to #ops, its call stopped",
		});
	});

	it("shows no panel for a call stopped before it asked", async () => {
		const call = new AbortController();
		call.abort();

		const panel = askedIn(call.signal);

		expect(panel.closer, "no panel was shown").toBeUndefined();
		expect(await panel.answer).toEqual({
			takenBack: expect.stringContaining("the call was stopped"),
		});
		expect(rowStands(), "a row was raised for a stopped call").toBe(false);
	});

	it("takes an answer that came before the stop, and follows no later one", async () => {
		const call = new AbortController();
		const panel = askedIn(call.signal);

		panel.pick("approve");
		expect(await panel.answer).toEqual({ answer: "approve" });
		call.abort();

		expect(panel.closer?.signal.aborted, "a panel answered is left").toBe(
			false,
		);
	});

	it("comes down once its call has ended, as a script ended at its limit leaves it", async () => {
		let panel: Panel | undefined;
		await withCallSignal(new AbortController().signal, async () => {
			panel = asked();
			await rowUp();
		});

		expect(panel?.closer?.signal.aborted, "the panel is told").toBe(true);
		expect(await panel?.answer).toEqual({
			takenBack: expect.stringContaining("the call was stopped"),
		});
		expect(rowStands(), "the row outlived its call").toBe(false);
	});

	it("stands through the stop of a call that is not its own", async () => {
		const other = new AbortController();
		const panel = asked();
		await rowUp();

		other.abort();

		expect(
			panel.closer?.signal.aborted,
			"another call's stop took the panel down",
		).toBe(false);
		expect(rowStands(), "the row still asks").toBe(true);
		panel.pick("approve");
		expect(await panel.answer).toEqual({ answer: "approve" });
	});
});

describe("a guard's panel its session takes back", () => {
	it("is named while it stands, in the order asked, and no longer once answered", async () => {
		const first = asked("Send message to #ops");
		const second = asked("Send mail to a@example.test");

		expect(standingAsks()).toEqual([
			{ title: "Send message to #ops", guard: GUARD, since: ASKED_AT },
			{ title: "Send mail to a@example.test", guard: GUARD, since: ASKED_AT },
		]);

		first.pick("approve");
		await first.answer;
		expect(standingAsks()).toEqual([
			{ title: "Send mail to a@example.test", guard: GUARD, since: ASKED_AT },
		]);
		second.pick("reject");
		await second.answer;
	});

	it("comes down by its title, the case of its letters aside, and its row with it", async () => {
		const panel = asked();
		await rowUp();

		const taken = takeBackStanding("send message to #OPS");

		expect(taken).toEqual({
			title: "Send message to #ops",
			guard: GUARD,
			since: ASKED_AT,
		});
		expect(await panel.answer).toEqual({
			takenBack: expect.stringContaining(
				"this session took it back while its panel stood",
			),
		});
		expect(rowStands(), "the row still asks").toBe(false);
		expect(standingAsks()).toEqual([]);
	});

	it("comes down by its place among those standing, from 1", async () => {
		const first = asked("Send message to #ops");
		const second = asked("Send mail to a@example.test");

		expect(takeBackStanding(2)?.title).toBe("Send mail to a@example.test");

		expect(await second.answer).toHaveProperty("takenBack");
		expect(first.closer?.signal.aborted, "the other still stands").toBe(false);
		expect(standingAsks()).toEqual([
			{ title: "Send message to #ops", guard: GUARD, since: ASKED_AT },
		]);
		first.pick("approve");
		await first.answer;
	});

	it("takes nothing by a title or a place nothing stands at", async () => {
		const panel = asked();

		expect(takeBackStanding("Send mail")).toBeUndefined();
		expect(takeBackStanding(2)).toBeUndefined();
		expect(takeBackStanding(0)).toBeUndefined();

		expect(panel.closer?.signal.aborted, "a miss took the panel down").toBe(
			false,
		);
		panel.pick("approve");
		await panel.answer;
	});

	it("is reported by its guard as taken back by its session", async () => {
		const panel = asked();
		takeBackStanding(1);
		await panel.answer;

		expect(reports.at(-1)).toMatchObject({
			kind: "unanswered",
			title: "Send message to #ops, taken back by its session",
		});
	});
});
