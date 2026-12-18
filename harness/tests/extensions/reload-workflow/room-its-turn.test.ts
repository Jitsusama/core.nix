/**
 * A room's seat whose node paces a machine's seats under a newly laid
 * harness: the first to ask is started again, and the rest are refused
 * with a mark until that one presents from a new program. A seat told
 * to wait its turn asks again a minute on, one told the lay has
 * stopped asks no more until its node lays another harness, and a
 * refusal with no mark is held ten minutes as it was.
 *
 * The seat here is a small one of its own, with only what these cases
 * read: room.test.ts holds the whole one, and is long as it is. Its
 * clock moves and its follower looks only when a case has them, so no
 * case turns on when a timer fired.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { HELD_MS } from "../../../extensions/reload-workflow/held.ts";
import { TURN_WAITS_MS } from "../../../extensions/reload-workflow/its-turn.ts";
import {
	followLaid,
	stopFollowingLaid,
} from "../../../extensions/reload-workflow/room.ts";
import {
	type BeginAgainSaid,
	beginAgainOf,
	onBeginAgainSaid,
} from "../../../lib/internal/reload/begin-again.ts";
import { spreadOf } from "../../../lib/internal/reload/follow.ts";
import type { AgainAnswer } from "../../../lib/internal/reload/laid.ts";
import { startsAhead } from "../../../lib/internal/session/restart-carries.ts";
import { roomStore } from "./room-store.ts";

const MINUTE = 60_000;
/** Longer than any case runs, so a seat looks only when it is had to. */
const NEVER_MS = 24 * 60 * MINUTE;
/** When each seat's pi began, by its own clock. */
const BEGAN = 1_000_000;
/** A spread whose place for this seat is hours off: it asks nothing at rest. */
const AT_REST = { spreadMs: 24 * 60 * MINUTE };
const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";

const YES: AgainAnswer = { ok: true, held: "hold-7" };
/** Its node's pacing: another hold went first and has no verdict yet. */
const WAITS: AgainAnswer = {
	ok: false,
	why: "kestrel: another hold starts first under the harness laid",
	lay: "waiting",
};
/** Its node's pacing: the first to go didn't come back. */
const STOPPED: AgainAnswer = {
	ok: false,
	why: "kestrel: the first hold started under the harness laid didn't come back",
	lay: "stopped",
};
/** A refusal as a node from before the mark says one. */
const BARE: AgainAnswer = {
	ok: false,
	why: "kestrel: stopped waiting on a hold, so ask again shortly",
};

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
 * A seat on a room running the harness `was` while its node's link
 * leads to `now`, its node answering each ask to start it again with
 * the next of `answers`, and the last for the rest. It holds a refusal
 * for as long as the harness itself does: no case gives it a figure.
 * With no spread it asks as its follower is made; given an hour's, it
 * asks only as a run of its own ends or when it is asked to.
 */
function seat(
	answers: readonly AgainAnswer[],
	{ spreadMs = 0, takesTree = false } = {},
) {
	const root = roomStore("room-turn-");
	made.push(root);
	const link = join(root, "node-harness");
	const lay = (name: string) => {
		rmSync(link, { force: true });
		symlinkSync(join(root, name), link);
	};
	lay("now");
	const reads = join(root, "sessions");
	const runs = join(root, "runs-in");
	mkdirSync(reads);
	mkdirSync(runs);
	const log = join(reads, "log.jsonl");
	writeFileSync(log, "{}\n");
	const clock = { at: BEGAN };
	const entries: { type: string; data: Record<string, unknown> }[] = [];
	const asked: (readonly string[])[] = [];
	const quits: number[] = [];
	const told: string[] = [];
	const said: BeginAgainSaid[] = [];
	const pi = {
		events: createEventBus(),
		appendEntry: (type: string, data: Record<string, unknown>) => {
			entries.push({ type, data });
		},
	};
	stops.push(onBeginAgainSaid(pi.events, (_ask, one) => said.push(one)));
	const ctx = {
		cwd: runs,
		hasUI: true,
		isIdle: () => true,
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
				...(takesTree ? { PI_ROOM_TAKES_HARNESS_TREE: "1" } : {}),
			},
			link,
			saysAt: join(root, "launcher-says"),
			startReads: reads,
			sitsRemoved: () => false,
			spreadMs,
			restMs: 0,
			loadedAt: 0,
			lookMs: NEVER_MS,
			now: () => clock.at,
			args: [],
			arm: () => () => {},
			takeBack: async () => YES,
			ask: async (_socket, command) => {
				asked.push(command);
				const answer = answers[Math.min(asked.length, answers.length) - 1];
				if (answer === undefined) throw new Error("no answer to give");
				return answer;
			},
			quit: () => {
				quits.push(clock.at);
			},
			tell: (text) => {
				told.push(text);
			},
			answer: () => {},
		},
	);
	stops.push(() => stopFollowingLaid(ctx as never));
	return {
		follower,
		clock,
		lay,
		/** Its follower reads its node's link, `after` since its clock's time. */
		look: async (after = 0) => {
			clock.at += after;
			follower?.consider();
			await settled();
		},
		/** A run of its own ends, `after` since its clock's time. */
		runEnds: async (after = 0) => {
			clock.at += after;
			follower?.consider(true);
			await settled();
		},
		/** Whether a job's result that would start a turn is kept back. */
		keepsResult: async () => {
			const kept = startsAhead(pi.events, SESSION);
			await settled();
			return kept;
		},
		/** The cell 85PKB2 asks it from outside to begin again. */
		askedFromOutside: async () => {
			beginAgainOf(ctx as never)?.ask({
				by: "85PKB2",
				at: new Date().toISOString(),
			});
			await settled();
		},
		asked,
		quits,
		told,
		said,
		laid: join(root, "now"),
		was: join(root, "was"),
		next: join(root, "next"),
	};
}

describe("a room's seat its node tells to wait its turn under a newly laid harness", () => {
	it("asks again a minute on, and goes when its node then says yes", async () => {
		const room = seat([WAITS, YES]);
		await room.look();
		expect(room.asked, "asked as it first looks").toHaveLength(1);

		await room.look(TURN_WAITS_MS - 1);
		expect(room.asked, "held off inside its minute").toHaveLength(1);

		await room.look(1);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toEqual([BEGAN + TURN_WAITS_MS]);
		expect(TURN_WAITS_MS, "a minute, where any other refusal holds ten").toBe(
			MINUTE,
		);
		expect(HELD_MS).toBe(10 * MINUTE);
	});

	it("keeps no job's result back while it waits", async () => {
		const room = seat([WAITS, YES]);
		await room.look();

		expect(await room.keepsResult(), "said, as it comes").toBe(false);
		room.clock.at += TURN_WAITS_MS - 1;
		expect(await room.keepsResult(), "and to its minute's end").toBe(false);
		expect(room.asked, "its node isn't asked for one").toHaveLength(1);

		room.clock.at += 1;
		expect(await room.keepsResult(), "its minute up, it goes ahead").toBe(true);
		expect(room.quits).toHaveLength(1);
	});

	it("tells its session once that another seat goes first, and that it asks again by itself", async () => {
		const room = seat([WAITS]);
		await room.look();
		await room.look(TURN_WAITS_MS);
		await room.look(TURN_WAITS_MS);

		expect(room.asked).toHaveLength(3);
		expect(room.told).toEqual([
			`Another harness is laid for this machine than this session runs: ${room.laid} is laid, ${room.was} runs. The session starts again on it by itself, on this conversation, between runs, once nothing would be lost. It stays for now: its node starts another seat of this machine on the harness laid first, so it asks again in 60 s.`,
		]);
	});

	// A run's end gave it its turn, which a wait at its node's word only
	// puts off: it doesn't then wait a place in the spread it never took.
	it("asks again a minute on though its place in the spread is later, where a run's end had it ask", async () => {
		const room = seat([WAITS, YES], AT_REST);
		expect(spreadOf(SESSION, AT_REST.spreadMs)).toBeGreaterThan(HELD_MS);
		await room.look();
		expect(room.asked, "at rest, it waits its place").toEqual([]);
		await room.runEnds();
		expect(room.asked).toHaveLength(1);

		await room.look(TURN_WAITS_MS);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toHaveLength(1);
	});

	it("goes for an ask from outside a minute on", async () => {
		const room = seat([WAITS, YES], AT_REST);
		await room.askedFromOutside();
		expect(room.asked).toHaveLength(1);
		expect(room.said.map(({ is }) => is)).toEqual(["waits"]);

		await room.look(TURN_WAITS_MS - 1);
		expect(room.asked, "held off inside its minute").toHaveLength(1);
		await room.look(1);

		expect(room.asked).toHaveLength(2);
		expect(room.said.map(({ is }) => is)).toEqual(["waits", "leaving"]);
	});
});

describe("a room's seat its node tells the lay has stopped", () => {
	it("asks no more for that harness, at a look or as a run ends, however long it stays laid", async () => {
		const room = seat([STOPPED, YES]);
		await room.look();
		expect(room.asked).toHaveLength(1);

		await room.look(HELD_MS);
		await room.runEnds(24 * 60 * MINUTE);
		await room.look();

		expect(room.asked, "its node isn't asked again").toHaveLength(1);
		expect(room.quits).toEqual([]);
	});

	it("keeps no job's result back for it", async () => {
		const room = seat([STOPPED, YES]);
		await room.look();

		room.clock.at += HELD_MS;

		expect(await room.keepsResult(), "said, as it comes").toBe(false);
		expect(room.asked).toHaveLength(1);
	});

	it("tells its session once why it stays and that it follows the next harness laid", async () => {
		const room = seat([STOPPED]);
		await room.look();
		await room.look(HELD_MS);

		expect(room.told).toEqual([
			`Another harness is laid for this machine than this session runs: ${room.laid} is laid, ${room.was} runs. This session keeps the code it runs until that changes: its node starts no seat of this machine on the harness laid, since the first it started on it didn't come back. It follows by itself once its node lays another harness, and nothing this session does brings that sooner, so carry on with the work on the code it runs.`,
		]);
	});

	it("says so where it is asked where it stands as its run ends", async () => {
		const room = seat([STOPPED]);
		await room.look();

		expect(room.follower?.atRunsEnd()).toEqual({
			laid: room.laid,
			why: "its node starts no seat of this machine on the harness laid, since the first it started on it didn't come back",
		});
	});

	it("says so to its own session's ask to be started again on the harness laid, and asks its node nothing", async () => {
		const room = seat([STOPPED, YES]);
		await room.look();

		const kept = room.follower?.onto({ reason: "to take up what is laid" });
		await room.runEnds();

		expect(kept).toBe(
			"its node starts no seat of this machine on the harness laid, since the first it started on it didn't come back",
		);
		expect(room.asked).toHaveLength(1);
	});

	it("asks for the next harness its node lays", async () => {
		const room = seat([STOPPED, YES]);
		await room.look();

		room.lay("next");
		await room.look(1);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toHaveLength(1);
	});

	it("asks for the same harness again once its node has laid another between", async () => {
		const room = seat([STOPPED, YES]);
		await room.look();
		room.lay("was");
		await room.look(1);
		expect(room.asked, "it runs what is laid").toHaveLength(1);

		room.lay("now");
		await room.look(1);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toHaveLength(1);
	});

	it("answers an ask from outside to begin again with what would satisfy it, and asks its node no more", async () => {
		const room = seat([STOPPED, YES], AT_REST);
		await room.askedFromOutside();
		expect(room.asked).toHaveLength(1);
		const stays: BeginAgainSaid = {
			is: "stays",
			why: "its node starts no seat of this machine on the harness laid, since the first it started on it didn't come back",
			mends:
				"What would satisfy it: its node laying another harness, which it then starts this session on as any other; another ask changes nothing until then",
		};
		expect(room.said).toEqual([stays]);

		room.clock.at += HELD_MS;
		await room.askedFromOutside();
		await room.look();

		expect(room.asked, "its node isn't asked again").toHaveLength(1);
		expect(room.said).toEqual([stays, stays]);
	});
});

describe("a room's seat whose node refuses it with no mark it knows", () => {
	// A node from before the mark says a sentence alone, and a seat
	// reads no sentence: this one says both words and is held as ever.
	it("holds off ten minutes, whatever the refusal's sentence says", async () => {
		const room = seat([BARE, YES]);
		await room.look();

		await room.look(TURN_WAITS_MS);
		await room.look(HELD_MS - TURN_WAITS_MS - 1);
		expect(room.asked, "held off inside its ten minutes").toHaveLength(1);
		expect(await room.keepsResult(), "no result is kept back").toBe(false);

		await room.look(1);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toEqual([BEGAN + HELD_MS]);
	});

	it("holds off ten minutes for a mark's value it doesn't know", async () => {
		const room = seat([{ ...BARE, lay: "paused" as never }, YES]);
		await room.look();

		await room.look(HELD_MS - 1);
		expect(room.asked, "held off inside its ten minutes").toHaveLength(1);
		await room.look(1);

		expect(room.asked).toHaveLength(2);
	});

	// Only a start that names no tree is paced, so a mark on any other
	// is none of its node's pacing and stops nothing.
	it("takes a mark on a start that named a tree as none, and follows the harness laid as before", async () => {
		const room = seat([STOPPED, YES], { ...AT_REST, takesTree: true });
		room.follower?.onto({ reason: "to try a tree", tree: room.next });
		await room.runEnds();
		expect(room.asked).toHaveLength(1);
		expect(room.asked[0]?.at(-1), "the start named its tree").toBe(room.next);

		await room.runEnds(HELD_MS - 1);
		expect(room.asked, "held off inside its ten minutes").toHaveLength(1);
		await room.runEnds(1);

		expect(room.asked).toHaveLength(2);
		expect(room.quits).toHaveLength(1);
	});
});
