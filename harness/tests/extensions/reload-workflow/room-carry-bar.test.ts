/**
 * A room's seat asked by a carry to start again first, by how long ago
 * its follower saw its node lay another harness than the one it runs:
 * inside the bar an install's session carries inside, it goes on the
 * code it runs; past it, and where its follower never saw that lay
 * land, it starts again first.
 *
 * The seat here is a small one of its own, with only what these cases
 * read: room.test.ts holds the whole one, and is long as it is. Its
 * follower looks only when a case has it look, so no case turns on
 * when a timer fired.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	followLaid,
	stopFollowingLaid,
} from "../../../extensions/reload-workflow/room.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import { BEHIND_FOR_MS } from "../../../lib/internal/carry/current-code.ts";
import { REST_MS } from "../../../lib/internal/reload/rest.ts";
import { startAgainOf } from "../../../lib/internal/reload/start-again.ts";

const MINUTE = 60_000;
/** Longer than any case runs, so a seat looks only when it is had to. */
const NEVER_MS = 24 * 60 * MINUTE;
/** How long after a lay a seat's look finds it, at the longest. */
const LOOK_MS = 30_000;
/** When each seat's pi began, by its own clock. */
const BEGAN = 1_000_000;
/** When its node laid the harness it lacks, a minute on. */
const LAID = BEGAN + MINUTE;
const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const NEEDED = [
	"extensions/sandbox-file-interceptor/index.ts",
	"extensions/shell-workflow/index.ts",
	"extensions/secret-scrub-interceptor/index.ts",
];

const made: string[] = [];
const stops: (() => void)[] = [];

afterEach(() => {
	for (const stop of stops.splice(0)) stop();
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/**
 * A seat at rest on a room, running the harness `was`, its node's
 * answers and its own quit stood in for. It has made no run, so
 * inside its hour only an ask starts it again. `began` says what its
 * node's link led to as its follower was made.
 */
function seat(began: "on the harness laid" | "on another") {
	const root = realpathSync(mkdtempSync(join(tmpdir(), "room-bar-")));
	made.push(root);
	for (const name of ["was", "now", "next"]) {
		for (const file of NEEDED) {
			mkdirSync(dirname(join(root, name, file)), { recursive: true });
			writeFileSync(join(root, name, file), "");
		}
	}
	// Less than a harness: none of what its launcher needs.
	mkdirSync(join(root, "short"));
	const link = join(root, "node-harness");
	const clock = { at: BEGAN, laidAt: undefined as number | undefined };
	/** Its node lays `name` at `at`, where the link's time can be read. */
	const lay = (name: string, at?: number) => {
		rmSync(link, { force: true });
		symlinkSync(join(root, name), link);
		clock.laidAt = at;
	};
	lay(began === "on another" ? "now" : "was", BEGAN);
	const reads = join(root, "sessions");
	const runs = join(root, "runs-in");
	mkdirSync(reads);
	mkdirSync(runs);
	const log = join(reads, "log.jsonl");
	writeFileSync(log, "{}\n");
	const entries: { type: string; data: Record<string, unknown> }[] = [];
	const asked: (readonly string[])[] = [];
	const quits: number[] = [];
	const pi = {
		events: createEventBus(),
		appendEntry: (type: string, data: Record<string, unknown>) => {
			entries.push({ type, data });
		},
	};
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
	/** A follower for this seat, as each runtime of its session makes one. */
	const follow = () =>
		followLaid(pi as never, ctx as never, () => ({ root: join(root, "was") }), {
			env: {
				MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
				PI_ROOM_KEEPS_SESSIONS: "1",
				PI_ROOM_BEGINS_WHERE_HELD: "1",
			},
			link,
			saysAt: join(root, "launcher-says"),
			startReads: reads,
			sitsRemoved: () => false,
			spreadMs: 0,
			restMs: REST_MS,
			loadedAt: BEGAN,
			laidAt: () => clock.laidAt,
			lookMs: NEVER_MS,
			now: () => clock.at,
			args: [],
			arm: () => () => {},
			takeBack: async () => ({ ok: true, held: "hold-7" }),
			ask: async (_socket, command) => {
				asked.push(command);
				return { ok: true, held: "hold-7" };
			},
			quit: () => {
				quits.push(clock.at);
			},
		});
	const followers = [follow()];
	stops.push(() => stopFollowingLaid(ctx as never));
	return {
		clock,
		lay,
		/** Its node takes its link away, as between two lays. */
		unlay: () => rmSync(link, { force: true }),
		/** Its session's next runtime makes a follower of its own. */
		followAnew: () => {
			followers.push(follow());
		},
		/** Its follower reads its node's link, `after` since its clock's time. */
		look: (after = 0) => {
			clock.at += after;
			followers.at(-1)?.consider();
		},
		/** A carry's ask to start again first, `before` what it leaves. */
		now: (before?: () => void) =>
			startAgainOf(ctx as never)?.now(before) ??
			Promise.resolve("nothing answers" as const),
		/** Each start again its log says it went for. */
		starts: () => entries.filter((entry) => entry.type === RESTARTING_ENTRY),
		asked,
		quits,
	};
}

describe("a room's seat asked by a carry to start again first", () => {
	it("goes on the code it runs where a look saw its node lay another inside the bar", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID;
		room.look(LOOK_MS);
		// As the move of 17 December found one: 2.6 minutes behind.
		room.clock.at = LAID + 2.6 * MINUTE;
		let ran = false;

		const answer = await room.now(() => {
			ran = true;
		});

		expect(answer, "with no why: it goes as it is").toEqual({
			leaving: false,
		});
		expect(ran, "what the carry gave a start to find isn't left").toBe(false);
		expect(room.asked, "its node isn't asked").toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.starts(), "and its log says nothing of a start").toEqual([]);
	});

	it("goes on the code it runs where the ask is the first to see the lay", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID + 10_000;

		expect(await room.now()).toEqual({ leaving: false });
		expect(room.quits).toEqual([]);
	});

	it("goes on the code it runs at the bar itself, as an install's session does", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID;
		room.look(LOOK_MS);
		room.clock.at = LAID + BEHIND_FOR_MS;

		expect(await room.now()).toEqual({ leaving: false });
		expect(room.quits).toEqual([]);
	});

	it("starts again first past the bar, counted from the link's time and not its look's", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID;
		room.look(LOOK_MS);
		// Past the bar since the lay, inside it since the look.
		room.clock.at = LAID + BEHIND_FOR_MS + 1;

		const answer = await room.now();

		expect(answer).toEqual({ leaving: true });
		expect(room.quits, "it quits as parked").toHaveLength(1);
		expect(room.starts(), "and its log says it went").toHaveLength(1);
	});

	it("counts from the first lay it lacks, whatever was laid since", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID;
		room.look(LOOK_MS);
		// A second lay a minute before the ask: the link's time is its own.
		room.clock.at = LAID + BEHIND_FOR_MS;
		room.lay("next", room.clock.at);
		room.look(LOOK_MS);
		room.clock.at = LAID + BEHIND_FOR_MS + MINUTE;

		const answer = await room.now();

		expect(answer, "its code was left past the bar ago").toEqual({
			leaving: true,
		});
	});

	it.each([
		[
			"leads to less than a harness",
			(room: ReturnType<typeof seat>) =>
				room.lay("short", LAID + 2 * BEHIND_FOR_MS),
		],
		["is gone", (room: ReturnType<typeof seat>) => room.unlay()],
	])(
		"keeps the lay it lacks through a look whose link %s",
		async (_how, breaks) => {
			const room = seat("on the harness laid");
			room.lay("now", LAID);
			room.clock.at = LAID;
			room.look(LOOK_MS);
			room.clock.at = LAID + 2 * BEHIND_FOR_MS;
			breaks(room);
			room.look(LOOK_MS);
			// And a whole one is laid a minute before the ask.
			room.lay("next", room.clock.at);
			room.look(LOOK_MS);
			room.clock.at += MINUTE;

			const answer = await room.now();

			expect(answer, "its code was left long past the bar").toEqual({
				leaving: true,
			});
		},
	);

	it("is inside the bar again once it runs what was laid and its node lays anew", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID;
		room.look(LOOK_MS);
		// Its node lays the one it runs again, long after, and then another.
		room.clock.at = LAID + 2 * BEHIND_FOR_MS;
		room.lay("was", room.clock.at);
		room.look(LOOK_MS);
		room.lay("next", room.clock.at);
		room.look(LOOK_MS);
		room.clock.at += MINUTE;

		expect(await room.now()).toEqual({ leaving: false });
	});
});

describe("a room's seat whose lag its follower can't read", () => {
	it("starts again first where its follower never saw it on the harness laid", async () => {
		// A pi begun on another harness than the one laid: the link's
		// time, a minute old, is only the latest its code was left.
		const room = seat("on another");
		room.clock.at = BEGAN + MINUTE;

		const answer = await room.now();

		expect(answer).toEqual({ leaving: true });
		expect(room.quits).toHaveLength(1);
	});

	it("starts again first though a look of that follower found its link gone, and then a new lay", async () => {
		const room = seat("on another");
		room.unlay();
		room.look(LOOK_MS);
		room.lay("next", room.clock.at);
		room.look(LOOK_MS);
		room.clock.at += MINUTE;

		expect(await room.now(), "a link gone is no seat seen on it").toEqual({
			leaving: true,
		});
	});

	it("starts again first where a follower made anew forgot what the last one saw", async () => {
		const room = seat("on the harness laid");
		room.lay("now", LAID);
		room.clock.at = LAID + MINUTE;
		// As a reload in place makes one, on the code the seat ran before.
		room.followAnew();

		expect(await room.now()).toEqual({ leaving: true });
	});

	it("starts again first where the link's own time can't be read", async () => {
		const room = seat("on the harness laid");
		room.lay("now", undefined);
		room.clock.at = LAID + MINUTE;

		expect(await room.now()).toEqual({ leaving: true });
	});

	it("starts again first where the link's time alone is past the bar", async () => {
		const room = seat("on another");
		room.clock.at = BEGAN + BEHIND_FOR_MS + 1;

		expect(await room.now()).toEqual({ leaving: true });
	});
});
