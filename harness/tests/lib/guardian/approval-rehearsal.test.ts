/**
 * An approval gate in a session started as a rehearsal refuses its
 * call, holds nothing and says no want: a yes releases something,
 * which a rehearsal's want never does.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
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
} from "../../../lib/internal/session/rehearsal.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";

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

	it("holds nothing for a return and says no want, here or away", () => {
		const heard: WantEvent[] = [];
		const bus = createEventBus();
		onWants(bus, (want) => heard.push(want));
		sessionWants().bind(bus);

		approvalUnder(GUARD, "Send", () => "hi");
		goAway();
		const away = approvalUnder(GUARD, "Send", () => "hi");

		expect(away.kind === "held" ? away.reason : "").toBe(rehearsalGate("Send"));
		expect(heldCalls()).toEqual([]);
		expect(heard, "nothing marked, nothing unmarked").toEqual([]);
	});

	it("still goes ahead where its guard asks nobody", () => {
		setSessionMode(GUARD, "redirect");

		expect(approvalUnder(GUARD, "Send", () => "hi").kind).toBe("go");
	});
});
