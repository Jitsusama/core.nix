/**
 * An approval gate in a session started as a rehearsal refuses its
 * call and holds nothing: a yes releases something, which a
 * rehearsal's want never does.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import {
	declareGuard,
	restoreSessionModes,
	setConfiguredModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	goAway,
	heldCalls,
	resetAway,
} from "../../../lib/internal/away/state.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	rehearsalGate,
	rehearsalLiftedAs,
} from "../../../lib/internal/session/rehearsal.ts";
import { forgetWants } from "../../../lib/internal/session/wants.ts";

const GUARD = "t-send-rehearsed";

beforeEach(async () => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	restoreSessionModes({});
	setConfiguredModes({});
	resetAway();
	forgetWants();
	setGuardReportSink(() => undefined);
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
	forgetRehearsal();
	await learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
});

afterEach(() => {
	forgetRehearsal();
	forgetWants();
	resetAway();
	vi.unstubAllEnvs();
});

describe("an approval gate in a session started as a rehearsal", () => {
	it("refuses instead of asking, in a rehearsal's own sentence", () => {
		const approval = approvalUnder(GUARD, "Send", () => "hi");

		expect(approval).toEqual({
			kind: "held",
			reason: rehearsalGate("Send"),
			nobody: true,
		});
	});

	it("holds nothing for a return, here or away", () => {
		approvalUnder(GUARD, "Send", () => "hi");
		goAway();
		const away = approvalUnder(GUARD, "Send", () => "hi");

		expect(away.kind === "held" ? away.reason : "").toBe(rehearsalGate("Send"));
		expect(heldCalls()).toEqual([]);
	});

	// A line the person typed in its window: the gate asks them, as
	// any session's does.
	it("asks as any session's gate does once the word is lifted", () => {
		rehearsalLiftedAs(true);

		const approval = approvalUnder(GUARD, "Send", () => "hi");

		expect(approval.kind, "refused no longer").toBe("ask");
	});

	it("still goes ahead where its guard asks nobody", () => {
		setSessionMode(GUARD, "redirect");

		expect(approvalUnder(GUARD, "Send", () => "hi").kind).toBe("go");
	});
});
