/**
 * A session is told the second the person answers an approval of its.
 *
 * On 17 December one act of a session's rang the person twice: its
 * approval's panel stood on their list, and its reply ended on a
 * `Needs you:` line asking the same yes. They answered the panel, and
 * the line stood on their list 128 seconds longer, since nothing told
 * the session its approval had been answered. The entry a panel
 * writes as it settles says the answer and its road, so the session
 * is told from it, where a `Needs you:` of its own stands.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import { answeredTold } from "../../../extensions/guard-policy-workflow/answered-told.ts";
import guardPolicyWorkflow from "../../../extensions/guard-policy-workflow/index.ts";
import {
	type GuardReport,
	reportGuard,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { sessionWants } from "../../../lib/internal/session/wants.ts";
import { fakePi } from "../../support/fake-pi.ts";

/** The second the person answered, 20:59:48 UTC. */
const AT = Date.UTC(2026, 11, 17, 20, 59, 48);

/** A panel's entry, answered by the road and in the way given. */
const entry = (
	kind: GuardReport["kind"],
	answered: GuardReport["answered"],
): GuardReport => ({
	guard: "writes",
	kind,
	title: "Run send_message",
	counted: true,
	...(answered ? { answered } : {}),
});

/** The guard policy started in one session, and what lowers its want. */
async function started() {
	const pi = fakePi({ registerEntryRenderer() {} });
	guardPolicyWorkflow(pi);
	const ctx = {
		cwd: process.cwd(),
		hasUI: true,
		sessionManager: {
			getSessionId: () => "01a1af3c-26bc-7b80-990f-37848859ff67",
			getBranch: () => [],
			getEntries: () => [],
		},
		ui: { notify: vi.fn(), setStatus: vi.fn() },
	} as unknown as ExtensionContext;
	for (const handler of pi.recorded.handlers.get("session_start") ?? []) {
		await handler({}, ctx);
	}
	return pi;
}

let lower: (() => void) | undefined;

/** Stand a `Needs you:` line of the session's on the person's list. */
const needsThem = () => {
	lower = sessionWants().raise("question", "Approve the send?");
};

afterEach(() => {
	lower?.();
	lower = undefined;
	setGuardReportSink(undefined);
});

describe("what a session is told of an approval the person answered", () => {
	it("says which approval, the second, the road and that they approved it", () => {
		const told = answeredTold(
			entry("approved", { road: "window", waitedMs: 3_120 }),
			AT,
		);

		expect(told).toContain(
			"The person answered the approval «Run send_message» at 20:59:48 UTC, by a key in its window: they approved it.",
		);
	});

	it("ends on what the session does with a line that asked only that", () => {
		const told = answeredTold(
			entry("rejected", { road: "list", waitedMs: 9_000 }),
			AT,
		);

		expect(told).toContain("from their list: they rejected it.");
		expect(told).toMatch(
			/Where your `Needs you:` line asked only for that answer, take it back: end your reply with the last line `Needs you: nothing`\. Where it asked for anything else it still stands: end your reply without one, or on a new `Needs you:` line where what you need has changed\.$/,
		);
	});

	it("names the choice taken where only the gate knows what it lets run", () => {
		const answered = { road: "window", waitedMs: 1, choice: "later" } as const;

		expect(answeredTold(entry("answered", answered), AT)).toContain(
			"they chose «later».",
		);
	});

	it("says a note came, and never the note", () => {
		const answered = { road: "window", waitedMs: 1, noted: true } as const;

		expect(answeredTold(entry("approved", answered), AT)).toContain(
			"they approved it, with a note its gate holds.",
		);
	});

	it.each([
		["stop", "unanswered"],
		["closer", "unanswered"],
	] as const)(
		"says nothing of one a %s took, which nobody answered",
		(road, kind) => {
			expect(
				answeredTold(entry(kind, { road, waitedMs: 5 }), AT),
			).toBeUndefined();
		},
	);

	it("tells a pick made where pi draws no panel, which names no road", () => {
		expect(answeredTold(entry("rejected", undefined), AT)).toContain(
			"The person answered the approval «Run send_message» at 20:59:48 UTC: they rejected it.",
		);
	});

	it("says nothing of a report no panel wrote", () => {
		expect(answeredTold(entry("refused", undefined), AT)).toBeUndefined();
	});
});

describe("a session whose `Needs you:` stands when its approval is answered", () => {
	it("is told at that second, in a message that starts its turn", async () => {
		const pi = await started();
		needsThem();

		reportGuard(entry("approved", { road: "window", waitedMs: 3_120 }));

		expect(pi.recorded.sentWith).toHaveLength(1);
		const [{ message, options } = {}] = pi.recorded.sentWith;
		expect(message?.content).toContain(
			"The person answered the approval «Run send_message»",
		);
		expect(options).toMatchObject({ triggerTurn: true });
	});

	it("is told nothing where no line of its stands, since its call's result says it", async () => {
		const pi = await started();

		reportGuard(entry("approved", { road: "window", waitedMs: 3_120 }));

		expect(pi.recorded.sentWith).toEqual([]);
	});

	it("is told nothing of a panel that a stop took", async () => {
		const pi = await started();
		needsThem();

		reportGuard(entry("unanswered", { road: "stop", waitedMs: 40 }));

		expect(pi.recorded.sentWith).toEqual([]);
	});

	it("still has its entry where the telling fails", async () => {
		const pi = await started();
		pi.sendMessage = () => {
			throw new Error("no session to tell");
		};
		needsThem();
		const report = entry("approved", { road: "window", waitedMs: 3_120 });

		expect(() => reportGuard(report)).not.toThrow();
		expect(pi.recorded.entries).toContainEqual({
			customType: "guard-report",
			data: report,
		});
	});
});
