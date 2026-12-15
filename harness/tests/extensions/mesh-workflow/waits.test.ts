/**
 * A session's presence says the jobs it waits on: those its job host
 * noted before the peer was made, asked for as it starts, and each
 * change its host says after, for its own session alone.
 *
 * On 3 December the node's idle notice could read only this machine's
 * running notes, so a lane on another machine waiting on a job read as
 * idle (KP0L6A).
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { answerWaits, type JobWait } from "../../../lib/jobs/waits.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { fixture, noNode, session, startSession } from "./support/mesh.ts";

const COMMAND: JobWait = {
	job: "j3",
	label: "pnpm check",
	since: "2026-12-03T11:00:00.000Z",
	until: "2026-12-03T12:00:00.000Z",
};

/** What bash answers a call it hands to the background as j7. */
const HANDED_OFF =
	"Running as background command j7. Its result will arrive as a message of its own when it ends.";

/** This session's presence, as the node reads it. */
const presence = () =>
	createPresences(join(fixture.paths.mesh, "presence")).of(session);

describe("the jobs a session's presence says it waits on", () => {
	it("are those its host noted before the peer was made", async () => {
		await startSession(noNode(), {}, [], undefined, undefined, (emit, on) =>
			answerWaits({ emit, on } as never, (asked) =>
				asked === session ? [COMMAND] : undefined,
			),
		);
		expect(presence()?.waits).toEqual([COMMAND]);
	});

	it("follow what its host says after, for its own session alone", async () => {
		const { emit } = await startSession(noNode());
		expect(presence()).not.toHaveProperty("waits");

		emit("jobs:waits:v1", { session, waits: [COMMAND] });
		expect(presence()?.waits).toEqual([COMMAND]);

		emit("jobs:waits:v1", { session: "another", waits: [] });
		expect(presence()?.waits, "another session's jobs").toEqual([COMMAND]);

		emit("jobs:waits:v1", { session, waits: [] });
		expect(presence()).not.toHaveProperty("waits");
	});

	it("say which of them a carry to another machine loses nothing of, once its call is judged a wait", async () => {
		const wait = { ...COMMAND, job: "j7", label: "sleep 600" };
		const laid = { ...wait, laidAgain: true as const };
		const { emit, fire } = await startSession(
			noNode(),
			{},
			[],
			undefined,
			undefined,
			(emit, on) => answerWaits({ emit, on } as never, () => [COMMAND, laid]),
		);
		expect(presence()?.waits, "no call judged it").toEqual([COMMAND, wait]);

		await fire("tool_call", {
			toolName: "bash",
			toolCallId: "1",
			input: { command: "sleep 600" },
		});
		emit("jobs:waits:v1", { session, waits: [COMMAND, laid] });
		expect(presence()?.waits, "its call not yet answered").toEqual([
			COMMAND,
			wait,
		]);

		await fire("tool_result", {
			toolCallId: "1",
			content: [{ type: "text", text: HANDED_OFF }],
		});
		expect(presence()?.waits, "said of that one alone").toEqual([
			COMMAND,
			laid,
		]);
	});

	it("say it of a wait for word its host runs, which no call is judged for, and of no fleet", async () => {
		const word = { job: "j9", label: "word of 2 senses" };
		const fleet = { job: "j10", label: "a fleet" };
		const running = [
			{ id: "j9", kind: "sense", label: word.label },
			{ id: "j10", kind: "subagent", label: fleet.label },
		];
		await startSession(noNode(), {}, [], undefined, undefined, (emit, on) => {
			on("jobs:ask:v1", (answer) =>
				(answer as (host: unknown) => void)({ running: () => running }),
			);
			answerWaits({ emit, on } as never, () => [
				{ ...word, laidAgain: true },
				{ ...fleet, laidAgain: true },
			]);
		});
		expect(presence()?.waits).toEqual([{ ...word, laidAgain: true }, fleet]);
	});
});
