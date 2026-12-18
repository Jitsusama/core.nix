/**
 * How what a carry says reaches the session, as a note in its own
 * conversation that starts no turn, and which of its background jobs
 * a carry is told its close stops.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	carryJobs,
	carryNoteBy,
} from "../../../extensions/mesh-workflow/peer/carry-tells.ts";
import { announceJobHost, type RunningJob } from "../../../lib/jobs/host.ts";

describe("what a carry's note reaches", () => {
	it("writes its note into the session's conversation, starting no turn", () => {
		const noted: unknown[][] = [];
		const pi = {
			sendMessage: (...said: unknown[]) => {
				noted.push(said);
			},
		} as unknown as Parameters<typeof carryNoteBy>[0];

		carryNoteBy(pi)("These stay.");

		expect(noted).toEqual([
			[
				{
					customType: "mesh-carry-note",
					content: "These stay.",
					display: true,
				},
				{ triggerTurn: false },
			],
		]);
	});
});

describe("the jobs an ordered carry is told its close stops", () => {
	/** What a carry is told of `running`, the call of j1 judged a wait. */
	function told(running: RunningJob[]) {
		const bus = createEventBus();
		const dispose = announceJobHost(bus, {
			start: () => {
				throw new Error("no job is started here");
			},
			running: () => running,
		});
		try {
			return carryJobs(bus, new Map([["call-1", "j1"]]), () => "s1").stopping();
		} finally {
			dispose();
		}
	}

	it("are its commands: one judged a wait as one, another by its label, and no fleet", () => {
		expect(
			told([
				{ id: "j1", kind: "shell", label: "until test -f done; do ..." },
				{ id: "j2", kind: "shell", label: "sleep 600" },
				{ id: "j3", kind: "subagent", label: "sleep 600" },
			]),
		).toEqual([
			{ id: "j1", label: "until test -f done; do ...", waits: true },
			{ id: "j2", label: "sleep 600", waits: undefined },
			{ id: "j3", label: "sleep 600", waits: false },
		]);
	});

	it("is no timer run again where the session lands, which nothing stops for good", () => {
		expect(
			told([{ id: "j1", kind: "shell", label: "sleep 600", again: true }]),
			"named as no wait, so no end is written, and as run again, so a carry that left nothing of it names it",
		).toEqual([{ id: "j1", label: "sleep 600", waits: false, again: true }]);
	});
});
