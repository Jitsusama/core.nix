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

import { beforeEach, describe, expect, it } from "vitest";
import githubCliInterceptor from "../../../extensions/github-cli-interceptor/index.ts";
import {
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

/** A session with the interceptor loaded, and the roads it said were taken. */
function session() {
	const pi = fakePi();
	githubCliInterceptor(pi);
	const taken: FaultedMerge[] = [];
	onFaultRoadTaken(pi.events, (fault) => taken.push(fault));
	const [hear] = pi.recorded.handlers.get("tool_call") ?? [];
	if (!hear) throw new Error("the interceptor hears no tool call");
	const call = async (command: string) =>
		(await hear(
			{
				type: "tool_call",
				toolName: "bash",
				toolCallId: "t1",
				input: { command },
			},
			{ cwd: "/" },
		)) as { block?: boolean; reason?: string } | undefined;
	return { pi, call, taken };
}

describe("a merge typed in the shell after the tool's merge of it failed", () => {
	it("goes through once, and is said taken", async () => {
		const { pi, call, taken } = session();
		sayMergeFaulted(pi.events, FAULT);

		expect(await call(ROAD), "the first").toBeUndefined();
		expect(taken).toEqual([FAULT]);

		const again = await call(ROAD);
		expect(again?.block, "the same command again").toBe(true);
		expect(taken, "said taken once").toHaveLength(1);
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
