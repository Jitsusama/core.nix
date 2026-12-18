/**
 * What a session is told of the commands its seat stopped to begin
 * again for a cell or the person: one turn by the pi that start made,
 * only where something was stopped, and said once.
 *
 * 17 December: eighteen sessions stopped their own timers and watchers
 * for such a start; nine had no turn for forty minutes after, in which
 * to lay them again, and one hourly check was dark for 37.
 */

import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import {
	sayStopped,
	sayStoppedAndStayed,
	stoppedSaid,
	stoppedUnsaid,
} from "../../../extensions/reload-workflow/stopped-said.ts";
import type { StoppedCall } from "../../../lib/internal/session/restart-carries.ts";
import { announceJobHost } from "../../../lib/jobs/index.ts";

const TIMER: StoppedCall = {
	id: "j2",
	command: "sleep 27000\necho the guard is up",
	since: "2026-12-17T21:00:03.000Z",
};
const WATCHER: StoppedCall = {
	id: "j5",
	command: "bash watch-heads.sh",
	since: "2026-12-17T21:40:00.000Z",
};

const entry = (customType: string, data: Record<string, unknown>) => ({
	type: "custom",
	customType,
	data,
});

/** A start again's entry, for a harness at /store/now. */
const restarting = (data: Record<string, unknown> = {}) =>
	entry(RESTARTING_ENTRY, { laid: "/store/now", ...data });

/** A pi and its session, whose branch holds `held` and what it appends. */
function started(held: readonly unknown[]) {
	const branch = [...held];
	const events = createEventBus();
	// Each turn its job host was given to say: the job's label and its text.
	const turns: { label: string; text: string }[] = [];
	announceJobHost(events, {
		start: ({ label }) =>
			({
				finish: ({ summary }: { summary: string }) => {
					turns.push({ label, text: summary });
				},
			}) as never,
	});
	const pi = {
		events,
		appendEntry: (type: string, data: Record<string, unknown>) => {
			branch.push(entry(type, data));
		},
	} as unknown as ExtensionAPI;
	const ctx = {
		sessionManager: { getBranch: () => branch },
	} as unknown as ExtensionContext;
	return { pi, ctx, branch, turns };
}

describe("a pi made by a start asked from outside", () => {
	it("says as one turn who asked and each command stopped, whole, for its session to lay again", () => {
		const seat = started([
			restarting({ stopped: [TIMER, WATCHER], askedBy: ["85PKB2"] }),
		]);

		sayStopped(seat.pi, seat.ctx);

		expect(seat.turns).toEqual([
			{
				label: "the start asked of this session",
				text: [
					"This session was begun again on its own conversation, as 85PKB2 asked. No start carries a background command, so the session stopped 2 background commands of its own to go; nothing else of it was lost, and its temporary folder is as it was.",
					"They are not running, and nothing says their ends:",
					"j2, begun at 2026-12-17T21:00:03.000Z:\nsleep 27000\necho the guard is up",
					"j5, begun at 2026-12-17T21:40:00.000Z:\nbash watch-heads.sh",
					"Lay again each you still need, a timer for what it had left by when it was begun; do nothing for one you no longer need. Then carry on from where you were.",
				].join("\n\n"),
			},
		]);
	});

	it("says it once, whatever starts or reloads follow", () => {
		const seat = started([
			restarting({ stopped: [TIMER], askedBy: ["the person"] }),
		]);

		sayStopped(seat.pi, seat.ctx);
		sayStopped(seat.pi, seat.ctx);
		seat.branch.push(restarting());
		sayStopped(seat.pi, seat.ctx);

		expect(seat.turns).toHaveLength(1);
		expect(seat.turns[0]?.text).toContain(
			"as the person asked. No start carries a background command, so the session stopped one background command of its own to go",
		);
		expect(seat.turns[0]?.text).toContain(
			"It is not running, and nothing says its end:",
		);
	});

	it.each<[string, unknown[]]>([
		["a start that stopped nothing", [restarting()]],
		["a conversation no start was made on", []],
	])("says nothing, and takes no turn, after %s", (_what, held) => {
		const seat = started(held);

		sayStopped(seat.pi, seat.ctx);

		expect(seat.turns).toEqual([]);
		expect(seat.branch).toHaveLength(held.length);
	});

	it("says what an earlier start stopped, where the pi it made ended before it spoke", () => {
		const seat = started([
			restarting({ stopped: [TIMER], askedBy: ["85PKB2"] }),
			restarting(),
		]);

		sayStopped(seat.pi, seat.ctx);

		expect(seat.turns.map(({ text }) => text)).toEqual([
			stoppedSaid(["85PKB2"], [TIMER]),
		]);
	});

	// The seat stayed, and said so then; the start before it is the one
	// this pi was made by.
	it("reads past a quit that didn't hold to the start that made it", () => {
		expect(
			stoppedUnsaid([
				restarting({ stopped: [TIMER], askedBy: ["85PKB2", "the person"] }),
				restarting({ stayed: true }),
			]),
		).toEqual({ stopped: [TIMER], askedBy: ["85PKB2", "the person"] });
	});
});

describe("a seat whose quit didn't hold after it stopped commands to go", () => {
	it("tells its session at once what is stopped, and no later start says it again", () => {
		const seat = started([
			restarting({ stopped: [TIMER], askedBy: ["85PKB2", "WCJQSG"] }),
			restarting({ stayed: true }),
		]);
		const said: string[] = [];

		sayStoppedAndStayed(
			seat.pi,
			(text) => said.push(text),
			["85PKB2", "WCJQSG"],
			[TIMER],
		);
		sayStopped(seat.pi, seat.ctx);

		expect(said).toEqual([stoppedSaid(["85PKB2", "WCJQSG"], [TIMER], true)]);
		expect(said[0]).toMatch(
			/^This session stopped one background command of its own to begin again on its own conversation, as 85PKB2 and WCJQSG asked, and its quit did not hold: it is up as it was, on the code it ran, and tries again by itself\.\n\nIt is not running/u,
		);
		expect(seat.turns, "the start that follows").toEqual([]);
	});

	it("says nothing where it stopped nothing", () => {
		const seat = started([]);
		const said: string[] = [];

		sayStoppedAndStayed(seat.pi, (text) => said.push(text), ["85PKB2"], []);

		expect(said).toEqual([]);
		expect(seat.branch).toEqual([]);
	});
});
