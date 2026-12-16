/**
 * The one merge the shell lets through: what `review_offer merge`
 * was making in this session when it failed, typed as its answer
 * says, once.
 *
 * A merge typed in the shell is refused, since it tells the person
 * nothing. Where the tool itself broke, that left a session's
 * finished change waiting on the person to type a guard off (Joel, 10
 * December: "we can't have things waiting on me that i can't interact
 * with"). Only the tool's own word on the bus opens the road, never
 * the session's.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import githubCliInterceptor from "../../../extensions/github-cli-interceptor/index.ts";
import {
	FAULT_ROAD_MS,
	type FaultedMerge,
	faultRoadCommand,
} from "../../../lib/core/github-cli/index.ts";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import {
	onFaultRoadTaken,
	sayMergeFaulted,
} from "../../../lib/internal/session/merge-faults.ts";
import { fakePi } from "../../support/fake-pi.ts";

const FAULT: FaultedMerge = {
	owner: "acme",
	repo: "widgets",
	number: 7,
	head: "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f",
};
const ROAD = faultRoadCommand(FAULT);

beforeEach(() => restoreSessionModes({}));
afterEach(() => vi.useRealTimers());

/** A session with the interceptor loaded, and the roads it said were taken. */
function session() {
	const pi = fakePi();
	githubCliInterceptor(pi);
	const taken: FaultedMerge[] = [];
	onFaultRoadTaken(pi.events, (fault) => taken.push(fault));
	const [hear] = pi.recorded.handlers.get("tool_call") ?? [];
	const [hearEnd] = pi.recorded.handlers.get("tool_result") ?? [];
	if (!hear) throw new Error("the interceptor hears no tool call");
	const call = async (command: string, toolCallId = "t1") =>
		(await hear(
			{ type: "tool_call", toolName: "bash", toolCallId, input: { command } },
			{ cwd: "/" },
		)) as { block?: boolean; reason?: string } | undefined;
	/** The call's command ends, clean or as `isError` says. */
	const ended = async (isError = false, toolCallId = "t1") => {
		await hearEnd?.(
			{ type: "tool_result", toolName: "bash", toolCallId, isError },
			{ cwd: "/" },
		);
	};
	return { pi, call, ended, taken };
}

describe("a merge typed in the shell after the tool's merge of it failed", () => {
	it("goes through once, and is said taken as its command ends clean", async () => {
		const { pi, call, ended, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD), "the first").toBeUndefined();
		expect(taken, "not before its command ends").toEqual([]);
		await ended();
		expect(taken).toEqual([FAULT]);

		const again = await call(ROAD);
		expect(again?.block, "the same command again").toBe(true);
		await ended();
		expect(taken, "said taken once").toHaveLength(1);
	});

	// The mark that calls an untold merge the tool's fault is written
	// as the road is said taken, so a typed merge the host refused
	// must say nothing: a later merge of that change, by any road,
	// would otherwise be counted against the tool.
	it("is not said taken where its command ends in error, and stays spent", async () => {
		const { pi, call, ended, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD), "let through").toBeUndefined();
		await ended(true);

		expect(taken).toEqual([]);
		expect((await call(ROAD))?.block, "the same command again").toBe(true);
	});

	it("is not said taken as another call ends", async () => {
		const { pi, call, ended, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD, "t1"), "let through").toBeUndefined();
		await ended(false, "t2");

		expect(taken).toEqual([]);
	});

	it("goes through once for a merge that failed twice", async () => {
		const { pi, call } = session();
		sayMergeFaulted(pi.events, FAULT);
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD)).toBeUndefined();
		expect((await call(ROAD))?.block, "the second").toBe(true);
	});

	it("is refused where no merge of the tool's failed", async () => {
		const { call, taken } = session();

		const refused = await call(ROAD);

		expect(refused?.block, "refused").toBe(true);
		expect(refused?.reason).not.toContain("failed in this session");
		expect(taken).toEqual([]);
	});

	it("names the command where another merge is typed while one stands", async () => {
		const { pi, call, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		const refused = await call("gh pr merge 7 --merge --admin");

		expect(refused?.reason).toContain(ROAD);
		expect(taken, "the road still stands").toEqual([]);
		expect(await call(ROAD), "and is taken after").toBeUndefined();
	});
});

// The shell holds a merge to its head and not to its base, which the
// tool's gate read: a fault left standing would merge that head hours
// later on a base nothing judged.
describe("a merge typed long after the tool's merge of it failed", () => {
	const FAILED_AT = Date.parse("2026-12-16T04:00:00.000Z");

	it("goes through until the road closes", async () => {
		vi.useFakeTimers({ now: FAILED_AT });
		const { pi, call, ended, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		vi.setSystemTime(FAILED_AT + FAULT_ROAD_MS);

		expect(await call(ROAD), "at the bound").toBeUndefined();
		await ended();
		expect(taken).toEqual([FAULT]);
	});

	it("is refused once it has closed, and sent back to the tool", async () => {
		vi.useFakeTimers({ now: FAILED_AT });
		const { pi, call, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		vi.setSystemTime(FAILED_AT + FAULT_ROAD_MS + 1);
		const refused = await call(ROAD);

		expect(refused?.block, "refused").toBe(true);
		expect(refused?.reason).toContain(
			"review_offer merge of that change failed in this session more than 5 minutes ago, too long ago for its merge to go through here: the shell holds a merge to its head and not to the base the tool's gate read, which may have moved since. Call review_offer merge again.",
		);
		expect(taken).toEqual([]);
	});

	it("names no command for another merge once it has closed", async () => {
		vi.useFakeTimers({ now: FAILED_AT });
		const { pi, call } = session();
		sayMergeFaulted(pi.events, FAULT);

		vi.setSystemTime(FAILED_AT + FAULT_ROAD_MS + 1);
		const refused = await call("gh pr merge 7 --merge --admin");

		expect(refused?.reason).not.toContain(ROAD);
		expect(refused?.reason).not.toContain("failed in this session");
	});

	it("opens again where the tool's merge fails again", async () => {
		vi.useFakeTimers({ now: FAILED_AT });
		const { pi, call } = session();
		sayMergeFaulted(pi.events, FAULT);

		vi.setSystemTime(FAILED_AT + FAULT_ROAD_MS + 1);
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD)).toBeUndefined();
	});
});
