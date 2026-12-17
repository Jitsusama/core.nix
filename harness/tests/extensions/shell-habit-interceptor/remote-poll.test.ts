/**
 * The remote-poll guard as the interceptor applies it: a loop that
 * waits beside a fetch or a listing of a remote is refused once, in
 * the background as in the session, with the sense that watches in
 * its place; the same call made again runs. A long sleep in such a
 * loop sends nothing to the background, since the call never ran.
 * Set to block it is refused every time, and set off it runs.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import shellHabitInterceptor from "../../../extensions/shell-habit-interceptor/index.ts";
import { forgetRedirects } from "../../../lib/guardian/apply.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	OVERRIDE_HINT,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import { JOBS_ASK } from "../../../lib/jobs/index.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Handler = (event: unknown, ctx: { cwd: string }) => Promise<unknown>;

/** The interceptor's handlers, in a session whose job host answers. */
function interceptor(): Map<string, Handler> {
	const handlers = new Map<string, Handler>();
	const pi = {
		on: (name: string, fn: Handler) => {
			handlers.set(name, fn);
		},
		events: {
			emit: (channel: string, answer: unknown) => {
				if (channel === JOBS_ASK && typeof answer === "function") answer({});
			},
		},
	} as unknown as ExtensionAPI;
	shellHabitInterceptor(pi);
	return handlers;
}

/** What the interceptor answers a bash call of `input`. */
async function call(
	handlers: Map<string, Handler>,
	input: Record<string, unknown>,
): Promise<Verdict> {
	const verdict = await handlers.get("tool_call")?.(
		{ type: "tool_call", toolName: "bash", toolCallId: "t1", input },
		{ cwd: "/", mode: "interactive" } as { cwd: string },
	);
	return verdict === undefined ? undefined : (verdict as Verdict);
}

const POLL =
	"until git fetch -q origin main && git merge-base --is-ancestor $SHA origin/main; do sleep 60; done";

let reports: GuardReport[];

beforeEach(() => {
	restoreSessionModes({});
	forgetRedirects();
	reports = [];
	setGuardReportSink((report) => reports.push(report));
});

afterEach(() => setGuardReportSink(undefined));

describe("the remote-poll guard", () => {
	it("refuses a background loop that polls a remote once, naming a sense", async () => {
		const handlers = interceptor();
		const input = { command: POLL, background: true };

		const verdict = await call(handlers, input);

		expect(verdict).toMatchObject({ block: true });
		expect(verdict?.reason).toContain("A sense watches");
		expect(verdict?.reason, "and says the way past it").toContain(
			OVERRIDE_HINT,
		);
		expect(reports).toMatchObject([{ guard: "remote-poll", kind: "refused" }]);
	});

	it("lets the same call through when it is made again", async () => {
		const handlers = interceptor();
		const input = { command: POLL, background: true };
		await call(handlers, input);

		expect(await call(handlers, input)).toBeUndefined();
		expect(reports.map((report) => report.kind)).toEqual([
			"refused",
			"overridden",
		]);
	});

	it("refuses one sent in the session too, and sends nothing to the background", async () => {
		const input: Record<string, unknown> = { command: POLL };

		const verdict = await call(interceptor(), input);

		expect(verdict).toMatchObject({ block: true });
		expect(verdict?.reason).toContain("A sense watches");
		expect(input.background, "left as it was").toBeUndefined();
		expect(
			reports.filter((report) => report.guard === "sleep"),
			"no sleep mended",
		).toEqual([]);
	});

	it.each([
		["one plain fetch", "git fetch origin main"],
		[
			"a fetch in a build script with no loop",
			"git fetch origin main && pnpm check",
		],
		[
			"a loop that waits on a local file",
			"until test -f run.done; do sleep 30; done",
		],
	])("lets %s run in the background", async (_, command) => {
		const verdict = await call(interceptor(), { command, background: true });

		expect(verdict).toBeUndefined();
		expect(reports).toEqual([]);
	});

	it("refuses every time when set to block", async () => {
		setSessionMode("remote-poll", "block");
		const handlers = interceptor();
		const input = { command: POLL, background: true };

		expect(await call(handlers, input)).toMatchObject({ block: true });
		const again = await call(handlers, input);
		expect(again).toMatchObject({ block: true });
		expect(again?.reason).not.toContain(OVERRIDE_HINT);
	});

	it("lets the loop run when set off", async () => {
		setSessionMode("remote-poll", "off");

		const verdict = await call(interceptor(), {
			command: POLL,
			background: true,
		});

		expect(verdict).toBeUndefined();
		expect(reports).toMatchObject([{ guard: "remote-poll", kind: "waved" }]);
	});
});
