/**
 * The away tool's `withdraw` takes back an approval panel standing in
 * its session, by its title or by its place among those standing.
 *
 * On 17 December a session whose stopped script had left a guard's
 * panel standing asked for it back by a number and then by a name.
 * It was told «No held call goes by #1. Nothing is held.» and that
 * nothing it held for the person's word went by the name, while the
 * panel's row stood on the person's list: a panel standing was
 * neither a call held for an absence nor an act held for their word,
 * and the door read only those two.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { takeBackAsked } from "../../../extensions/away-workflow/take-back.ts";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { declareGuard } from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	resetUnanswered,
	standingAsks,
} from "../../../lib/guardian/unanswered.ts";
import { forgetWanted } from "../../../lib/guardian/wanted.ts";
import { hold, resetAway, snapshot } from "../../../lib/internal/away/state.ts";
import { sessionWants, waitedOn } from "../../../lib/internal/session/wants.ts";
import { until } from "../../support/until.ts";

const GUARD = "t-panel-back";
const SEND = "Send message to #ops";
const MAIL = "Send mail to a@example.test";

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-panel" },
} as unknown as ExtensionContext;

/** The panels a case left standing, answered once it ends. */
const open: (() => void)[] = [];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	setGuardReportSink(() => {});
	declareGuard({
		name: GUARD,
		class: "approval",
		description: "",
		defaultMode: "block",
	});
	forgetWanted(SESSION);
	resetAway();
});

afterEach(() => {
	for (const answer of open.splice(0)) answer();
	vi.unstubAllEnvs();
	setGuardReportSink(undefined);
	resetUnanswered();
	resetAway();
});

/**
 * A guard's panel asking a yes for `title`, standing as the session's
 * approval want until it comes down, and what its call is answered.
 */
function panelFor(title: string): Promise<unknown> {
	const approval = approvalUnder(GUARD, title, () => "hi");
	if (approval.kind !== "ask") throw new Error(`it ${approval.kind}, not ask`);
	return approval.asked((closer) => {
		closer.shown?.();
		const shown = new Promise<string | null>((resolve) => {
			open.push(() => resolve("approve"));
			closer.signal.addEventListener("abort", () => resolve(null));
		});
		return waitedOn("approval", title, shown, sessionWants(), 0);
	});
}

/** The model calling the away tool with `params`, and what it is told. */
const calls = (params: Record<string, unknown>) =>
	takeBackAsked(params, SESSION);

/** Whether the session's presence says it waits on a yes. */
const rowStands = (): boolean => sessionWants().stands?.("approval") === true;

/** Once the panel's want is raised, which a panel does a tick after it opens. */
const rowUp = () => until("the panel's row to stand", rowStands, 2_000);

describe("the away tool's withdraw, with an approval panel standing in its session", () => {
	it("takes the panel back by its title, and says its row is gone and its call refused", async () => {
		const answered = panelFor(SEND);
		await rowUp();

		const said = calls({ withdraw: SEND });

		expect(said).toBe(
			`Took back the panel that asked the user (${SEND}): it is down and its row leaves their list, so nothing asks them for it. The call that asked was refused and not made. If it is wanted again, make the call again and they are asked anew.`,
		);
		expect(await answered).toHaveProperty("takenBack");
		expect(rowStands(), "the row still stood").toBe(false);
	});

	it("takes the panel back by its number where no held call goes by it", async () => {
		const answered = panelFor(SEND);
		await rowUp();

		const said = calls({ withdraw: 1 });

		expect(said).toContain(`Took back the panel that asked the user (${SEND})`);
		expect(await answered).toHaveProperty("takenBack");
		expect(rowStands(), "the row still asks").toBe(false);
	});

	it("takes the held call a number names before any panel", async () => {
		hold({ guard: "pr", title: "Open PR #2" });
		void panelFor(SEND);
		await rowUp();

		const said = calls({ withdraw: 1 });

		expect(said).toContain("Took back #1 (Open PR #2)");
		expect(snapshot().held, "the held call still waits").toHaveLength(0);
		expect(standingAsks(), "the panel was taken for it").toHaveLength(1);
		expect(rowStands(), "the panel's row was lowered").toBe(true);
	});

	it("names each panel standing where a number names nothing", () => {
		void panelFor(SEND);
		void panelFor(MAIL);

		expect(calls({ withdraw: 3 })).toBe(
			`⊘ No held call goes by #3. Nothing is held. Asked of them on a panel now, each taken back by its title or by its number here where no held call goes by it: #1 (${SEND}), #2 (${MAIL}).`,
		);
		expect(standingAsks(), "a panel was taken back").toHaveLength(2);
	});

	it("names each panel standing where a name names nothing", async () => {
		void panelFor(SEND);
		await rowUp();

		expect(calls({ withdraw: "tool_gateway_run_tool" })).toBe(
			`⊘ Nothing this session holds for the user's word goes by "tool_gateway_run_tool", and nothing was changed. Nothing is held for their word. Asked of them on a panel now, each taken back by its title or by its number here where no held call goes by it: #1 (${SEND}).`,
		);
		expect(rowStands(), "the panel was taken back").toBe(true);
	});

	it("says what it said before where no panel stands", () => {
		expect(calls({ withdraw: 1 })).toBe(
			"⊘ No held call goes by #1. Nothing is held.",
		);
		expect(calls({ withdraw: SEND })).toBe(
			`⊘ Nothing this session holds for the user's word goes by "${SEND}", and nothing was changed. Nothing is held for their word.`,
		);
	});
});
