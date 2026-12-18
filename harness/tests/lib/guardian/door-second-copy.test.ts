/**
 * The approval door called from a second evaluation of its module
 * holds what the session's own copy holds.
 *
 * A pack that gates its own calls imports the door by name
 * (`agentic-harness.pi/guardian`), and a pack keyed apart from the
 * harness evaluates its own copy of every module it imports. A door
 * whose state sat in its module would then be an empty copy's: its
 * person never away, its guard never declared, no act standing and
 * no call to end with, and a gate through it would hold nothing
 * while the person is away.
 *
 * So each case here lays the state through the copy the session
 * runs and asks through a copy evaluated anew, as a pack's is.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { withCallSignal } from "../../../lib/core/exec/call-signal.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { approvalUnder } from "../../../lib/guardian/apply.ts";
import { resetUnanswered } from "../../../lib/guardian/unanswered.ts";
import {
	fingerprintOf,
	goAway,
	resetAway,
} from "../../../lib/internal/away/state.ts";
import { standBefore } from "../../../lib/internal/session/stood-before.ts";
import { installTestHost } from "../../support/session-host.ts";
import { until } from "../../support/until.ts";
import { declareApproval } from "./declared-approval.ts";

const GUARD = "t-door-second-copy";
const TITLE = "Send message to #ops";
const BODY = "the pumps are back";

type Door = typeof import("../../../lib/guardian/index.ts");

/** The door as a pack's own copy of it: every module evaluated anew. */
async function packsDoor(): Promise<Door> {
	vi.resetModules();
	return import("../../../lib/guardian/index.ts");
}

/** What takes down each panel a case left up. */
const panels: (() => void)[] = [];

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	declareApproval(GUARD);
});

afterEach(() => {
	for (const down of panels.splice(0)) down();
	vi.unstubAllEnvs();
	resetUnanswered();
	resetAway();
});

/** A panel that stands until its closer or its case takes it down. */
function panel(shown: { up: boolean }) {
	return (closer: { signal: AbortSignal; shown?: () => void }) => {
		shown.up = true;
		closer.shown?.();
		return new Promise<null>((resolve) => {
			panels.push(() => resolve(null));
			closer.signal.addEventListener("abort", () => resolve(null));
		});
	};
}

describe("the approval door, called from a second evaluation of its module", () => {
	it("is another copy of the door than the session's", async () => {
		const door = await packsDoor();

		expect(door.approvalUnder, "evaluated anew").not.toBe(approvalUnder);
	});

	it("holds the act while the person is away, as the session's copy says they are", async () => {
		goAway("the pumps");
		const door = await packsDoor();

		const approval = door.approvalUnder(GUARD, TITLE, () => BODY);

		expect(approval.kind, "held for the person's return").toBe("held");
	});

	it("asks under a guard the session's copy declared", async () => {
		const door = await packsDoor();

		const approval = door.approvalUnder(GUARD, TITLE, () => BODY);

		expect(approval.kind, "a guard declared blocks").toBe("ask");
	});

	it("goes under a guard nobody declared, as the session's copy does", async () => {
		const door = await packsDoor();

		const there = door.approvalUnder("t-door-undeclared", TITLE, () => BODY);
		const here = approvalUnder("t-door-undeclared", TITLE, () => BODY);

		expect(there.kind, "the same word from each copy").toBe(here.kind);
	});

	it("refuses an act the session's copy has standing, with no second panel", async () => {
		const first = { up: false };
		const mine = approvalUnder(GUARD, TITLE, () => BODY);
		if (mine.kind !== "ask") throw new Error(`it ${mine.kind}, not ask`);
		void mine.asked(panel(first));
		await until("the first panel to be shown", () => first.up);
		const door = await packsDoor();

		const second = { up: false };
		const again = door.approvalUnder(GUARD, TITLE, () => BODY);
		if (again.kind !== "ask") throw new Error(`it ${again.kind}, not ask`);
		const answer = await again.asked(panel(second));

		expect(second.up, "no second panel for the one act").toBe(false);
		expect(answer, "refused as asked already").toHaveProperty("takenBack");
	});

	it("is refused by the session's copy where the pack's copy has the act standing", async () => {
		const door = await packsDoor();
		const first = { up: false };
		const theirs = door.approvalUnder(GUARD, TITLE, () => BODY);
		if (theirs.kind !== "ask") throw new Error(`it ${theirs.kind}, not ask`);
		void theirs.asked(panel(first));
		await until("the first panel to be shown", () => first.up);

		const second = { up: false };
		const again = approvalUnder(GUARD, TITLE, () => BODY);
		if (again.kind !== "ask") throw new Error(`it ${again.kind}, not ask`);
		const answer = await again.asked(panel(second));

		expect(second.up, "no second panel for the one act").toBe(false);
		expect(answer, "refused as asked already").toHaveProperty("takenBack");
	});

	it("takes its panel back once the call the session's copy runs is stopped", async () => {
		const door = await packsDoor();
		const stop = new AbortController();
		const shown = { up: false };

		const answer = withCallSignal(stop.signal, () => {
			const approval = door.approvalUnder(GUARD, TITLE, () => BODY);
			if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
			return approval.asked(panel(shown));
		});
		await until("the panel to be shown", () => shown.up);
		stop.abort();

		expect(await answer, "down with its call").toHaveProperty("takenBack");
	});

	it("holds, in a host, for the conversation away and asks for the one that is not", async () => {
		const host = installTestHost();
		panels.push(() => host.dispose());
		withSession("a", () => goAway("the pumps"));
		const door = await packsDoor();

		const away = withSession("a", () =>
			door.approvalUnder(GUARD, TITLE, () => BODY),
		);
		const here = withSession("b", () =>
			door.approvalUnder(GUARD, TITLE, () => BODY),
		);

		expect([away.kind, here.kind], "each conversation's own").toEqual([
			"held",
			"ask",
		]);
	});

	it("says when its act first stood, as the session's copy kept it from a cut", async () => {
		const since = Date.now() - 83 * 60_000;
		const act = fingerprintOf(GUARD, TITLE, BODY);
		standBefore([{ guard: GUARD, title: TITLE, act, since }]);
		const door = await packsDoor();

		let first: string | undefined;
		const approval = door.approvalUnder(GUARD, TITLE, () => BODY);
		if (approval.kind !== "ask") throw new Error(`it ${approval.kind}`);
		void approval.asked((closer) => {
			first = closer.firstSince;
			return new Promise<null>((resolve) => {
				panels.push(() => resolve(null));
			});
		});
		await until("the panel to be shown", () => first !== undefined);

		expect(first).toBe(new Date(since).toISOString());
	});

	it("declares a guard the session's copy then asks under", async () => {
		const door = await packsDoor();
		door.declareGuard({
			name: "t-door-packs-own",
			class: "approval",
			description: "",
			defaultMode: "block",
		});

		const approval = approvalUnder("t-door-packs-own", TITLE, () => BODY);

		expect(approval.kind, "declared by the pack's copy").toBe("ask");
	});
});
