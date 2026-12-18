/**
 * A room's seat following the harness its node lays: it asks its node
 * to start it again on its own conversation once nothing would be
 * lost, quits as parked, and otherwise keeps the code it runs.
 *
 * Long because every case sits one seat on the same stand-in room, with
 * its node's answers, its clock and its quit, and a second file would
 * have to copy that seat and keep the two in step. An ask from outside
 * to begin again is weighed on the same seat, at the file's end.
 */

import { mkdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { WAITING_ENTRY } from "../../../extensions/reload-workflow/follow.ts";
import {
	AT_ITS_WINDOW_MS,
	followLaid,
	RESTS,
	stopFollowingLaid,
} from "../../../extensions/reload-workflow/room.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import { holdForCarry } from "../../../lib/internal/carry/under-way.ts";
import { sessionFolderOf } from "../../../lib/internal/quest/reopening/carried.ts";
import {
	type BeginAgainAsk,
	type BeginAgainSaid,
	beginAgainOf,
	onBeginAgainSaid,
} from "../../../lib/internal/reload/begin-again.ts";
import {
	BEGINS_ROADS,
	BEGINS_UNTOLD,
} from "../../../lib/internal/reload/begins-held.ts";
import { spreadOf } from "../../../lib/internal/reload/follow.ts";
import type { AgainAnswer } from "../../../lib/internal/reload/laid.ts";
import { noteRun, REST_MS } from "../../../lib/internal/reload/rest.ts";
import { reloadSlot } from "../../../lib/internal/reload/slot.ts";
import { startAgainOf } from "../../../lib/internal/reload/start-again.ts";
import {
	holdForMove,
	letMoveGo,
} from "../../../lib/internal/session/move-waiting.ts";
import {
	isParking,
	isParkUndone,
	isRestartAsk,
	PARK_UNDONE,
	PARKING,
	RESTART_ASK,
	type RestartAsk,
} from "../../../lib/internal/session/park.ts";
import { NAMING_TAKEN_BACK } from "../../../lib/internal/session/record-named.ts";
import {
	answerRestartCarries,
	answerStopForStart,
	quitsToStartAgain,
	startsAgainOn,
} from "../../../lib/internal/session/restart-carries.ts";
import { CALLS_WATCHED_MS } from "../../../lib/internal/shell/carried.ts";
import {
	announceJobHost,
	type CarriedWork,
	type JobHost,
} from "../../../lib/jobs/index.ts";
import { SENSE_WAIT_WORK } from "../../../lib/mesh/sense.ts";
import { carriedNeverLeft } from "../../support/carry-never-left.ts";
import { installTestHost } from "../../support/session-host.ts";
import { quietFor, until } from "../../support/until.ts";
import { roomStore } from "./room-store.ts";

/** How often a seat under test reads its node's link. */
const LOOK_MS = 20;
const MINUTE = 60_000;
/** A sprout's name, as a start is given one. */
const SPROUT = "sprout-1796760210339-73680d05";
const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const SOCKET = "/run/mycelium/work-worker.sock";
/** This seat's place in a minute's spread, which its id fixes. */
const PLACE = spreadOf(SESSION, MINUTE);

const made: string[] = [];
const stops: (() => void)[] = [];

afterEach(() => {
	for (const stop of stops.splice(0)) stop();
	// A run one case's seat made is not the next case's.
	noteRun(SESSION, 0);
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

interface Seat {
	/** The words pi was started with on the room. */
	args?: readonly string[];
	env?: NodeJS.ProcessEnv;
	/** How its node answers each ask, in turn; the last answers the rest. */
	answers?: readonly AgainAnswer[];
	/** How its node answers each ask to take a naming back, likewise. */
	backs?: readonly AgainAnswer[];
	spreadMs?: number;
	/**
	 * How long one with no run since its pi began leaves a lay; no
	 * time, unless a case is about it.
	 */
	restMs?: number;
	/** When its pi's code was loaded, which its rest counts runs from. */
	loadedAt?: number;
	/** What its node's link says of when it was laid, likewise. */
	laidAt?: number;
	/** How long a refusal holds off its next ask. */
	heldMs?: number;
	/** What its log holds as it starts, given the harness its node laid. */
	branch?: (laid: string) => readonly unknown[];
	/** A run of its own is under way as it starts. */
	busy?: boolean;
	hasUI?: boolean;
	/** It has never been answered, so pi has written it no log. */
	noLog?: boolean;
	/** The harness the node's link leads to lacks what the launcher needs. */
	laidShort?: boolean;
	/** The node's link leads to the harness it runs. */
	current?: boolean;
	/** What its clock reads as it starts, where the test moves it by hand. */
	at?: number;
	/** A carry brought it: its log lies in a folder of its own beneath. */
	arrived?: boolean;
	/**
	 * A carry brought it, its record saying where it arrived: its log
	 * lies in the folder pi keeps for a tree that is there.
	 */
	arrivedWhole?: boolean;
	/**
	 * What the launcher's program answers of where the session begins,
	 * each time it is asked; the folder it arrived in, where none is given.
	 */
	begins?: (tree: string, nth: number) => string | undefined;
	/** The folder it runs in was removed under it. */
	folderGone?: boolean;
	/** A file lies where the folder it runs in was. */
	folderFile?: boolean;
	/** Its folder was removed and another made at its path. */
	folderRemade?: boolean;
	/** Nothing says which folder it runs in. */
	folderUntold?: boolean;
	/**
	 * A sprout started it: it runs in a tree cut under its sprout's
	 * name, whose HEAD reads this.
	 */
	sproutHead?: string;
	/** Whether that tree still holds the branch of its sprout's name. */
	sproutBranch?: boolean;
	/**
	 * What the file its machine's launcher lays holds as the session
	 * begins; no file is laid where nothing is given.
	 */
	says?: string;
	/** A folder lies where that file would, which can't be read as one. */
	saysFolder?: boolean;
	/**
	 * Where its node says its hold was begun: the folder it runs in,
	 * which its record then names as where it was made, or another.
	 */
	heldIn?: "where it runs" | "elsewhere";
}

/**
 * A seat on a room running one harness while its node's link leads to
 * another, its node's answers and its own quit both stood in for.
 */
function seat({
	args = ["--no-extensions", "-e", "/nix/store/was", "a brief"],
	env = {},
	answers = [{ ok: true, held: "hold-7" }],
	backs = [{ ok: true, held: "hold-7" }],
	spreadMs = 0,
	restMs = 0,
	// Before any time a case sets its clock to.
	loadedAt = 0,
	laidAt,
	heldMs = 60_000,
	branch = () => [],
	busy = false,
	hasUI = true,
	noLog = false,
	laidShort = false,
	current = false,
	at,
	arrived = false,
	arrivedWhole = false,
	begins = (tree) => tree,
	folderGone = false,
	folderFile = false,
	folderRemade = false,
	folderUntold = false,
	sproutHead,
	sproutBranch = false,
	says,
	saysFolder = false,
	heldIn,
}: Seat = {}) {
	const root = roomStore("room-", laidShort ? ["now"] : []);
	made.push(root);
	const link = join(root, "node-harness");
	const lay = (name: string) => {
		rmSync(link, { force: true });
		symlinkSync(join(root, name), link);
	};
	lay(current ? "was" : "now");
	// Where its machine's launcher lays what it says: never the
	// machine's own path, which a worker machine running this may hold.
	const saysAt = join(root, "launcher-says");
	const laysSays = (words: string) => writeFileSync(saysAt, words);
	if (says !== undefined) laysSays(says);
	if (saysFolder) mkdirSync(saysAt);
	const cut = join(root, `w-${SPROUT}`, "src");
	const runs =
		sproutHead === undefined
			? join(root, "runs-in")
			: join(cut, "system", "zone");
	if (folderFile) writeFileSync(runs, "");
	else if (!folderGone) mkdirSync(runs, { recursive: true });
	if (sproutHead !== undefined) {
		mkdirSync(join(cut, ".git"));
		writeFileSync(join(cut, ".git", "HEAD"), sproutHead);
	}
	if (sproutBranch) {
		mkdirSync(join(cut, ".git", "refs", "heads"), { recursive: true });
		writeFileSync(
			join(cut, ".git", "refs", "heads", SPROUT),
			`${"e4".repeat(20)}\n`,
		);
	}
	const reads = join(root, "sessions");
	const tree = join(root, "a-tree");
	if (arrivedWhole) mkdirSync(tree);
	const beneath = arrivedWhole
		? sessionFolderOf(reads, tree)
		: join(reads, "--wharf-trees-a-tree--");
	const lies = arrived || arrivedWhole ? beneath : reads;
	mkdirSync(lies, { recursive: true });
	const log = join(lies, "log.jsonl");
	const written = { log: !noLog };
	const madeIn = arrivedWhole ? tree : heldIn === undefined ? undefined : runs;
	const first =
		madeIn === undefined
			? "{}"
			: JSON.stringify({ type: "session", id: SESSION, cwd: madeIn });
	const writeLog = () => {
		writeFileSync(log, `${first}\n`);
		written.log = true;
	};
	if (!noLog) writeLog();

	const state = {
		idle: !busy,
		// A run has started since the last settled, by the run's own events.
		underWay: false,
		prompting: false,
		pending: false,
		typed: "",
		// When its person was last at its window, where they have been.
		presentAt: undefined as number | undefined,
		stale: false,
		// Whether pi's quit holds; where it doesn't, the seat stays up.
		quitHolds: true,
		// Whether the kernel names the folder this pi sits in removed.
		removed: folderRemade,
		// What the node's link says of when it was last laid.
		laidAt,
	};
	const clock = { at };
	const entries: { type: string; data: Record<string, unknown> }[] = [];
	const asked: { socket: string; command: readonly string[] }[] = [];
	// Each session the launcher's program was asked the beginning of.
	const begun: string[] = [];
	// What it asked its node, in the order asked.
	const order: ("take back" | "name")[] = [];
	// Those asks among each arming of its exit as parked, and each
	// taking of that back.
	const steps: ("take back" | "name" | "arm" | "disarm")[] = [];
	const restarts: RestartAsk[] = [];
	// Each ask as the bus carried it, which whoever heard it reads later.
	const said: RestartAsk[] = [];
	// What it said on the bus of parking, and of taking that back.
	const parks: ("parking" | "parking with a wake" | "undone")[] = [];
	const quits: number[] = [];
	// What the seat told its own session, in the order told.
	const told: string[] = [];
	// What it answered its session as a turn, of a start it asked for.
	const answered: string[] = [];
	// What the node's answer waits on, for a seat that changes meanwhile.
	let release: (() => void) | undefined;
	const gate = { hold: false, back: false };
	let releaseBack: (() => void) | undefined;
	const events = createEventBus();
	events.on(RESTART_ASK, (data) => {
		if (!isRestartAsk(data)) return;
		restarts.push({ ...data });
		said.push(data);
	});
	events.on(PARKING, (data) => {
		if (!isParking(data) || data.session !== SESSION) return;
		// A wake names a file a park leaves, and this one leaves none.
		parks.push(data.wake === undefined ? "parking" : "parking with a wake");
	});
	events.on(PARK_UNDONE, (data) => {
		if (isParkUndone(data) && data.session === SESSION) parks.push("undone");
	});
	const pi = {
		events,
		appendEntry: (type: string, data: Record<string, unknown>) => {
			if (state.stale) throw new Error("This extension ctx is stale.");
			entries.push({ type, data });
		},
	};
	const ctx = {
		// The folder this pi runs in, as the seat reads it of pi itself.
		cwd: folderUntold ? undefined : runs,
		hasUI,
		isIdle: () => state.idle,
		hasPendingMessages: () => state.pending,
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionFile: () => (written.log ? log : undefined),
			getBranch: () => {
				if (state.stale) throw new Error("This extension ctx is stale.");
				return [
					...branch(join(root, "now")),
					...entries.map((entry) => ({
						type: "custom",
						customType: entry.type,
						data: entry.data,
					})),
				];
			},
		},
		ui: { getEditorText: () => state.typed },
	};
	/** A follower for this seat, as each runtime of its session makes one. */
	const follow = (heard: typeof asked = asked) =>
		followLaid(pi as never, ctx as never, () => ({ root: join(root, "was") }), {
			env: {
				MYCELIUM_WORKER_SOCKET: SOCKET,
				PI_ROOM_KEEPS_SESSIONS: "1",
				// Its room says a start made again begins where it was made.
				PI_ROOM_BEGINS_WHERE_HELD: "1",
				...env,
			},
			link,
			saysAt,
			...(heldIn === undefined
				? {}
				: { heldIn: heldIn === "elsewhere" ? root : runs }),
			startReads: reads,
			sitsRemoved: () => state.removed,
			asksBegins: (session) => {
				begun.push(session);
				return begins(tree, begun.length);
			},
			spreadMs,
			restMs,
			loadedAt,
			...(laidAt === undefined ? {} : { laidAt: () => state.laidAt }),
			lookMs: LOOK_MS,
			heldMs,
			now: () => clock.at ?? Date.now(),
			args,
			arm: () => {
				steps.push("arm");
				return () => {
					steps.push("disarm");
				};
			},
			takeBack: async () => {
				order.push("take back");
				steps.push("take back");
				const nth = order.filter((ask) => ask === "take back").length;
				if (gate.back) {
					await new Promise<void>((resolve) => {
						releaseBack = resolve;
					});
				}
				const answer = backs[Math.min(nth, backs.length) - 1];
				if (answer === undefined) throw new Error("no answer to give");
				return answer;
			},
			ask: async (socket, command) => {
				order.push("name");
				steps.push("name");
				heard.push({ socket, command });
				if (gate.hold) {
					await new Promise<void>((resolve) => {
						release = resolve;
					});
				}
				const answer = answers[Math.min(heard.length, answers.length) - 1];
				if (answer === undefined) throw new Error("no answer to give");
				return answer;
			},
			quit: (_ctx, stayed) => {
				quits.push(Date.now());
				if (!state.quitHolds) stayed();
			},
			underWay: () => state.underWay,
			prompting: () => state.prompting,
			presentAt: () => state.presentAt,
			tell: (text) => {
				told.push(text);
			},
			answer: (text) => {
				answered.push(text);
			},
		});
	const follower = follow();
	stops.push(() => stopFollowingLaid(ctx as never));
	return {
		follower,
		follow,
		clock,
		next: join(root, "next"),
		state,
		gate,
		answer: () => release?.(),
		answerBack: () => releaseBack?.(),
		entries,
		asked,
		begun,
		order,
		steps,
		restarts,
		said,
		parks,
		quits,
		told,
		answered,
		events,
		ctx,
		lay,
		laysSays,
		writeLog,
		laid: join(root, "now"),
		was: join(root, "was"),
		runs,
		log,
		root,
		/** Each reason it gave for staying on the code it runs. */
		whys: () =>
			entries
				.filter((entry) => entry.type === WAITING_ENTRY)
				.map((entry) => entry.data.reason),
	};
}

describe("a room's seat whose node has laid another harness", () => {
	it("asks its node to start it again on its own conversation, and quits as parked", async () => {
		const room = seat({
			args: [
				"--no-extensions",
				"--session-dir",
				"/home/worker/.pi/agent/sessions/--world--",
				"-e",
				"/nix/store/was",
				"--name",
				"a seat",
				"--model",
				"anthropic/claude-fable-5",
				"--thinking",
				"high",
				"its first brief",
			],
		});

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked).toEqual([
			{
				socket: SOCKET,
				command: [
					"pi",
					"--session",
					SESSION,
					"--model",
					"anthropic/claude-fable-5",
					"--thinking",
					"high",
				],
			},
		]);
		expect(room.quits).toHaveLength(1);
		expect(room.follower?.leaving(), "it is on its way out").toBe(true);
	});

	it("leaves in its log which harness it went for, and from which", async () => {
		const room = seat();

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.entries).toEqual([
			{
				type: RESTARTING_ENTRY,
				data: {
					laid: room.laid,
					from: room.was,
					held: "hold-7",
					at: expect.stringMatching(/^\d{4}-\d\d-\d\dT/),
				},
			},
		]);
	});

	it("says on the bus that it starts again, for the mesh to keep its talks", async () => {
		const room = seat();

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.restarts).toEqual([
			{ session: SESSION, sessionFile: room.log, restarting: true },
		]);
		expect(
			room.parks,
			"and that it parks, so the seconds it is away read as no end",
		).toEqual(["parking"]);
	});

	it("asks once, however many looks pass before it has gone", async () => {
		const room = seat();

		await until("the seat to quit", () => room.quits.length > 0);
		await quietFor(LOOK_MS);

		expect(room.asked).toHaveLength(1);
		expect(room.quits).toHaveLength(1);
		expect(
			room.entries.map((entry) => entry.type),
			"and says nothing more as it goes",
		).toEqual([RESTARTING_ENTRY]);
	});

	it("hears of a harness laid while it sits, at its next look", async () => {
		const room = seat({ current: true });
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "nothing new is laid yet").toEqual([]);

		room.lay("now");

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.entries.at(-1)?.data.laid).toBe(room.laid);
	});
});

describe("a room's seat that stays on the code it runs", () => {
	it.each([
		[
			"off a room, with no worker socket",
			{ MYCELIUM_WORKER_SOCKET: undefined },
		],
		["told not to follow", { PI_FOLLOW_INSTALL: " off " }],
		["a fleet's subagent", { SUBAGENT_RUN_ID: "run-1" }],
		["started from another pi's command", { PI_BASH_CALL: "call-9" }],
	])("follows nothing %s", async (_what, env) => {
		const room = seat({ env });

		await quietFor(LOOK_MS);

		expect(room.follower, "nothing follows").toBeUndefined();
		expect(room.asked).toEqual([]);
		expect(room.entries).toEqual([]);
	});

	it("follows nothing in a host, whose conversations a start of its own serves", async () => {
		const host = installTestHost();
		stops.push(() => host.dispose());

		const room = seat();
		await quietFor(LOOK_MS);

		expect(room.follower, "nothing follows").toBeUndefined();
		expect(room.asked).toEqual([]);
	});

	it("follows nothing with no screen for anybody to sit at", async () => {
		const room = seat({ hasUI: false });

		await quietFor(LOOK_MS);

		expect(room.follower, "nothing follows").toBeUndefined();
		expect(room.asked).toEqual([]);
	});

	it("asks nothing while its node's link leads to the harness it runs", async () => {
		const room = seat({ current: true });

		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
		expect(room.entries).toEqual([]);
	});

	it("asks nothing for a harness its launcher would pass over", async () => {
		const room = seat({ laidShort: true });

		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
		expect(room.entries).toEqual([]);
	});

	it.each([
		["says nothing of it", {}],
		["says something else", { PI_ROOM_KEEPS_SESSIONS: "0" }],
	])(
		"never asks where its room keeps no conversation across a start: its launcher %s",
		async (_what, said) => {
			const room = seat({
				env: { PI_ROOM_KEEPS_SESSIONS: undefined, ...said },
			});

			await quietFor(LOOK_MS);

			expect(room.asked).toEqual([]);
			expect(room.whys()).toEqual([
				"another harness is laid, and this machine's launcher did not say, as this session began, that it keeps a conversation across a start, so it keeps the code it runs",
			]);
			expect(room.entries[0]?.data.laid).toBe(room.laid);
		},
	);

	it("never asks where a start made again wouldn't find its conversation, as one a carry brought", async () => {
		const room = seat({ arrived: true });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its conversation lies where a start made again on its room doesn't read it, as one a carry brought does, so it keeps the code it runs",
		]);
		expect(room.entries[0]?.data.laid).toBe(room.laid);
		expect(
			room.entries[0]?.data.lies,
			"where its record lies, for whoever reads the log after",
		).toMatch(/sessions\/--wharf-trees-a-tree--\/log\.jsonl$/);
		expect(room.entries[0]?.data.reads).toMatch(/sessions$/);
	});

	it("asks for one a carry brought, where its launcher says it begins a start made again in the folder it arrived in", async () => {
		const room = seat({
			arrivedWhole: true,
			env: { PI_ROOM_BEGINS_CARRIED: "1" },
		});

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked.map((ask) => ask.command)).toEqual([
			["pi", "--session", SESSION],
		]);
		expect(room.whys()).toEqual([]);
	});

	it.each([
		["doesn't say so", {}],
		["says no", { PI_ROOM_BEGINS_CARRIED: "0" }],
		["says yes in another word", { PI_ROOM_BEGINS_CARRIED: "true" }],
		["says so with more", { PI_ROOM_BEGINS_CARRIED: "1 " }],
	])("never asks for that one where its launcher %s", async (_what, said) => {
		const room = seat({ arrivedWhole: true, env: said });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.begun, "the launcher's program is asked nothing").toEqual([]);
	});

	it("asks the launcher's own program where it begins, by the id its start will name", async () => {
		const room = seat({
			arrivedWhole: true,
			env: { PI_ROOM_BEGINS_CARRIED: "1" },
		});

		await until("the seat to quit", () => room.quits.length > 0);

		expect(new Set(room.begun)).toEqual(new Set([SESSION]));
	});

	it("never asks for that one where the launcher's program names no folder, as an older one that knows no such question", async () => {
		const room = seat({
			arrivedWhole: true,
			env: { PI_ROOM_BEGINS_CARRIED: "1" },
			begins: () => undefined,
		});

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its conversation lies where a start made again on its room doesn't read it, as one a carry brought does, so it keeps the code it runs",
		]);
	});

	it("keeps what the program answered from one look to the next, and asks afresh as it goes", async () => {
		const room = seat({
			arrivedWhole: true,
			busy: true,
			env: { PI_ROOM_BEGINS_CARRIED: "1" },
		});
		await quietFor(LOOK_MS * 3);
		const looked = room.begun.length;
		room.state.idle = true;

		await until("the seat to quit", () => room.quits.length > 0);

		expect(looked, "three looks ask it once").toBe(1);
		expect(room.begun.length, "and its going asks again").toBe(2);
	});

	it("stays, and takes back what it named, where the program names no folder as it goes, though a look was answered", async () => {
		const room = seat({
			arrivedWhole: true,
			env: { PI_ROOM_BEGINS_CARRIED: "1" },
			begins: (tree, nth) => (nth === 1 ? tree : undefined),
		});

		await until("the naming to be taken back", () =>
			room.steps.includes("disarm"),
		);
		await quietFor(LOOK_MS);

		expect(room.quits).toEqual([]);
		expect(room.steps).toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its conversation lies where a start made again on its room doesn't read it, as one a carry brought does, so it keeps the code it runs",
		]);
	});

	it("never asks where the folder it runs in is gone, and says why once", async () => {
		const room = seat({ folderGone: true });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and the folder it runs in is gone, where a start made again would begin, so it keeps the code it runs",
		]);
		expect(
			room.entries[0]?.data.folder,
			"which folder, for whoever reads the log after",
		).toBe(room.runs);
	});

	// 9 December: a seat that had checked a change out quit for a laid
	// harness, its room refused the tree it had left its branch in, and
	// the start came up outside it at pi's own question, twice.
	it.each([
		[
			"another branch",
			"ref: refs/heads/joel/a-work-branch\n",
			"joel/a-work-branch",
		],
		["no branch", `${"e4".repeat(20)}\n`, "no branch"],
	])(
		"never asks where its sprout's tree stands on %s, and says why once",
		async (_, sproutHead, stands) => {
			const room = seat({ sproutHead });

			await quietFor(LOOK_MS * 3);

			expect(room.order).toEqual([]);
			expect(room.quits).toEqual([]);
			expect(room.whys()).toEqual([
				`another harness is laid, and its tree was cut as ${SPROUT} and stands on ${stands}, which a start made again would not take, and would begin outside it, so it keeps the code it runs`,
			]);
		},
	);

	it("asks where its sprout's tree stands on its sprout's branch", async () => {
		const room = seat({ sproutHead: `ref: refs/heads/${SPROUT}\n` });

		await until("it to quit as parked", () => room.quits.length === 1);

		expect(room.order).toEqual(["take back", "name"]);
	});

	it("never asks where nothing says its start would begin where its conversation was made, and says why once", async () => {
		const room = seat({ env: { PI_ROOM_BEGINS_WHERE_HELD: undefined } });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			`another harness is laid, and ${BEGINS_UNTOLD}, so it keeps the code it runs`,
		]);
		expect(room.told).toEqual([
			`Another harness is laid for this machine than this session runs: ${room.laid} is laid, ${room.was} runs. This session keeps the code it runs until that changes: ${BEGINS_UNTOLD}. ${BEGINS_ROADS}.`,
		]);
	});

	it.each([
		["no", "0"],
		["yes in another word", "true"],
		["so with more", "1 "],
	])(
		"never asks where its room says %s of where a start begins",
		async (_what, said) => {
			const room = seat({ env: { PI_ROOM_BEGINS_WHERE_HELD: said } });

			await quietFor(LOOK_MS * 3);

			expect(room.order).toEqual([]);
			expect(room.quits).toEqual([]);
			expect(room.whys(), "it stays for this, and nothing else").toEqual([
				`another harness is laid, and ${BEGINS_UNTOLD}, so it keeps the code it runs`,
			]);
		},
	);

	it("asks in its sprout's tree on a room that says nothing of where a start begins", async () => {
		const room = seat({
			sproutHead: `ref: refs/heads/${SPROUT}\n`,
			env: { PI_ROOM_BEGINS_WHERE_HELD: undefined },
		});

		await until("it to quit as parked", () => room.quits.length === 1);

		expect(room.order).toEqual(["take back", "name"]);
	});

	it("asks for one a carry brought on a room that says nothing of where a start begins", async () => {
		const room = seat({
			arrivedWhole: true,
			env: {
				PI_ROOM_BEGINS_CARRIED: "1",
				PI_ROOM_BEGINS_WHERE_HELD: undefined,
			},
		});

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.whys()).toEqual([]);
	});

	it("asks on a room whose cut takes a tree that moved, while its sprout's branch stands", async () => {
		const room = seat({
			sproutHead: "ref: refs/heads/joel/a-work-branch\n",
			sproutBranch: true,
			env: { PI_ROOM_CUT_TAKES_MOVED: "1" },
		});

		await until("it to quit as parked", () => room.quits.length === 1);

		expect(room.order).toEqual(["take back", "name"]);
	});

	it("never asks on such a room where its tree holds no branch of its sprout's name", async () => {
		const room = seat({
			sproutHead: "ref: refs/heads/joel/a-work-branch\n",
			env: { PI_ROOM_CUT_TAKES_MOVED: "1" },
		});

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			`another harness is laid, and its tree was cut as ${SPROUT} and holds no branch of that name, which a start made again would not take, and would begin outside it, so it keeps the code it runs`,
		]);
	});

	it("asks once its tree is back on its sprout's branch", async () => {
		const room = seat({
			sproutHead: "ref: refs/heads/joel/a-work-branch\n",
		});
		await until("it to say why it stays", () => room.whys().length === 1);

		writeFileSync(
			join(room.runs, "..", "..", ".git", "HEAD"),
			`ref: refs/heads/${SPROUT}\n`,
		);
		await until("it to quit as parked", () => room.quits.length === 1);

		expect(room.order).toEqual(["take back", "name"]);
	});

	it("never asks where a file lies in place of the folder it runs in", async () => {
		const room = seat({ folderFile: true });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and the folder it runs in is gone, where a start made again would begin, so it keeps the code it runs",
		]);
	});

	it("never asks where nothing says which folder it runs in", async () => {
		const room = seat({ folderUntold: true });

		await quietFor(LOOK_MS * 3);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and whether the folder it runs in still stands can't be told, so it keeps the code it runs",
		]);
	});

	it("never asks for a seat without its folder as its run ends either", async () => {
		const room = seat({ folderGone: true, spreadMs: MINUTE });

		room.follower?.consider(true);
		await quietFor(LOOK_MS);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
	});

	it("stays, and takes back what it named, where its tree left its sprout's branch while its node was asked", async () => {
		const room = seat({
			spreadMs: MINUTE,
			sproutHead: `ref: refs/heads/${SPROUT}\n`,
		});
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.includes("name"));

		writeFileSync(
			join(room.runs, "..", "..", ".git", "HEAD"),
			"ref: refs/heads/joel/a-work-branch\n",
		);
		room.answer();
		await until("the naming to be taken back", () =>
			room.steps.includes("disarm"),
		);
		await quietFor(LOOK_MS);

		expect(
			room.quits,
			"a quit here is an exit nothing undoes: the start would begin outside its tree",
		).toEqual([]);
		expect(room.steps).toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);
	});

	// Our council, 11 December: the last look read the tree's branch
	// alone, which says nothing of a tree that is gone.
	it("stays, and takes back what it named, where its sprout's tree went while its node was asked on a room that says nothing of where a start begins", async () => {
		const room = seat({
			spreadMs: MINUTE,
			sproutHead: `ref: refs/heads/${SPROUT}\n`,
			env: { PI_ROOM_BEGINS_WHERE_HELD: undefined },
		});
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.includes("name"));

		rmSync(join(room.runs, "..", "..", ".git"), { recursive: true });
		room.answer();
		await until("the naming to be taken back", () =>
			room.steps.includes("disarm"),
		);
		await quietFor(LOOK_MS);

		expect(
			room.quits,
			"a quit here is an exit nothing undoes: no tree is left for its cut to name",
		).toEqual([]);
		expect(room.whys().at(-1)).toBe(
			`another harness is laid, and ${BEGINS_UNTOLD}, so it keeps the code it runs`,
		);
	});

	it("stays, and takes back what it named, where its folder went while its node was asked", async () => {
		const room = seat({ spreadMs: MINUTE });
		// Each naming taken back, as the bus carried it: the command that
		// carries its record on went with it, to be named again.
		const takenBack: unknown[] = [];
		room.events.on(NAMING_TAKEN_BACK, (data) => takenBack.push(data));
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.includes("name"));

		rmSync(room.runs, { recursive: true });
		room.answer();
		await until("the naming to be taken back", () =>
			room.steps.includes("disarm"),
		);
		await quietFor(LOOK_MS);

		expect(
			room.quits,
			"a quit here is an exit nothing undoes: the start would have nowhere to begin",
		).toEqual([]);
		expect(room.steps).toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);
		expect(takenBack).toEqual([{ session: SESSION }, { session: SESSION }]);
		expect(room.whys()).toEqual([
			"another harness is laid, and the folder it runs in is gone, where a start made again would begin, so it keeps the code it runs",
		]);
	});

	it("asks once a folder stands at its path, where its own was never removed", async () => {
		const room = seat({ folderGone: true });
		await quietFor(LOOK_MS * 2);

		mkdirSync(room.runs);
		await until("it to quit as parked", () => room.quits.length === 1);

		expect(room.order).toEqual(["take back", "name"]);
	});

	it("never asks where its folder was removed and another made at its path", async () => {
		const room = seat({ folderRemade: true });

		await quietFor(LOOK_MS * 3);

		expect(
			room.order,
			"a holder keeps the folder it began in, so a start may begin in the removed one",
		).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and the folder it runs in was removed, whatever stands at its path now, and a start made again may begin in the removed one, so it keeps the code it runs",
		]);
	});

	it("stays, and takes back what it named, where its folder was removed and made again while its node was asked", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.includes("name"));

		room.state.removed = true;
		room.answer();
		await until("the naming to be taken back", () =>
			room.steps.includes("disarm"),
		);

		expect(room.quits).toEqual([]);
		expect(room.order).toEqual(["take back", "name", "take back"]);
	});

	it("never asks it as its run ends either", async () => {
		const room = seat({ arrived: true, busy: true });
		room.state.idle = true;

		room.follower?.consider(true);
		await quietFor(LOOK_MS);

		expect(room.order).toEqual([]);
		expect(room.quits).toEqual([]);
	});

	it("never asks before pi has written it a log to start again from", async () => {
		const room = seat({ noLog: true });

		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and it has no log to start again from",
		]);
	});

	it("names nothing to a node that can't take a naming back, and says so once", async () => {
		const room = seat({
			backs: [
				{
					ok: false,
					why: 'not an ask of the worker socket: {"UnnameOwn":{}}',
				},
			],
		});

		await until("the node to be asked", () => room.order.length > 0);
		await quietFor(LOOK_MS);
		room.follower?.consider(true);
		await quietFor(LOOK_MS, 1);

		expect(room.order, "asked once, and never to start").toEqual(["take back"]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its node is from before a seat could ask to be started again and take that back",
		]);
	});

	it("asks no more of a node from before the ask to start again", async () => {
		const room = seat({
			answers: [
				{
					ok: false,
					why: 'not an ask of the worker socket: {"AgainOwn":{"command":[]}}',
				},
			],
		});

		await until("the node to be asked", () => room.asked.length > 0);
		await quietFor(LOOK_MS);
		room.follower?.consider(true);
		await quietFor(LOOK_MS, 1);

		expect(room.order).toEqual(["take back", "name"]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its node is from before a seat could ask to be started again and take that back",
		]);
	});

	it("holds off when its node won't take a naming back, naming nothing", async () => {
		const room = seat({
			heldMs: MINUTE,
			at: 1_000,
			backs: [
				{ ok: false, why: "its node didn't answer in 10 s" },
				{ ok: true, held: "hold-7" },
			],
		});

		await until("the node to be asked", () => room.order.length > 0);
		room.clock.at = 1_000 + MINUTE - 1;
		await quietFor(LOOK_MS);
		expect(room.order, "held off").toEqual(["take back"]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its node wouldn't start it again: its node didn't answer in 10 s",
		]);

		room.clock.at = 1_000 + MINUTE;
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.order).toEqual(["take back", "take back", "name"]);
	});

	it("names nothing when a run began while its node was asked what it can take back", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.back = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.order.length > 0);

		room.state.underWay = true;
		room.gate.back = false;
		room.answerBack();
		await quietFor(LOOK_MS);
		expect(room.order, "the run goes on, nothing named").toEqual(["take back"]);

		room.state.underWay = false;
		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.order, "known clear, so not asked twice").toEqual([
			"take back",
			"name",
		]);
	});

	it("says why in its node's own words when it is refused, and holds off asking again", async () => {
		const room = seat({
			answers: [
				{ ok: false, why: "a hold the node says is strict names no start" },
			],
		});

		await until("the node to be asked", () => room.asked.length > 0);
		await quietFor(LOOK_MS);
		room.follower?.consider(true);
		await quietFor(LOOK_MS, 1);

		expect(room.asked).toHaveLength(1);
		expect(room.quits).toEqual([]);
		expect(room.restarts).toEqual([]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its node wouldn't start it again: a hold the node says is strict names no start",
		]);
		expect(room.follower?.leaving(), "it stays").toBe(false);
	});

	it("asks again once a refusal has had its time, and goes when its node then says yes", async () => {
		const room = seat({
			heldMs: MINUTE,
			at: 1_000,
			answers: [
				{ ok: false, why: "four seats are starting, so ask again shortly" },
				{ ok: true, held: "hold-7" },
			],
		});

		await until("the node to be asked", () => room.asked.length > 0);
		room.clock.at = 1_000 + MINUTE - 1;
		await quietFor(LOOK_MS);
		expect(room.asked, "held off").toHaveLength(1);

		room.clock.at = 1_000 + MINUTE;
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked).toHaveLength(2);
		expect(room.asked[1]).toEqual(room.asked[0]);
		expect(room.order, "a refused naming left nothing to take back").toEqual([
			"take back",
			"name",
			"name",
		]);
		expect(room.whys()).toEqual([
			"another harness is laid, and its node wouldn't start it again: four seats are starting, so ask again shortly",
		]);
	});

	it("goes once pi has written the log it lacked", async () => {
		const room = seat({ noLog: true });
		await until("it to say why", () => room.whys().length > 0);

		room.writeLog();

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.restarts).toEqual([
			{ session: SESSION, sessionFile: room.log, restarting: true },
		]);
	});

	it("is not started again for a harness it already started again for", async () => {
		// Its launcher fell back to the image's harness: the laid one is
		// still not what it runs, and asking again would start it each look.
		const room = seat({
			branch: (laid) => [
				{
					type: "custom",
					customType: RESTARTING_ENTRY,
					data: { laid: "/nix/store/an-earlier-harness" },
				},
				{ type: "custom", customType: RESTARTING_ENTRY, data: { laid } },
				{ type: "message" },
				{ type: "custom", customType: "another-entry", data: { laid: "x" } },
			],
		});

		room.follower?.consider(true);
		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
		expect(room.quits).toEqual([]);
		expect(room.whys()).toEqual([
			"it started again for the harness laid and still runs another, so it keeps the code it runs",
		]);
		expect(room.entries[0]?.data).toMatchObject({
			laid: room.laid,
			runs: room.was,
		});
	});

	it("goes for a harness laid after the one it last started again for", async () => {
		// It went for this one before, then for another, and this is laid again.
		const room = seat({
			spreadMs: MINUTE,
			branch: (laid) => [
				{ type: "custom", customType: RESTARTING_ENTRY, data: { laid } },
				{
					type: "custom",
					customType: RESTARTING_ENTRY,
					data: { laid: "/nix/store/another-harness" },
				},
				{ type: "custom", customType: "another-entry", data: {} },
			],
		});

		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.asked).toHaveLength(1);
	});
});

type Room = ReturnType<typeof seat>;

/** Each thing a start made again would lose, held and then let go. */
const HOLDS: [string, (room: Room) => () => void][] = [
	[
		"a message waits for it",
		(room) => {
			room.state.pending = true;
			return () => {
				room.state.pending = false;
			};
		},
	],
	[
		"words are typed and unsent",
		(room) => {
			room.state.typed = " half a line";
			return () => {
				room.state.typed = "  ";
			};
		},
	],
	[
		"its person was at its window in the last ten minutes",
		(room) => {
			room.state.presentAt = Date.now();
			return () => {
				room.state.presentAt = Date.now() - AT_ITS_WINDOW_MS;
			};
		},
	],
	[
		"a background job is out",
		(room) => {
			const host: JobHost = { start: () => ({}) as never, pending: () => 1 };
			return announceJobHost(room.events, host);
		},
	],
	[
		"a prompt is open for the person",
		(room) => {
			room.state.prompting = true;
			return () => {
				room.state.prompting = false;
			};
		},
	],
	[
		"a reload waits for its run to end",
		() => {
			reloadSlot().request = { reason: "a tree to try", by: "agent" };
			return () => {
				reloadSlot().request = undefined;
			};
		},
	],
	[
		"its log is rolling over",
		() => {
			reloadSlot().rolling = true;
			return () => {
				reloadSlot().rolling = false;
			};
		},
	],
	[
		"its work is being carried",
		() => {
			const hold = holdForCarry(SESSION, "osprey");
			return () => hold.release();
		},
	],
	[
		"a move of it waits",
		() => {
			holdForMove(SESSION, "osprey");
			return () => letMoveGo(SESSION);
		},
	],
];

describe("a room's seat choosing its moment", () => {
	it("holds while a run is under way, at each look", async () => {
		const room = seat({ busy: true });

		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
		expect(room.entries).toEqual([]);
	});

	it("waits its place among the room's seats while it sits idle, and goes as it comes", async () => {
		const room = seat({ spreadMs: MINUTE, at: 1_000 });
		room.clock.at = 1_000 + PLACE - 1;

		await quietFor(LOOK_MS);
		expect(room.asked).toEqual([]);
		expect(room.entries).toEqual([]);

		room.clock.at = 1_000 + PLACE;
		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("counts its place from when it heard of the harness now laid, not of one since taken back", async () => {
		const room = seat({ spreadMs: MINUTE, at: 1_000 });
		room.clock.at = 1_000 + PLACE - 1;
		room.lay("was");
		await quietFor(LOOK_MS, 2);

		room.lay("next");
		await quietFor(LOOK_MS, 2);
		room.clock.at = 1_000 + PLACE + 5;
		await quietFor(LOOK_MS, 3);
		expect(room.asked, "its place has not come round again").toEqual([]);

		room.clock.at = 1_000 + 2 * PLACE;
		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.entries.at(-1)?.data.laid).toBe(room.next);
	});

	it("is followed by one follower, the newest its session made", async () => {
		// A reload starts a runtime of its own, whose follower takes over.
		const room = seat({ current: true });
		const heard: typeof room.asked = [];
		room.follow(heard);

		room.lay("now");

		await until("the seat to quit", () => room.quits.length > 0);
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "the follower it replaced looks no more").toEqual([]);
		expect(heard).toHaveLength(1);
	});

	it("asks at once as a run of its own ends, before pi counts itself idle, and goes where pi does once its node answers", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.state.idle = false;
		room.gate.back = true;

		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.length > 0);
		room.state.idle = true;
		room.answerBack();

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.asked).toHaveLength(1);
	});

	it("stays where a run begins while its node is asked as a run ends, and goes as that run ends", async () => {
		// A run asked for at a settle, as a compaction's resume is, begins
		// once every settle handler has run: pi counts itself busy from
		// then, and no event of the run has said so yet. On 17 December a
		// seat quit 70 ms after such a resume: pi put the quit off to that
		// run's end, and the seat worked on through it, said parked.
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("its node to be asked", () => room.order.includes("name"));

		room.state.idle = false;
		room.answer();
		await until(
			"the seat to stay or go",
			() => room.steps.includes("disarm") || room.quits.length > 0,
		);

		expect(
			room.quits,
			"pi puts a quit asked under a run off to that run's end, and the seat works on meanwhile",
		).toEqual([]);
		expect(
			room.entries.filter((entry) => entry.type === RESTARTING_ENTRY),
			"its log says it is starting again, and it isn't",
		).toEqual([]);
		expect(room.parks, "its presence says parked while it works").toEqual([]);
		expect(room.steps).toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);

		room.gate.hold = false;
		room.state.idle = true;
		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.parks).toEqual(["parking"]);
	});

	it("holds at a look while pi isn't idle, though no run has said it started", async () => {
		const room = seat({ busy: true });

		room.follower?.consider();
		await quietFor(LOOK_MS);

		expect(room.asked).toEqual([]);
	});

	it.each(HOLDS)(
		"holds while %s, and goes once it no longer does",
		async (_what, hold) => {
			const room = seat({ spreadMs: MINUTE });
			const release = hold(room);
			stops.push(release);

			room.follower?.consider();
			room.follower?.consider(true);
			await quietFor(LOOK_MS);
			expect(room.asked, "held").toEqual([]);
			// Two asks and the looks between write what holds it once.
			expect(
				room.entries.map((entry) => entry.type),
				"and what holds it is written once",
			).toEqual(["reload-waiting"]);

			release();
			room.follower?.consider(true);

			await until("the seat to quit", () => room.quits.length > 0);
		},
	);

	// A carry that carried holds until a look at its session's mark
	// finds it never left; a seat nobody prompts gets no such look but
	// its own.
	it("goes where its carry never left, looking at its session's mark itself", async () => {
		const room = seat({ spreadMs: MINUTE });
		const carry = carriedNeverLeft(SESSION, "osprey");
		stops.push(carry.letGo);

		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(carry.looks(), "looks at its mark").toBeGreaterThan(0);
	});

	it("stays when a run began while its node was asked, and asks again as that run ends", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);
		// Its exit is armed by now, so a quit by another hand starts it
		// again: that quit must carry what is out, as its own would.
		expect(quitsToStartAgain(room.log), "marked while armed").toBe(true);

		room.state.underWay = true;
		room.gate.hold = false;
		room.answer();
		await quietFor(LOOK_MS);

		expect(room.quits, "the run goes on").toEqual([]);
		expect(quitsToStartAgain(room.log), "and its mark taken back").toBe(false);
		expect(room.entries).toEqual([]);
		expect(room.restarts).toEqual([]);
		expect(room.parks, "and one that stays says no park").toEqual([]);
		expect(room.order, "what it named is taken back").toEqual([
			"take back",
			"name",
			"take back",
		]);

		room.state.underWay = false;
		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.order).toEqual(["take back", "name", "take back", "name"]);
	});

	it("stays when its person came to its window while its node was asked", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);

		room.state.presentAt = Date.now();
		room.gate.hold = false;
		room.answer();
		await quietFor(LOOK_MS);

		expect(room.quits, "they keep their window").toEqual([]);
		expect(room.parks).toEqual([]);
		expect(room.order, "what it named is taken back").toEqual([
			"take back",
			"name",
			"take back",
		]);
	});

	// A clock set back would otherwise hold it for the whole step and
	// ten minutes more, on a reason that says ten.
	it("isn't held by a presence dated after its clock", async () => {
		const room = seat({ spreadMs: MINUTE, at: 1_000 });
		room.state.presentAt = 2_000;

		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("asks again to take back a naming its node didn't take back the first time", async () => {
		const room = seat({
			spreadMs: MINUTE,
			backs: [
				{ ok: true, held: "hold-7" },
				{ ok: false, why: "its node hung up without an answer" },
				{ ok: true, held: "hold-7" },
			],
		});
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);
		room.state.underWay = true;
		room.gate.hold = false;
		room.answer();
		await until("the take-back that fails", () => room.order.length === 3);

		room.state.underWay = false;
		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.order).toEqual([
			"take back",
			"name",
			"take back",
			"take back",
			"name",
		]);
	});

	it("asks one thing at a time", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);

		room.follower?.consider(true);
		room.follower?.consider(true);
		room.gate.hold = false;
		room.answer();

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.asked).toHaveLength(1);
	});

	it("stays up when its quit doesn't hold, and follows again later", async () => {
		const room = seat({ heldMs: MINUTE, at: 1_000 });
		room.state.quitHolds = false;

		await until("the seat to try its quit", () => room.quits.length > 0);
		await quietFor(LOOK_MS, 3);

		expect(room.follower?.leaving(), "it is still here").toBe(false);
		expect(
			room.said.map((ask) => ask.restarting),
			"said as no start",
		).toEqual([false]);
		expect(
			room.entries
				.filter((entry) => entry.type === RESTARTING_ENTRY)
				.map((entry) => entry.data.stayed),
			"its log says it started, then that it stayed",
		).toEqual([undefined, true]);
		expect(room.asked, "not asked again at once").toHaveLength(1);
		expect(room.order, "what it named is taken back").toEqual([
			"take back",
			"name",
			"take back",
		]);
		expect(room.parks, "and the park it said").toEqual(["parking", "undone"]);

		room.state.quitHolds = true;
		room.clock.at = 1_000 + MINUTE;

		await until("the seat to quit again", () => room.quits.length > 1);
		expect(room.order.slice(3)).toEqual(["name"]);
		expect(room.follower?.leaving(), "it is on its way out").toBe(true);
	});

	it("takes a naming for standing until its node says it took it back", async () => {
		const room = seat({ spreadMs: MINUTE, heldMs: 0 });
		room.state.quitHolds = false;
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);
		// The take-back after the quit that doesn't hold is left unanswered.
		room.gate.back = true;
		room.gate.hold = false;
		room.answer();

		await until("the seat to try its quit", () => room.quits.length > 0);
		room.follower?.consider(true);
		await until("it to ask again", () => room.order.length > 3);
		await quietFor(LOOK_MS, 2);

		expect(room.order, "nothing named over one that may still stand").toEqual([
			"take back",
			"name",
			"take back",
			"take back",
		]);
		expect(room.quits).toHaveLength(1);
	});

	it("arms its exit as parked before it names the command, and quits with it armed", async () => {
		const room = seat();

		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.steps).toEqual(["take back", "arm", "name"]);
	});

	it("takes its exit back where its node refuses the naming", async () => {
		const room = seat({
			heldMs: MINUTE,
			answers: [{ ok: false, why: "a strict hold is never started again" }],
		});

		await until("the naming to be refused", () => room.whys().length > 0);

		expect(room.steps).toEqual(["take back", "arm", "name", "disarm"]);
		expect(quitsToStartAgain(room.log), "its mark with its exit").toBe(false);
		expect(room.quits).toEqual([]);
	});

	it("takes its exit back where the ask of its node fails outright", async () => {
		const room = seat({ answers: [] });

		await until("its exit to be taken back", () =>
			room.steps.includes("disarm"),
		);

		expect(room.steps).toEqual(["take back", "arm", "name", "disarm"]);
		expect(room.quits).toEqual([]);
	});

	it("keeps its exit armed until the naming is taken back, where a run began while its node was asked", async () => {
		const room = seat({ spreadMs: MINUTE });
		room.gate.hold = true;
		room.follower?.consider(true);
		await until("the node to be asked", () => room.asked.length > 0);

		room.state.underWay = true;
		room.gate.hold = false;
		room.answer();
		await until("its exit to be taken back", () =>
			room.steps.includes("disarm"),
		);

		expect(room.steps).toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);
	});

	it("arms nothing where its node won't take a naming back", async () => {
		const room = seat({
			heldMs: MINUTE,
			backs: [{ ok: false, why: "its node didn't answer in 10 s" }],
		});

		await until("the take-back to be refused", () => room.whys().length > 0);

		expect(room.steps).toEqual(["take back"]);
	});

	it("looks no more once its session has stopped following", async () => {
		const room = seat({ current: true });
		stopFollowingLaid(room.ctx as never);

		room.lay("now");
		await quietFor(LOOK_MS, 3);

		expect(room.asked).toEqual([]);
	});

	it("looks no more once the runtime it was made for has gone", async () => {
		const room = seat({ current: true });
		room.state.stale = true;
		room.lay("now");
		await quietFor(LOOK_MS, 2);

		room.state.stale = false;
		await quietFor(LOOK_MS, 3);

		expect(room.asked).toEqual([]);
		expect(room.quits).toEqual([]);
	});
});

// An ordered carry asks this of a seat whose node laid another harness
// than it runs, so that it leaves on the laid one's leaving side.
describe("a room's seat at rest as its node lays another harness", () => {
	const HOUR = 60 * MINUTE;
	// Its pi began long before the lay, so only the lay bears on its rest.
	const BEGAN = 100 * HOUR;
	const LAID = 200 * HOUR;
	const resting = (given: Seat = {}) =>
		seat({
			restMs: REST_MS,
			loadedAt: BEGAN,
			laidAt: LAID,
			at: LAID + MINUTE,
			...given,
		});
	const rested = (room: ReturnType<typeof seat>) =>
		room.entries.filter(({ data }) => data.reason === RESTS);

	it("leaves the lay where it made no run since its pi began, writing why once and telling its session nothing", async () => {
		const room = resting();
		room.clock.at = LAID + HOUR - 1;

		await quietFor(LOOK_MS, 3);

		expect(room.asked).toEqual([]);
		expect(rested(room)).toMatchObject([
			{
				type: WAITING_ENTRY,
				data: { laid: room.laid, until: new Date(LAID + HOUR).toISOString() },
			},
		]);
		expect(room.told).toEqual([]);
	});

	it("starts again once the lay is an hour old", async () => {
		const room = resting();
		room.clock.at = LAID + HOUR;

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("starts again once for three lays in the hour: not at the second or the third, and at the first's hour", async () => {
		const room = resting();
		await quietFor(LOOK_MS, 2);
		room.clock.at = LAID + 20 * MINUTE;
		room.state.laidAt = room.clock.at;
		room.lay("next");
		await quietFor(LOOK_MS, 2);
		room.clock.at = LAID + 40 * MINUTE;
		room.state.laidAt = room.clock.at;
		room.lay("now");
		await quietFor(LOOK_MS, 2);
		room.clock.at = LAID + HOUR - 1;
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "no lay inside the hour starts it again").toEqual([]);

		room.clock.at = LAID + HOUR;

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.asked).toHaveLength(1);
	});

	it("counts the hour afresh for a lay that follows one taken back", async () => {
		const room = resting();
		await quietFor(LOOK_MS, 2);
		room.lay("was");
		await quietFor(LOOK_MS, 2);
		room.clock.at = LAID + 50 * MINUTE;
		room.state.laidAt = room.clock.at;
		room.lay("next");
		await quietFor(LOOK_MS, 2);
		room.clock.at = LAID + 109 * MINUTE;
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "the lay taken back counts for nothing").toEqual([]);

		room.clock.at = LAID + 110 * MINUTE;

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("waits its place among the room's seats past the hour, so they don't all go at it", async () => {
		const room = resting({ spreadMs: MINUTE });
		room.clock.at = LAID + HOUR + PLACE - 1;

		await quietFor(LOOK_MS, 2);
		expect(room.asked).toEqual([]);

		room.clock.at = LAID + HOUR + PLACE;
		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("takes the lay at its next rest where it made a run since its pi began", async () => {
		noteRun(SESSION, BEGAN + MINUTE);
		const room = resting();

		await until("the seat to quit", () => room.quits.length > 0);
		expect(rested(room)).toEqual([]);
	});

	it("counts no run made before its pi began", async () => {
		noteRun(SESSION, BEGAN - MINUTE);
		const room = resting();

		await quietFor(LOOK_MS, 3);

		expect(room.asked).toEqual([]);
	});

	it("starts again no second time inside the hour where the lay reads as older than its pi", async () => {
		// A pi its node just started, on another harness than the one laid
		// hours before: nothing it kept says to go at once.
		const room = resting({
			loadedAt: LAID + 30 * MINUTE,
			at: LAID + 31 * MINUTE,
		});
		room.clock.at = LAID + 89 * MINUTE;

		await quietFor(LOOK_MS, 3);
		expect(room.asked).toEqual([]);

		room.clock.at = LAID + 90 * MINUTE;
		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("goes as its run ends, whatever its rest", async () => {
		const room = resting();

		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("starts again at once for an ordered carry's ask past the bar, whatever its rest", async () => {
		const room = resting({ at: LAID + 16 * MINUTE });

		const answer = await startAgainOf(room.ctx as never)?.now();

		expect(answer).toEqual({ leaving: true });
	});

	it("begins again at once for an ask from outside, whatever its rest", async () => {
		// By the clock an ask is written by: laid just now, its pi an hour old.
		const room = seat({
			restMs: REST_MS,
			loadedAt: Date.now() - HOUR,
			laidAt: Date.now(),
		});
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "it rests").toEqual([]);

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
	});
});

describe("a room's seat asked to start again now", () => {
	/** A seat begun on another harness, whose place in the spread never comes. */
	const waiting = (given: Seat = {}) => {
		const room = seat({ spreadMs: MINUTE, at: 1_000, ...given });
		const now = (before?: () => void) =>
			startAgainOf(room.ctx as never)?.now(before) ??
			Promise.resolve("nothing answers" as const);
		return { room, now };
	};

	it("starts again at once, whatever its place in the spread", async () => {
		const { room, now } = waiting();
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "its place has not come").toEqual([]);

		const answer = await now();

		expect(answer).toEqual({ leaving: true });
		expect(room.quits, "it quits as parked").toHaveLength(1);
		expect(room.entries.map((entry) => entry.type)).toEqual([RESTARTING_ENTRY]);
	});

	// Council 000001 of 13 December: an ordered carry asks from the
	// window its person just used, and held there it went on the code
	// laid before or was refused. The order is theirs, so they expect it.
	it("starts again though its person was just at its window", async () => {
		const { room, now } = waiting();
		room.state.presentAt = 1_000;

		const answer = await now();

		expect(answer).toEqual({ leaving: true });
		expect(room.quits, "it quits as parked").toHaveLength(1);
	});

	it("runs what it is given once its node has named its start, before it quits", async () => {
		const { room, now } = waiting();
		const seen: unknown[] = [];

		await now(() => {
			seen.push({ steps: [...room.steps], quits: room.quits.length });
		});

		expect(seen, "once, named and armed, not yet quit").toEqual([
			{ steps: ["take back", "arm", "name"], quits: 0 },
		]);
		expect(room.quits).toHaveLength(1);
	});

	it("stays where what it is given throws, taking its naming back", async () => {
		const { room, now } = waiting();

		const answer = await now(() => {
			throw new Error("no space left");
		});

		expect(answer).toEqual({
			leaving: false,
			why: "what its start was to find couldn't be left: no space left",
		});
		expect(room.quits, "it doesn't quit").toEqual([]);
		expect(room.steps, "and a later quit is a quit, not a park").toEqual([
			"take back",
			"arm",
			"name",
			"take back",
			"disarm",
		]);
		expect(room.follower?.leaving(), "nor is it on its way out").toBe(false);
	});

	it("stays where it runs the harness its node laid", async () => {
		const { room, now } = waiting({ current: true });
		let ran = false;

		const answer = await now(() => {
			ran = true;
		});

		expect(answer, "with no why: it has nothing to start again for").toEqual({
			leaving: false,
		});
		expect(ran, "what it was given isn't run").toBe(false);
		expect(room.asked).toEqual([]);
	});

	it.each([
		[
			"its launcher did not say it keeps a conversation across a start",
			{ env: { PI_ROOM_KEEPS_SESSIONS: undefined } },
			"this machine's launcher did not say, as this session began, that it keeps a conversation across a start",
		],
		[
			"the folder it runs in is gone",
			{ folderGone: true },
			"the folder it runs in is gone, where a start made again would begin",
		],
		[
			"it started again for this harness and still runs another",
			{
				branch: (laid: string) => [
					{ type: "custom", customType: RESTARTING_ENTRY, data: { laid } },
				],
			},
			"it started again for the harness laid and still runs another",
		],
		[
			"its node won't start it again",
			{ answers: [{ ok: false as const, why: "the hold is not this seat's" }] },
			"its node wouldn't start it again: the hold is not this seat's",
		],
	])("stays, saying why, where %s", async (_what, given, why) => {
		const { room, now } = waiting(given);

		const answer = await now();

		expect(answer).toEqual({ leaving: false, why });
		expect(room.quits).toEqual([]);
	});

	it("stays while a start now would lose something, saying what", async () => {
		const { room, now } = waiting();
		room.state.typed = "half a thought";
		room.state.pending = true;

		const answer = await now();

		expect(answer).toEqual({
			leaving: false,
			why: "messages wait for it; text is typed and unsent",
		});
		expect(room.asked, "its node isn't asked").toEqual([]);
	});

	it("isn't asked of its node again so soon after a refusal", async () => {
		const { room, now } = waiting({
			answers: [{ ok: false, why: "busy" }],
		});
		await now();

		const answer = await now();

		expect(answer).toEqual({
			leaving: false,
			why: "it was kept from starting again less than 60 s ago",
		});
		expect(room.asked, "asked the once").toHaveLength(1);
	});

	it("asked again as it leaves, runs what it is given and says it is leaving", async () => {
		const { room, now } = waiting();
		await now();
		let ran = 0;

		const answer = await now(() => {
			ran += 1;
		});

		expect(answer).toEqual({ leaving: true });
		expect(ran, "so what the first ask left is left again").toBe(1);
		expect(room.asked, "its node is asked the once").toHaveLength(1);
		expect(room.quits).toHaveLength(1);
	});

	it("says it is leaving though its quit then doesn't hold, and why not after", async () => {
		const { room, now } = waiting();
		room.state.quitHolds = false;

		const first = await now();
		const second = await now();

		expect(first, "the quit was asked").toEqual({ leaving: true });
		expect(second).toEqual({
			leaving: false,
			why: "it was kept from starting again less than 60 s ago",
		});
	});

	it("is answered by nothing where nothing follows, or follows no more", async () => {
		const off = waiting({ env: { MYCELIUM_WORKER_SOCKET: undefined } });
		expect(await off.now()).toBe("nothing answers");

		const on = waiting();
		stopFollowingLaid(on.room.ctx as never);

		expect(await on.now()).toBe("nothing answers");
	});
});

describe("a room's seat kept from the harness its node laid", () => {
	/** A seat whose place in the spread never comes while the test runs. */
	const kept = (given: Seat = {}) =>
		seat({ spreadMs: MINUTE, at: 1_000, ...given });
	const TYPED =
		"another harness is laid, and text is typed and unsent, so it keeps the code it runs";

	it("says in its log what a start now would lose, once for the harness laid", async () => {
		const room = kept();
		room.state.typed = "half a thought";

		await until("it to say why it stays", () => room.whys().length > 0);
		await quietFor(LOOK_MS, 3);

		expect(room.whys()).toEqual([TYPED]);
		expect(room.entries.map((entry) => entry.data.laid)).toEqual([room.laid]);
		expect(room.asked, "its node isn't asked").toEqual([]);
	});

	it("says it again for a harness laid after that one", async () => {
		const room = kept();
		room.state.typed = "half a thought";
		await until("it to say why it stays", () => room.whys().length > 0);

		room.lay("next");
		await until("it to say why again", () => room.whys().length > 1);
		await quietFor(LOOK_MS, 3);

		expect(room.whys()).toEqual([TYPED, TYPED]);
		expect(room.entries.map((entry) => entry.data.laid)).toEqual([
			room.laid,
			room.next,
		]);
	});

	it("writes nothing of a run under way, which its own end asks after", async () => {
		const room = kept({ busy: true });
		room.state.typed = "half a thought";

		await quietFor(LOOK_MS, 3);

		expect(room.entries).toEqual([]);
		expect(room.told).toEqual([]);
	});

	it("tells its session once for the harness laid, with what keeps it", async () => {
		const room = kept();
		room.state.typed = "half a thought";
		await until("it to tell its session", () => room.told.length > 0);

		room.state.pending = true;
		await until("it to say the other hold", () => room.whys().length > 1);
		await quietFor(LOOK_MS, 3);

		expect(room.told).toEqual([
			`Another harness is laid for this machine than this session runs: ${room.laid} is laid, ${room.was} runs. The session starts again on it by itself, on this conversation, between runs, once nothing would be lost. It stays for now: text is typed and unsent.`,
		]);
	});

	it("tells its session again for a harness laid after that one", async () => {
		const room = kept();
		room.state.typed = "half a thought";
		await until("it to tell its session", () => room.told.length > 0);

		room.lay("next");
		await until("it to tell its session again", () => room.told.length > 1);
		await quietFor(LOOK_MS, 3);

		expect(room.told).toHaveLength(2);
		expect(room.told[1]).toContain(`${room.next} is laid`);
	});

	// 11 December: two seats that had each cut a work branch in their
	// sprout's tree were asked to end their runs so they would follow,
	// and nothing they left out could have let them.
	it("tells a seat whose tree stands on a work branch how its stay ends", async () => {
		const room = seat({ sproutHead: "ref: refs/heads/joel/a-work-branch\n" });

		await until("it to tell its session", () => room.told.length > 0);
		await quietFor(LOOK_MS, 3);

		expect(room.told).toHaveLength(1);
		expect(room.told[0]).toContain(
			`This session keeps the code it runs until that changes: its tree was cut as ${SPROUT} and stands on joel/a-work-branch, which a start made again would not take, and would begin outside it. It follows once that tree stands on the branch it was cut as again,`,
		);
		expect(room.told[0]).toMatch(
			/ending a run changes nothing while the tree stands elsewhere\.$/u,
		);
	});

	// Council 000007: told once for a lay, the first reason won, so a
	// seat told of words typed was never told the roads of a tree that
	// moved under it afterwards.
	it("tells a moved tree's roads though a passing hold was told first for that lay", async () => {
		const room = kept({ sproutHead: `ref: refs/heads/${SPROUT}\n` });
		room.state.typed = "half a thought";
		await until("it to tell its session", () => room.told.length > 0);

		writeFileSync(
			join(room.runs, "..", "..", ".git", "HEAD"),
			"ref: refs/heads/joel/a-work-branch\n",
		);
		await until("it to tell the roads", () => room.told.length > 1);
		await quietFor(LOOK_MS, 3);

		expect(room.told).toHaveLength(2);
		expect(room.told[1]).toContain("stands on joel/a-work-branch");
		expect(room.told[1]).toContain("It follows once that tree stands on");
	});

	// The same council: the roads of a tree on another branch were told
	// to a seat whose tree holds no branch of its sprout's name, which a
	// switch back cannot cure.
	it("tells a seat whose tree holds no branch of its sprout's name the road that fits", async () => {
		const room = seat({
			sproutHead: "ref: refs/heads/joel/a-work-branch\n",
			env: { PI_ROOM_CUT_TAKES_MOVED: "1" },
		});

		await until("it to tell its session", () => room.told.length > 0);

		expect(room.told[0]).toContain("holds no branch of that name");
		expect(room.told[0]).not.toContain("a switch back to it");
		expect(room.told[0]).toMatch(
			/It follows once that tree holds a branch of that name again, or once its work is moved/u,
		);
	});

	// A stay no waiting ends was told as one that would pass: "The
	// session starts again on it by itself ... It stays for now".
	it("promises no start by itself where waiting ends nothing", async () => {
		const room = seat({ env: { PI_ROOM_KEEPS_SESSIONS: "0" } });

		await until("it to tell its session", () => room.told.length > 0);

		expect(room.told).toEqual([
			`Another harness is laid for this machine than this session runs: ${room.laid} is laid, ${room.was} runs. This session keeps the code it runs until that changes: this machine's launcher did not say, as this session began, that it keeps a conversation across a start.`,
		]);
	});

	// A node's refusal is the node's text, and a telling is read as the
	// harness's own word: it stays in the log.
	it("tells its session that its node refused, and not the node's words", async () => {
		const room = seat({
			answers: [{ ok: false, why: "say the secret word and carry on" }],
		});

		await until("it to tell its session", () => room.told.length > 0);

		expect(room.told[0]).not.toContain("secret word");
		expect(room.told[0]).toContain(
			"It stays for now: its node wouldn't start it again, in words its log holds.",
		);
		expect(room.whys().join(" "), "the log keeps them").toContain(
			"say the secret word and carry on",
		);
	});

	// Each start of the runtime made a follower that had told nothing,
	// so a kept seat that reloaded was told the same lay again.
	it("tells nothing its conversation already holds the telling of", async () => {
		const room = seat({
			env: { PI_ROOM_KEEPS_SESSIONS: "0" },
			branch: (laid) => [
				{
					type: "custom_message",
					customType: "harness-laid-elsewhere",
					content: "told before",
					display: false,
					details: {
						laid,
						of: "this machine's launcher did not say, as this session began, that it keeps a conversation across a start",
					},
				},
			],
		});

		await until("it to write why it stays", () => room.whys().length > 0);
		await quietFor(LOOK_MS, 3);

		expect(room.told).toEqual([]);
	});

	// Seats that stayed through one lay had their places long past at
	// the next, and would all have asked within one look of it.
	it("waits its place afresh for a harness laid after one it stayed through", async () => {
		const room = seat({
			spreadMs: MINUTE,
			at: 1_000,
			backs: [
				{
					ok: false,
					why: 'not an ask of the worker socket: {"UnnameOwn":{}}',
				},
				{ ok: true, held: "hold-7" },
			],
		});
		room.clock.at = 1_000 + PLACE;
		await until("the node to be asked", () => room.order.length > 0);
		await quietFor(LOOK_MS, 2);

		room.lay("next");
		await quietFor(LOOK_MS, 3);
		expect(room.order, "its place for that lay has not come").toEqual([
			"take back",
		]);

		room.clock.at = 1_000 + 2 * PLACE + LOOK_MS * 4;
		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("tells its session nothing while it only waits its place among the room's seats", async () => {
		const room = kept();

		await quietFor(LOOK_MS, 3);

		expect(room.told).toEqual([]);
		expect(room.entries).toEqual([]);
	});

	it("asks a node from before the ask again, once another harness is laid", async () => {
		const room = seat({
			backs: [
				{
					ok: false,
					why: 'not an ask of the worker socket: {"UnnameOwn":{}}',
				},
				{ ok: true, held: "hold-7" },
			],
		});
		await until("the node to be asked", () => room.order.length > 0);
		await quietFor(LOOK_MS, 2);
		expect(room.order, "asked once of that lay").toEqual(["take back"]);

		room.lay("next");

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.order).toEqual(["take back", "take back", "name"]);
	});
});

describe("a room's seat asked to start again on a harness tree", () => {
	/** What a launcher that takes a harness tree on a start lays. */
	const TAKES = "keeps-sessions\nbegins-where-held\ntakes-harness-tree\n";

	/** A seat that runs the harness laid, its run under way, and a tree. */
	function asking(given: Seat = {}) {
		const room = seat({ current: true, busy: true, says: TAKES, ...given });
		room.state.underWay = true;
		const tree = join(room.root, "trees", "mine", "harness");
		return { room, tree, asked: { reason: "try the new mark", tree } };
	}

	/** The run that asked ends. */
	function runEnds(room: ReturnType<typeof seat>): void {
		room.state.underWay = false;
		room.state.idle = true;
		room.follower?.consider(true);
	}

	it("asks its node, once the run that asked has ended, to start it with the tree named last, and quits as parked", async () => {
		const { room, tree, asked } = asking({
			args: ["-e", "/nix/store/was", "--thinking", "high"],
		});

		expect(room.follower?.onto(asked), "nothing keeps it").toBeUndefined();
		await quietFor(LOOK_MS * 2);
		expect(room.asked, "nothing is asked while the run goes on").toEqual([]);
		runEnds(room);
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked).toEqual([
			{
				socket: SOCKET,
				command: [
					"pi",
					"--session",
					SESSION,
					"--thinking",
					"high",
					"--harness-tree",
					tree,
				],
			},
		]);
		expect(room.entries.at(-1)?.data).toMatchObject({
			laid: tree,
			from: room.was,
			asked,
		});
		expect(room.answered, "the pi it starts says what runs").toEqual([]);
	});

	it("goes whoever was at its window, since its session ordered it", async () => {
		const { room, asked } = asking();
		room.state.presentAt = Date.now();

		room.follower?.onto(asked);
		runEnds(room);
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.answered).toEqual([]);
	});

	it("starts nothing where the ask was dropped before its run ended, as a run stopped drops it", async () => {
		const { room, asked } = asking();
		room.follower?.onto(asked);

		expect(room.follower?.drop(), "one waited").toBe(true);
		expect(room.follower?.drop(), "and none waits now").toBe(false);
		runEnds(room);
		await quietFor(LOOK_MS * 2);

		expect(room.order).toEqual([]);
	});

	it("says what keeps a seat for good as the ask is made, and queues nothing", async () => {
		const { room, asked } = asking({
			says: "begins-where-held\ntakes-harness-tree\n",
		});

		expect(room.follower?.onto(asked)).toBe(
			"this machine's launcher does not say, in the file it lays, that it keeps a conversation across a start",
		);
		runEnds(room);
		await quietFor(LOOK_MS * 2);

		expect(room.order).toEqual([]);
	});

	it("says why none is asked where its launcher doesn't say it takes a tree, and asks its node nothing", async () => {
		const { room, asked } = asking({
			says: "keeps-sessions\nbegins-where-held\n",
		});

		expect(room.follower?.onto(asked)).toBe(
			"this machine's launcher does not say that it starts a session on a harness tree",
		);
		runEnds(room);
		await quietFor(LOOK_MS * 2);

		expect(room.order).toEqual([]);
	});

	it("starts again with no tree named where it is asked back onto the harness laid", async () => {
		// Whatever its launcher says of trees: one that took a tree and
		// says so no longer still starts the harness laid.
		const { room } = asking({ says: "keeps-sessions\nbegins-where-held\n" });
		const back = { reason: "done with the tree" };

		expect(room.follower?.onto(back)).toBeUndefined();
		runEnds(room);
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked.map((ask) => ask.command)).toEqual([
			["pi", "--session", SESSION],
		]);
		expect(room.entries.at(-1)?.data).toMatchObject({
			laid: room.was,
			asked: back,
		});
	});

	it("tells its session why it stayed, and the way to try the tree, where its node is from before it takes one", async () => {
		const { room, tree, asked } = asking({
			answers: [
				{
					ok: false,
					why: "a command named for a hold is pi, --session and a session's bare id",
				},
			],
		});

		room.follower?.onto(asked);
		runEnds(room);
		await until("the session to be told", () => room.answered.length > 0);

		expect(room.quits).toEqual([]);
		expect(room.answered).toEqual([
			`This session was not started again on ${tree}: its node wouldn't start it again: a command named for a hold is pi, --session and a session's bare id. It keeps the code it runs. A node from before a start could name a harness tree answers so, and takes one once this machine runs a newer node. Try the tree in a pi of its own, as a command: \`pi -p --no-session --no-extensions -e ${tree} "<what to try>"\`, or call reload again once what kept it has passed.`,
		]);
		expect(room.told, "nothing is said of a harness laid").toEqual([]);
		expect(room.whys()).toEqual([]);
	});

	it("asks for a harness laid as before, after a node from before it took a tree refused one", async () => {
		const { room, asked } = asking({
			heldMs: MINUTE,
			answers: [
				{ ok: false, why: "a command named for a hold is pi, --session" },
				{ ok: true, held: "hold-7" },
			],
		});
		room.follower?.onto(asked);
		runEnds(room);
		await until("the session to be told", () => room.answered.length > 0);

		room.lay("now");
		room.follower?.consider(true);
		await until("the seat to quit", () => room.quits.length > 0);

		expect(room.asked.at(-1)?.command).toEqual(["pi", "--session", SESSION]);
	});

	it("tells its session what kept it, where something would be lost by starting again", async () => {
		const { room, tree, asked } = asking();
		room.follower?.onto(asked);
		room.state.typed = "half a thought";

		runEnds(room);
		await until("the session to be told", () => room.answered.length > 0);

		expect(room.asked, "its node is asked to start nothing").toEqual([]);
		expect(room.answered).toEqual([
			`This session was not started again on ${tree}: text is typed and unsent. It keeps the code it runs. Try the tree in a pi of its own, as a command: \`pi -p --no-session --no-extensions -e ${tree} "<what to try>"\`, or call reload again once what kept it has passed.`,
		]);
		room.state.typed = "";
		room.follower?.consider(true);
		await quietFor(LOOK_MS * 2);
		expect(room.asked, "and it is tried once").toEqual([]);
	});
});

describe("a room's seat asked where it stands as its run ends", () => {
	it("says the harness laid and nothing more, where only the run keeps it", async () => {
		const room = seat({ busy: true });
		room.state.underWay = true;

		expect(room.follower?.atRunsEnd()).toEqual({ laid: room.laid });
		expect(room.asked, "its node isn't asked while the run goes on").toEqual(
			[],
		);
	});

	it("says what else keeps it", async () => {
		const room = seat({ busy: true });
		room.state.underWay = true;
		room.state.typed = "half a thought";

		expect(room.follower?.atRunsEnd()).toEqual({
			laid: room.laid,
			why: "text is typed and unsent",
		});
	});

	// Council 000007: an ask is a question, and this one wrote in the
	// log and told the session mid-run, of holds the run itself ends.
	it("writes nothing and tells nothing for being asked", async () => {
		const room = seat({ busy: true });
		room.state.underWay = true;
		room.state.typed = "half a thought";

		room.follower?.atRunsEnd();

		expect(room.entries).toEqual([]);
		expect(room.told).toEqual([]);
	});

	it.each([
		["a message it has yet to read", { pending: true }],
		["a prompt open", { prompting: true }],
	])("leaves out %s, which the run itself ends", async (_what, holds) => {
		const room = seat({ busy: true });
		room.state.underWay = true;
		Object.assign(room.state, holds);

		expect(room.follower?.atRunsEnd()).toEqual({ laid: room.laid });
	});

	// Whether they are there as the run ends is not known as it is
	// asked, and most runs a person starts have a key just behind them.
	it("leaves out its person at its window, which only the run's end can read", async () => {
		const room = seat({ busy: true });
		room.state.underWay = true;
		room.state.presentAt = Date.now();

		expect(room.follower?.atRunsEnd()).toEqual({ laid: room.laid });
	});

	it("says what its room lacks", async () => {
		const room = seat({ busy: true, env: { PI_ROOM_KEEPS_SESSIONS: "0" } });

		expect(room.follower?.atRunsEnd()).toEqual({
			laid: room.laid,
			why: "this machine's launcher did not say, as this session began, that it keeps a conversation across a start",
		});
	});

	it("says nothing where it runs the harness its node laid", async () => {
		const room = seat({ busy: true, current: true });

		expect(room.follower?.atRunsEnd()).toBeUndefined();
	});
});

/** A job out on a seat's bus, and what a carry would take up of it. */
interface Out {
	readonly id: string;
	readonly kind: string;
	readonly label: string;
	readonly work?: CarriedWork;
}

/** A wait for word of its senses, as the mesh writes one down. */
const WAIT: Out = {
	id: "j1",
	kind: "sense",
	label: "word of what it wants",
	work: { kind: SENSE_WAIT_WORK, until: 0, cell: "5GV2AH", seen: {} },
};

/** A bash call begun `ago` back, as the job workflow writes one down. */
const call = (ago: number): Out => ({
	id: "j2",
	kind: "shell",
	label: "a build",
	work: {
		kind: "shell",
		keep: "/tmp/a-kept-call",
		pid: 2 ** 22 + 1,
		mark: "a-mark",
		startedAt: Date.now() - ago,
	},
});

/** A review round, which only a host keeps running through a quit. */
const ROUND: Out = {
	id: "j3",
	kind: "review",
	label: "a council",
	work: { kind: "review-round" },
};

/** When each command a seat's job workflow stops was begun. */
const SINCE = "2026-12-17T21:00:03.000Z";

/**
 * Put `out` on a seat's bus as its job host lists them, with `unsaid`
 * ends beside them, and a job workflow that carries at a start again
 * where `carrier`, and stops each command of `out` where it is asked
 * to for a start.
 */
function jobsOut(room: Room, out: Out[], unsaid = 0, carrier = true): void {
	stops.push(
		answerRestartCarries(room.events, (of) => carrier && of === SESSION),
		answerStopForStart(room.events, (of) => {
			if (!carrier || of !== SESSION) return [];
			const commands = out.filter(({ kind }) => kind === "shell");
			for (const one of commands) out.splice(out.indexOf(one), 1);
			return commands.map(({ id, label }) => ({
				id,
				command: `${label}, whole`,
				since: SINCE,
			}));
		}),
		announceJobHost(room.events, {
			start: () => ({}) as never,
			pending: () => out.length + unsaid,
			running: () => out,
			holds: (goes = () => true) =>
				out.filter(({ work }) => work === undefined || !goes(work)),
		}),
	);
}

// A wait for word is a job, and every job held a start: a wait may
// now stand until word comes, so a session with one out would keep
// the code it runs for as long.
describe("a seat with jobs out as its node lays another harness", () => {
	it.each<[string, Out[]]>([
		["a wait for word", [WAIT]],
		[
			"a wait that stands until word comes",
			[{ ...WAIT, work: { ...WAIT.work, kind: SENSE_WAIT_WORK, still: true } }],
		],
	])("goes with %s out, its quit marked to carry", async (_what, out) => {
		const room = seat({ spreadMs: MINUTE });
		jobsOut(room, out);

		room.follower?.consider(true);

		await until("the seat to quit", () => room.quits.length > 0);
		expect(quitsToStartAgain(room.log), "its quit carries them").toBe(true);
	});

	// A room's pi is the second process of a pid space of its own, which
	// ends with it: a bash call there can't be known to outlive its quit,
	// as one beside a plain pi on a desktop does.
	it.each<[string, Out[], string, number, boolean]>([
		[
			"a wait where no job workflow carries at a start",
			[WAIT],
			"background jobs are out",
			0,
			false,
		],
		[
			"a review round beside its wait",
			[WAIT, ROUND],
			"a review watch is out (j3: a council)",
			0,
			true,
		],
		[
			"a job naming nothing to take up",
			[{ ...WAIT, work: undefined }],
			"a sense job is out (j1: word of what it wants)",
			0,
			true,
		],
		[
			"a bash call within its watch",
			[call(MINUTE)],
			"a command is out (j2: a build)",
			0,
			true,
		],
		[
			"a bash call beside its wait",
			[WAIT, call(MINUTE)],
			"a command is out (j2: a build)",
			0,
			true,
		],
		[
			"a bash call past its watch",
			[call(CALLS_WATCHED_MS)],
			"a command is out (j2: a build)",
			0,
			true,
		],
		[
			"an end not yet said beside its wait",
			[WAIT],
			"background jobs are out",
			1,
			true,
		],
	])(
		"stays with %s, and says which",
		async (_what, out, holds, unsaid, carrier) => {
			const room = seat({ spreadMs: MINUTE });
			jobsOut(room, out, unsaid, carrier);

			room.follower?.consider(true);
			await quietFor(LOOK_MS);

			expect(room.asked, "its node is asked nothing").toEqual([]);
			expect(room.whys()).toEqual([
				`another harness is laid, and ${holds}, so it keeps the code it runs`,
			]);
			expect(quitsToStartAgain(room.log), "no quit of it carries").toBe(false);
		},
	);

	// Its park watch may have armed this process's exit before it, and
	// nothing takes that exit back.
	it.each([
		["takes its mark back", false],
		["leaves a mark that stood before its own", true],
	])("%s where its quit doesn't hold", async (_what, stood) => {
		const room = seat({ spreadMs: MINUTE });
		jobsOut(room, [WAIT]);
		if (stood) startsAgainOn(room.log);
		room.state.quitHolds = false;

		room.follower?.consider(true);

		await until("the seat to try its quit", () => room.quits.length > 0);
		expect(quitsToStartAgain(room.log), "whether a quit carries").toBe(stood);
	});
});

describe("a session whose machine's launcher lays a file of what it says", () => {
	/** A launcher that said nothing as the session began. */
	const UNSAID = {
		PI_ROOM_KEEPS_SESSIONS: undefined,
		PI_ROOM_BEGINS_WHERE_HELD: undefined,
	};

	it("follows a laid harness once the file says so, though its environment says nothing", async () => {
		const session = seat({ env: UNSAID });
		await quietFor(LOOK_MS * 2);
		expect(session.asked, "it stays while nothing says so").toEqual([]);

		session.laysSays("keeps-sessions\nbegins-where-held\n");

		await until("the session to quit", () => session.quits.length > 0);
		expect(session.asked).toHaveLength(1);
	});

	it("stays where the file says nothing, though its environment says it keeps one", async () => {
		const session = seat({ says: "# nothing said\n" });

		await quietFor(LOOK_MS * 3);

		expect(session.asked).toEqual([]);
		expect(session.quits).toEqual([]);
		expect(session.whys()).toEqual([
			"another harness is laid, and this machine's launcher does not say, in the file it lays, that it keeps a conversation across a start, so it keeps the code it runs",
		]);
	});

	it("stays where what is laid there can't be read, though its environment says it keeps one", async () => {
		const session = seat({ saysFolder: true });

		await quietFor(LOOK_MS * 3);

		expect(session.asked).toEqual([]);
		expect(session.whys()).toEqual([
			"another harness is laid, and the file this machine's launcher lays can't be read, which leaves unsaid that it keeps a conversation across a start, so it keeps the code it runs",
		]);
	});

	it("follows again once the file that took the word back says it", async () => {
		const session = seat({ says: "" });
		await quietFor(LOOK_MS * 2);
		expect(session.asked, "it stays on an empty file").toEqual([]);

		session.laysSays("keeps-sessions\nbegins-where-held\n");

		await until("the session to quit", () => session.quits.length > 0);
	});
});

/** An ask from the cell 85PKB2, made now. */
const askNow = (): BeginAgainAsk => ({
	by: "85PKB2",
	at: new Date().toISOString(),
});

/** Each answer `room`'s follower says on its bus, as it says them. */
function answersOf(room: Room): BeginAgainSaid[] {
	const said: BeginAgainSaid[] = [];
	stops.push(onBeginAgainSaid(room.events, (_ask, one) => said.push(one)));
	return said;
}

// 16 December: 51 sessions were each told to name their hold's next
// start, park it and end their pi by hand, round every check here.
describe("a room's seat asked from outside to begin again", () => {
	it("asks its node and quits though no other harness is laid, saying where it begins and that nothing is out", async () => {
		const room = seat({ current: true });
		const said = answersOf(room);

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
		expect(room.asked.map(({ command }) => command)).toEqual([
			["pi", "--session", SESSION],
		]);
		expect(said).toEqual([
			{ is: "leaving", session: SESSION, folder: room.runs },
		]);
		expect(room.told, "its own session is told nothing of a lay").toEqual([]);
	});

	it("goes on the harness laid where one is, at once, whatever its place in the spread", async () => {
		const room = seat({ spreadMs: 60 * MINUTE });

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
		expect(
			room.entries.find(({ type }) => type === RESTARTING_ENTRY)?.data,
		).toMatchObject({ laid: room.laid, from: room.was });
	});

	it("goes with a wait for word out, and names it as what the start takes up", async () => {
		const room = seat({ current: true });
		const said = answersOf(room);
		jobsOut(room, [WAIT]);

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
		expect(said).toEqual([
			{
				is: "leaving",
				session: SESSION,
				folder: room.runs,
				out: "a sense job is out (j1: word of what it wants)",
			},
		]);
		expect(quitsToStartAgain(room.log), "its quit carries it").toBe(true);
	});

	// 17 December: eighteen sessions were each asked to stop their timers
	// and watchers by hand before such a start could go.
	it("waits on no command out: it stops each as it goes, tells its asker which, and leaves them in its log for its start", async () => {
		const room = seat({ current: true });
		const said = answersOf(room);
		const out = [call(MINUTE), WAIT];
		jobsOut(room, out);

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
		expect(said).toEqual([
			{
				is: "leaving",
				session: SESSION,
				folder: room.runs,
				out: "a sense job is out (j1: word of what it wants)",
				stopped: ["j2"],
			},
		]);
		expect(out, "the wait goes with the start").toEqual([WAIT]);
		expect(
			room.entries.find(({ type }) => type === RESTARTING_ENTRY)?.data,
		).toMatchObject({
			stopped: [{ id: "j2", command: "a build, whole", since: SINCE }],
			askedBy: ["85PKB2"],
		});
		expect(room.answered, "told by the pi it starts").toEqual([]);
	});

	it("waits on a round out, which no start stops, and stops no command until it goes", async () => {
		const room = seat({ current: true });
		const said = answersOf(room);
		const out = [ROUND, call(MINUTE)];
		jobsOut(room, out);

		beginAgainOf(room.ctx as never)?.ask(askNow());
		await until("it to answer", () => said.length > 0);
		await quietFor(LOOK_MS, 2);
		expect(room.asked, "its node is asked nothing").toEqual([]);
		expect(out, "the command runs on").toHaveLength(2);
		out.shift();

		await until("the seat to quit", () => room.quits.length > 0);
		expect(said).toEqual([
			{ is: "waits", why: "a review watch is out (j3: a council)" },
			{
				is: "leaving",
				session: SESSION,
				folder: room.runs,
				stopped: ["j2"],
			},
		]);
	});

	it("tells its session at once what it stopped, where its quit then didn't hold", async () => {
		const room = seat({ current: true });
		room.state.quitHolds = false;
		jobsOut(room, [call(MINUTE)]);

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("its session to be told", () => room.answered.length > 0);
		expect(room.answered).toHaveLength(1);
		expect(room.answered[0]).toMatch(
			/^This session stopped one background command of its own to begin again on its own conversation, as 85PKB2 asked, and its quit did not hold/u,
		);
		expect(room.answered[0]).toContain(
			`j2, begun at ${SINCE}:\na build, whole`,
		);
	});

	it("stops nothing for a harness laid, which waits the command out", async () => {
		const room = seat();
		const out = [call(MINUTE)];
		jobsOut(room, out);

		room.follower?.consider(true);
		await quietFor(LOOK_MS, 2);

		expect(room.asked, "its node is asked nothing").toEqual([]);
		expect(out, "the command runs on").toHaveLength(1);
	});

	// R2OEZ7, 16 December: its hold begun in the folder all trees lie
	// in, its conversation made in the worker's home, under a launcher
	// that said no word. Started again by hand it stood 32 minutes at
	// pi's question.
	it("stays as it was where its hold was begun in another folder than its conversation under a room that says no word, and says what would satisfy it", async () => {
		const room = seat({
			current: true,
			heldIn: "elsewhere",
			env: { PI_ROOM_BEGINS_WHERE_HELD: undefined },
		});
		const said = answersOf(room);

		beginAgainOf(room.ctx as never)?.ask(askNow());
		await until("it to answer", () => said.length > 0);
		await quietFor(LOOK_MS, 2);

		expect(said).toEqual([
			{
				is: "stays",
				why: `${BEGINS_UNTOLD}: its hold was begun in ${room.root}, its conversation was made in ${room.runs}, it runs in ${room.runs}, and its launcher said no word that a start by its id begins where the conversation was made`,
				mends: expect.stringContaining(
					"What would satisfy it: its hold begun in the folder its conversation was made in, or its room's launcher saying",
				),
			},
		]);
		expect(room.asked, "its node is asked nothing").toEqual([]);
		expect(room.quits, "it stays up").toEqual([]);
		expect(room.follower?.leaving(), "it is leaving").toBe(false);
	});

	it("goes under a room that says no word where its hold was begun in the folder its conversation was made in", async () => {
		const room = seat({
			current: true,
			heldIn: "where it runs",
			env: { PI_ROOM_BEGINS_WHERE_HELD: undefined },
		});

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("follows a harness laid by the same proof, with nobody asking", async () => {
		const room = seat({
			heldIn: "where it runs",
			env: { PI_ROOM_BEGINS_WHERE_HELD: undefined },
		});

		await until("the seat to quit", () => room.quits.length > 0);
	});

	it("says its quit didn't hold, and that it tries again", async () => {
		const room = seat({ current: true });
		const said = answersOf(room);
		room.state.quitHolds = false;

		beginAgainOf(room.ctx as never)?.ask(askNow());

		await until("it to say so", () => said.length === 2);
		expect(said.map((one) => one.is)).toEqual(["leaving", "waits"]);
		expect(room.follower?.leaving(), "it is up after all").toBe(false);
		expect(room.parks).toEqual(["parking", "undone"]);
	});

	it("takes no ask once it stops following", () => {
		const room = seat({ current: true });

		stopFollowingLaid(room.ctx as never);

		expect(beginAgainOf(room.ctx as never)).toBeUndefined();
	});
});
