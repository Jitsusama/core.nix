/**
 * A call handed off to a job lets go of the turn that made it. The
 * call's progress reaches that turn, and through it the session the
 * turn served; while the job runs on, a session switched away from in
 * its process stayed held with every entry of its log. On 18 December
 * a background command still running across a rollover in process
 * kept a log of 20 MB in memory until the command ended.
 */

import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import type {
	AgentToolResult,
	AgentToolUpdateCallback,
} from "@earendil-works/pi-coding-agent";
import { expect, it } from "vitest";
import { runOrHandOff } from "../../../lib/jobs/hand-off.ts";
import { until } from "../../support/until.ts";
import {
	controllable,
	disposers,
	recordingHost,
	SESSION,
	said,
} from "./support/calls.ts";

setFlagsFromString("--expose-gc");
const collect: () => void = runInNewContext("gc");

/** Under vitest's own limit, so a turn still held is said by name. */
const COLLECTED_WITHIN_MS = 3_000;

/**
 * A command moved to a job at once, whose work keeps the progress it
 * was given for as long as it runs, as a running command does. The
 * turn's progress is made here and known outside only by a weak
 * reference, so nothing of the test's own holds it.
 */
function movedHolding(work: ReturnType<typeof controllable>) {
	const { bus } = recordingHost();
	const turnProgress: AgentToolUpdateCallback<undefined> = () => {};
	let kept: AgentToolUpdateCallback<undefined> | undefined;
	const answer = runOrHandOff({
		kind: "shell",
		label: "a command",
		noun: "background command",
		stopping: (jobId) => `Stop it with ${jobId}.`,
		filePrefix: "pi-test",
		session: SESSION,
		nested: false,
		signal: undefined,
		onUpdate: turnProgress,
		bus,
		run: (_signal, onUpdate) => {
			kept = onUpdate;
			return work.run();
		},
		afterMs: 0,
	});
	return {
		answer,
		turn: new WeakRef(turnProgress),
		print: (text: string) =>
			kept?.({ content: [{ type: "text", text }], details: undefined }),
	};
}

it("lets go of its turn's progress once it is handed off, though its work runs on", async () => {
	const work = controllable();
	disposers.push(() => work.end(said("done")));
	const { answer, turn, print } = movedHolding(work);
	const moved: AgentToolResult<unknown> = await answer;
	expect(moved.content[0]).toMatchObject({
		text: expect.stringContaining("background command j1"),
	});
	print("still running");
	await until(
		"the turn's progress is collected while the job runs",
		() => {
			collect();
			return turn.deref() === undefined;
		},
		COLLECTED_WITHIN_MS,
	);
});
