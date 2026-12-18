/**
 * A room's seat whose session asked to be started again on a tree,
 * between the run that asked and the start: what a send-back, a job's
 * result and whoever asks of the session read of it meanwhile.
 *
 * A session whose person was away asked for such a start and it was
 * never made: away mode sent the run back as it ended, and the seat
 * found a run under way and a job out each time (3Y8S66, counted 18
 * December 2026).
 *
 * The seat here is a small one of its own, with only what these cases
 * read: room.test.ts holds the whole one, and is long as it is.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	followLaid,
	stopFollowingLaid,
} from "../../../extensions/reload-workflow/room.ts";
import type { AgainAnswer } from "../../../lib/internal/reload/laid.ts";
import { startAskedWaits } from "../../../lib/internal/reload/start-asked.ts";
import {
	answerRestartCarries,
	startsAhead,
} from "../../../lib/internal/session/restart-carries.ts";
import { announceJobHost } from "../../../lib/jobs/index.ts";
import { until } from "../../support/until.ts";
import { roomStore } from "./room-store.ts";

/** Longer than any case runs, so a seat looks only when it is had to. */
const NEVER_MS = 24 * 60 * 60_000;
const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const YES: AgainAnswer = { ok: true, held: "hold-7" };
const NO: AgainAnswer = { ok: false, why: "kestrel: its hold can't be named" };

const made: string[] = [];
const stops: (() => void)[] = [];

afterEach(() => {
	for (const stop of stops.splice(0)) stop();
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/** What was begun in a seat's steps has run as far as it goes unasked. */
const settled = () => new Promise<void>((resolve) => setImmediate(resolve));

/**
 * A seat that runs the harness its node laid, on a room whose launcher
 * takes a tree on a start, its run under way. Its node answers an ask
 * to start it again with `answer`, once the case lets it.
 */
function seat(answer: AgainAnswer = YES) {
	const root = roomStore("room-asked-");
	made.push(root);
	const link = join(root, "node-harness");
	symlinkSync(join(root, "was"), link);
	const reads = join(root, "sessions");
	const runs = join(root, "runs-in");
	mkdirSync(reads);
	mkdirSync(runs);
	const log = join(reads, "log.jsonl");
	writeFileSync(log, "{}\n");
	const state = { underWay: true, quitHolds: true };
	const asked: (readonly string[])[] = [];
	const quits: number[] = [];
	const answered: string[] = [];
	let release: () => void = () => {};
	const gate = new Promise<void>((resolve) => {
		release = resolve;
	});
	const events = createEventBus();
	const pi = { events, appendEntry: () => {} };
	const ctx = {
		cwd: runs,
		hasUI: true,
		isIdle: () => !state.underWay,
		hasPendingMessages: () => false,
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionFile: () => log,
			getBranch: () => [],
		},
		ui: { getEditorText: () => "" },
	};
	const follower = followLaid(
		pi as never,
		ctx as never,
		() => ({ root: join(root, "was") }),
		{
			env: {
				MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
				PI_ROOM_KEEPS_SESSIONS: "1",
				PI_ROOM_BEGINS_WHERE_HELD: "1",
				PI_ROOM_TAKES_HARNESS_TREE: "1",
			},
			link,
			saysAt: join(root, "launcher-says"),
			startReads: reads,
			sitsRemoved: () => false,
			spreadMs: 0,
			restMs: 0,
			loadedAt: 0,
			lookMs: NEVER_MS,
			args: [],
			arm: () => () => {},
			takeBack: async () => YES,
			ask: async (_socket, command) => {
				asked.push(command);
				await gate;
				return answer;
			},
			quit: (_ctx, stayed) => {
				quits.push(Date.now());
				if (!state.quitHolds) stayed();
			},
			underWay: () => state.underWay,
			answer: (text) => {
				answered.push(text);
			},
		},
	);
	stops.push(() => stopFollowingLaid(ctx as never));
	const tree = join(root, "trees", "mine", "harness");
	return {
		follower,
		state,
		events,
		asked,
		quits,
		answered,
		tree,
		/** Its session asks, in the run under way, to be started on its tree. */
		asks: () => follower?.onto({ reason: "try the new mark", tree }),
		/** The run that asked ends, as the seat's follower hears it. */
		runEnds: async () => {
			state.underWay = false;
			follower?.consider(true);
			await settled();
		},
		/** Its node answers the ask it was put. */
		nodeAnswers: async () => {
			release();
			await settled();
		},
		/** A job workflow that carries at a start, `unsaid` ends not yet said. */
		jobWorkflow: (unsaid: number) => {
			stops.push(
				answerRestartCarries(events, (of) => of === SESSION),
				announceJobHost(events, {
					start: () => ({}) as never,
					pending: () => unsaid,
					running: () => [],
					holds: () => [],
				}),
			);
		},
	};
}

describe("a room's seat whose session asked for a start on a tree", () => {
	it("says one waits, to whoever asks of the session, from the ask until its node refuses", async () => {
		const room = seat(NO);
		expect(startAskedWaits(), "before the ask").toBe(false);

		expect(room.asks(), "nothing keeps it").toBeUndefined();
		expect(startAskedWaits(), "while the run that asked goes on").toBe(true);

		await room.runEnds();
		expect(room.asked, "its node is asked").toHaveLength(1);
		expect(startAskedWaits(), "while its node is asked").toBe(true);

		await room.nodeAnswers();
		await until("the session to be told", () => room.answered.length > 0);
		expect(startAskedWaits(), "refused, the session stays").toBe(false);
	});

	it("says one waits until the pi ends, once its node has said yes", async () => {
		const room = seat();
		room.asks();
		await room.runEnds();

		await room.nodeAnswers();
		await until("the seat to quit", () => room.quits.length > 0);

		expect(startAskedWaits(), "on its way out").toBe(true);
	});

	it("says none waits where its quit didn't hold", async () => {
		const room = seat();
		room.state.quitHolds = false;
		room.asks();
		await room.runEnds();

		await room.nodeAnswers();
		await until("the seat to try its quit", () => room.quits.length > 0);

		expect(startAskedWaits(), "it stays up after all").toBe(false);
	});

	it("says none waits once the ask is dropped, or its follower stops", () => {
		const dropped = seat();
		dropped.asks();
		dropped.follower?.drop();
		expect(startAskedWaits(), "dropped").toBe(false);

		const stopped = seat();
		stopped.asks();
		for (const stop of stops.splice(0)) stop();
		expect(startAskedWaits(), "its follower stopped").toBe(false);
	});

	it("keeps a job's result that would start a turn, from the end of the run that asked", async () => {
		const room = seat(NO);
		expect(
			startsAhead(room.events, SESSION),
			"with no start asked for, a result goes",
		).toBe(false);
		room.asks();

		// The job workflow hears the run end before the seat's follower does.
		expect(startsAhead(room.events, SESSION), "as the run ends").toBe(true);
		await room.runEnds();
		expect(startsAhead(room.events, SESSION), "as its node is asked").toBe(
			true,
		);

		await room.nodeAnswers();
		await until("the session to be told", () => room.answered.length > 0);
		expect(
			startsAhead(room.events, SESSION),
			"refused, the result starts its turn",
		).toBe(false);
	});

	it("is started with a job's end not yet said, which its quit writes in the log", async () => {
		const room = seat();
		room.jobWorkflow(1);
		room.asks();

		await room.runEnds();
		await room.nodeAnswers();
		await until("the seat to quit or be told", () =>
			[room.quits, room.answered].some((one) => one.length > 0),
		);

		expect(room.answered, "nothing kept it").toEqual([]);
		expect(room.asked).toEqual([
			["pi", "--session", SESSION, "--harness-tree", room.tree],
		]);
	});
});
