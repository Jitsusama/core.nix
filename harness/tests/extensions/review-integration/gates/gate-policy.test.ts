/**
 * The review tools' gates under the guard policy.
 *
 * A reporting guard approves without opening a panel and leaves what
 * the panel would have shown in the transcript; a blocking one asks as
 * the gates always have. A gate named for no guard asks, so a caller
 * from before the policy keeps its behaviour. Where a blocking guard
 * has nobody to show a panel to, the order the gate reads that in is
 * what the README and the guide teach, so it is held here.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	confirmBatch,
	confirmWrite,
} from "../../../../extensions/review-integration/gate.ts";
import {
	declareGuard,
	restoreSessionModes,
	setSessionMode,
} from "../../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../../lib/guardian/report.ts";
import { goAway, resetAway } from "../../../../lib/internal/away/state.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../../lib/internal/session/no-screen.ts";

const GUARD = "review-say";
let reports: GuardReport[];
let panels: number;

function context(): ExtensionContext {
	return {
		hasUI: true,
		ui: {
			setStatus: () => {},
			custom: async () => {
				panels += 1;
				return undefined;
			},
		},
	} as unknown as ExtensionContext;
}

beforeEach(() => {
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "Replies on a change.",
		defaultMode: "redirect",
	});
	restoreSessionModes({});
	reports = [];
	panels = 0;
	setGuardReportSink((r) => reports.push(r));
});

afterEach(() => {
	setGuardReportSink(undefined);
	restoreSessionModes({});
	resetAway();
	forgetNoPerson();
	forgetNoScreen();
	vi.unstubAllEnvs();
});

/** A session with no screen to ask on, as a subagent's. */
const noScreen = { hasUI: false } as unknown as ExtensionContext;

/** One remark, as a batch carries it. */
const REMARK = [
	{ label: "T1", views: [{ key: "1", label: "Reply", content: () => [] }] },
];

describe("a review gate under the policy", () => {
	it("approves without a panel and reports what it would have shown", async () => {
		const decision = await confirmWrite(
			context(),
			"Reply",
			"Thanks, fixed.",
			GUARD,
		);

		expect(decision).toEqual({ approved: true });
		expect(panels).toBe(0);
		expect(reports).toMatchObject([{ guard: GUARD, kind: "shown" }]);
		expect(reports[0]?.body).toContain("Thanks, fixed.");
	});

	it("approves every item of a batch at once", async () => {
		const decision = await confirmBatch(
			context(),
			"Post 2 Things",
			[
				{
					label: "T1",
					views: [{ key: "1", label: "Reply", content: () => [] }],
				},
				{
					label: "T2",
					views: [{ key: "1", label: "Reply", content: () => [] }],
				},
			],
			GUARD,
		);

		expect(decision).toEqual({ proceed: true, accepted: [0, 1], rejected: [] });
		expect(panels).toBe(0);
	});

	it("asks once the guard blocks", async () => {
		setSessionMode(GUARD, "block");

		await confirmWrite(context(), "Reply", "Thanks, fixed.", GUARD);

		expect(panels).toBe(1);
		expect(reports).toEqual([]);
	});

	it("asks when no guard is named", async () => {
		await confirmWrite(context(), "Reply", "Thanks, fixed.");

		expect(panels).toBe(1);
	});
});

describe("a review gate whose guard blocks, with no panel to show", () => {
	beforeEach(() => {
		setSessionMode(GUARD, "block");
		resetAway();
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
		forgetNoPerson();
	});

	it("refuses an act and a remark alike where the session has no person, though it has no screen", async () => {
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const act = await confirmWrite(noScreen, "Mark Ready", "#1", GUARD);
		const remark = await confirmBatch(noScreen, "Post", REMARK, GUARD);

		expect(act).toEqual({
			approved: false,
			redirect: expect.stringContaining("there is no person here"),
		});
		expect(remark).toMatchObject({
			proceed: false,
			rejected: [0],
			redirect: expect.stringContaining("there is no person here"),
		});
	});

	it("keeps an act and a remark alike for the person's return while they are away, though it has no screen", async () => {
		goAway();

		const act = await confirmWrite(noScreen, "Mark Ready", "#1", GUARD);
		const remark = await confirmBatch(noScreen, "Post", REMARK, GUARD);

		expect(act).toEqual({
			approved: false,
			redirect: expect.stringContaining("Held as #1"),
		});
		expect(remark).toMatchObject({
			proceed: false,
			rejected: [0],
			redirect: expect.stringContaining("Held as #2"),
		});
	});

	it("otherwise lets one act go and refuses a remark where there is no screen", async () => {
		const act = await confirmWrite(noScreen, "Mark Ready", "#1", GUARD);
		const remark = await confirmBatch(noScreen, "Post", REMARK, GUARD);

		expect(act).toEqual({ approved: true });
		expect(remark).toMatchObject({
			proceed: false,
			rejected: [0],
			redirect: expect.stringContaining("no one is at this session"),
		});
		expect(reports).toEqual([]);
	});

	// Its person reads it from a window that is not pi's: the act they
	// would have been shown is reported, and the remark's refusal says
	// the session could not ask, not that nobody is there.
	it("reports the act it lets go, and says it can't ask of a remark, in a session bound with no screen of pi's", async () => {
		boundWithNoScreen();

		const act = await confirmWrite(noScreen, "Mark Ready", "#1", GUARD);
		const remark = await confirmBatch(noScreen, "Post", REMARK, GUARD);

		expect(act).toEqual({ approved: true });
		expect(reports).toMatchObject([
			{ guard: GUARD, kind: "shown", title: "Mark Ready" },
		]);
		expect(reports[0]?.body).toContain("#1");
		expect(remark).toMatchObject({
			proceed: false,
			rejected: [0],
			redirect: expect.stringContaining(
				"this session has no screen of pi's to ask it on",
			),
		});
	});
});
