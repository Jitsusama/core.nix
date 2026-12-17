/**
 * A session says its own stuck word in its presence as its runs, its
 * guards and its questions tell it, and takes it back when what held
 * it moves.
 */

import { describe, expect, it, vi } from "vitest";
import { REFUSED_IN_A_ROW } from "../../../lib/mesh/own-stuck.ts";
import { noNode, ownPresence, session, startSession } from "./support/mesh.ts";

/** How often the session of a test that waits on its clock looks again. */
const LOOK_MS = 20;

/** A run's last answer, as pi says a model call that failed. */
const failedAnswer = {
	message: {
		role: "assistant",
		content: [],
		stopReason: "error",
		errorMessage: "529 overloaded\ntry again later",
	},
};

/** A report of a guard refusing a call, as the policy workflow says it. */
const refusal = {
	guard: "commit",
	kind: "refused",
	title: "Commit to main",
	body: "Not on trunk.",
};

describe("a session's own stuck word, as its extension says it", () => {
	it("says nothing of a session that starts at rest", async () => {
		await startSession(noNode());

		expect(ownPresence()).not.toHaveProperty("stuck");
	});

	it("says a run ended on a failed model call once pi settles, and takes it back as the next starts", async () => {
		const { fire } = await startSession(noNode());
		await fire("agent_start");
		await fire("message_end", failedAnswer);
		await fire("agent_end", { messages: [] });
		expect(ownPresence(), "before pi settles").not.toHaveProperty("stuck");

		await fire("agent_settled", { aborted: false });
		const said = ownPresence()?.stuck;
		await fire("agent_start");

		expect(said).toMatchObject({
			why: "turn-failed",
			by: "session",
			of: "529 overloaded",
		});
		expect(typeof said?.since).toBe("number");
		expect(ownPresence()).not.toHaveProperty("stuck");
	});

	it("says nothing of a failed run its person stopped", async () => {
		const { fire } = await startSession(noNode());
		await fire("agent_start");
		await fire("message_end", failedAnswer);
		await fire("agent_end", { messages: [] });

		await fire("agent_settled", { aborted: true });

		expect(ownPresence()).not.toHaveProperty("stuck");
	});

	it("says calls a guard refused in a row, and takes it back when a call runs", async () => {
		const { fire, emit } = await startSession(noNode());
		await fire("agent_start");
		for (let n = 0; n < REFUSED_IN_A_ROW; n++) {
			await fire("tool_execution_start", { toolName: "bash", args: {} });
			emit("session:guard-report:v1", refusal);
			await fire("tool_execution_end", { toolName: "bash", isError: true });
		}
		const said = ownPresence()?.stuck;

		await fire("tool_execution_start", { toolName: "read", args: {} });
		await fire("tool_execution_end", { toolName: "read", isError: false });

		expect(said).toMatchObject({
			why: "calls-refused",
			by: "session",
			of: "commit: Commit to main",
		});
		expect(ownPresence()).not.toHaveProperty("stuck");
	});

	// Nothing happens in the session as a limit passes: only its clock
	// tells it, at the pace it looks again.
	it("says a job past its limit on its clock, and takes it back when the job ends", async () => {
		const { emit } = await startSession(
			noNode(),
			{},
			[],
			undefined,
			undefined,
			undefined,
			LOOK_MS,
		);
		const until = new Date(Date.now() - 60_000).toISOString();
		emit("jobs:waits:v1", {
			session,
			waits: [{ job: "j1", label: "nix build .#check", until }],
		});

		await vi.waitFor(() =>
			expect(ownPresence()?.stuck).toEqual({
				why: "job-late",
				since: Date.parse(until),
				by: "session",
				of: "nix build .#check",
			}),
		);
		emit("jobs:waits:v1", { session, waits: [] });

		await vi.waitFor(() => expect(ownPresence()).not.toHaveProperty("stuck"));
	});

	it("counts no report but a refusal", async () => {
		const { fire, emit } = await startSession(noNode());
		await fire("agent_start");
		for (let n = 0; n < REFUSED_IN_A_ROW; n++) {
			await fire("tool_execution_start", { toolName: "bash", args: {} });
			emit("session:guard-report:v1", { ...refusal, kind: "shown" });
			await fire("tool_execution_end", { toolName: "bash", isError: false });
		}

		expect(ownPresence()).not.toHaveProperty("stuck");
	});
});
