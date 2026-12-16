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
import { describe, expect, it, vi } from "vitest";
import { answerWaits, type JobWait } from "../../../lib/jobs/waits.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { quietFor } from "../../support/until.ts";
import {
	fixture,
	noNode,
	ownBoard,
	session,
	startSession,
} from "./support/mesh.ts";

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

	it("say it of a timer its host runs again where the session lands, however its call came here", async () => {
		// Taken up from a carry's record, so no call of this runtime was
		// judged for it, and its label is cut short of what would say so.
		const timer = {
			job: "j11",
			label: "sleep 3420; date -u +%FT%TZ; echo ...",
		};
		const poll = { job: "j12", label: "while ! grep -q rc= log; do sleep ..." };
		const running = [
			{ id: "j11", kind: "shell", label: timer.label, again: true },
			{ id: "j12", kind: "shell", label: poll.label },
		];
		await startSession(noNode(), {}, [], undefined, undefined, (emit, on) => {
			on("jobs:ask:v1", (answer) =>
				(answer as (host: unknown) => void)({ running: () => running }),
			);
			answerWaits({ emit, on } as never, () => [
				{ ...timer, laidAgain: true },
				{ ...poll, laidAgain: true },
			]);
		});
		expect(presence()?.waits).toEqual([{ ...timer, laidAgain: true }, poll]);
	});

	it("say it of a timer taken up here as one, which claims no lease for its cut label", async () => {
		const timer = {
			job: "j13",
			label: "sleep 3420; date -u +%FT%TZ; echo ...",
		};
		const laid = { ...timer, laidAgain: true as const };
		const { emit } = await startSession(
			noNode(),
			{},
			[],
			undefined,
			undefined,
			(emit, on) => answerWaits({ emit, on } as never, () => [laid]),
		);
		expect(presence()?.waits, "nothing says it only waits").toEqual([timer]);

		const takenUp = {
			jobId: "j13",
			kind: "shell",
			label: timer.label,
			toolCallId: "call-13",
		};
		emit("jobs:taken-up:v1", { ...takenUp, waits: true });
		emit("jobs:waits:v1", { session, waits: [laid] });
		expect(presence()?.waits).toEqual([laid]);
		// A claim is made within a turn of the loop of the word that
		// asks for one, so five of ten milliseconds would show it.
		await quietFor(10);
		expect(ownBoard(), "a lease would refuse its carry").toEqual([]);

		// The same call taken up with no such word is read by its label.
		emit("jobs:taken-up:v1", { ...takenUp, jobId: "j14", toolCallId: "c14" });
		await vi.waitFor(() =>
			expect(ownBoard()).toMatchObject([{ kind: "heavy" }]),
		);
	});
});
