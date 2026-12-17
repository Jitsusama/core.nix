/**
 * How what an ordered carry says reaches who it is said to: the
 * session, in its own conversation, and the peer that ordered it, in
 * one message the session notes as its own.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	carryJobs,
	carryTells,
} from "../../../extensions/mesh-workflow/peer/carry-tells.ts";
import { announceJobHost, type RunningJob } from "../../../lib/jobs/host.ts";
import type { Message } from "../../../lib/mesh/message.ts";

type Surroundings = Parameters<typeof carryTells>[1];

/** A session on the mesh, keeping what it is asked to send and to say. */
function seat() {
	const sent: object[] = [];
	const noted: unknown[][] = [];
	const seen = new Set<string>();
	const pi = {
		sendMessage: (...said: unknown[]) => {
			noted.push(said);
		},
	} as unknown as Parameters<typeof carryTells>[0];
	const m = {
		peer: {
			signature: "WORK01",
			session: "019b0000-1111-7222-8333-44440a1b2c3d",
			addresses: ["WORK01"],
		},
		transport: {
			send: (draft: object) => {
				sent.push(draft);
				return { id: `m${sent.length}`, ...draft } as unknown as Message;
			},
		},
		presences: { all: () => [] },
		seen,
	} as unknown as Surroundings;
	return { pi, m, sent, noted, seen };
}

const ordered = { by: "ORCH01", to: "skiff", why: "to ease this machine" };

describe("what an ordered carry's tellings reach", () => {
	it("writes its note into the session's conversation, starting no turn", () => {
		const { pi, m, noted, sent } = seat();

		carryTells(pi, m, ordered).note("These stay.");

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
		expect(sent).toEqual([]);
	});

	it("tells the peer that ordered it, and notes the message as the session's own", () => {
		const { pi, m, sent, seen, noted } = seat();

		carryTells(pi, m, ordered).orderer("These stay.");

		expect(sent).toEqual([
			expect.objectContaining({
				from: "WORK01",
				to: ["@ORCH01"],
				intent: "fyi",
				text: expect.stringContaining("These stay."),
			}),
		]);
		expect([...seen]).toEqual(["m1"]);
		expect(noted).toEqual([]);
	});

	it("notes nothing as its own where the carry is one it asked of itself", () => {
		const { pi, m, sent, seen } = seat();

		carryTells(pi, m, { ...ordered, by: "WORK01", itself: true }).orderer(
			"These stay.",
		);

		expect(sent).toEqual([]);
		expect([...seen]).toEqual([]);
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
