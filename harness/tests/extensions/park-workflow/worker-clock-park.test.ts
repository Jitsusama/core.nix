/**
 * The idle clock parking a session on a worker machine, through its
 * node, unless the machine's switch says off: half an hour idle, two
 * minutes where the switch names it, and only where its node is a
 * build that wakes a parked session for a message, its wake would come
 * back as itself and no window is joined to it. On 16 December a
 * session parked on one was woken by a question to its address twice,
 * in 20.2 s and 11.4 s, with what it was told kept. Its person's own
 * Park is room-park.test.ts's.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus, type EventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	OWES_PARK,
	type Parkable,
	watch,
} from "../../../extensions/park-workflow/watch.ts";
import { WAKE_BEGINS_UNTOLD } from "../../../extensions/park-workflow/worker-clock.ts";
import {
	NAMED_PARK_AFTER_MS,
	OLD_PARK_AFTER_MS,
	OLD_PI_MS,
	PARK_AFTER_MS,
	PARK_ASK,
	PARKED_EXIT,
	type ParkAsk,
	parkSwitch,
} from "../../../lib/internal/session/park.ts";
import type { keepOwnHold } from "../../../lib/mesh/own-hold.ts";
import { WINDOW_JOINED } from "../../../lib/mesh/own-joined.ts";
import { quietFor, until } from "../../support/until.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";
/** Another session of the machine, which its switch may name. */
const OTHER = "01a1af3c-26bc-7b80-990f-37848859ff68";
/**
 * A worker machine whose launcher keeps a conversation across a start
 * and begins one made again where the conversation was made.
 */
const WORKER = {
	MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
	PI_ROOM_KEEPS_SESSIONS: "1",
	PI_ROOM_BEGINS_WHERE_HELD: "1",
};
/** Why a node from before the wake wouldn't wake it for a message. */
const OLD_NODE = "its worker machine's node is a build from before 13 December";

let folder: string;
let events: EventBus;
let exits: number[];
let said: string[];
/** How often its node was asked to name and mark its hold. */
let kept: number;
/** What the node answers that ask: what stands, or why it refuses. */
let node: () => Promise<string | undefined>;
/** Why its node wouldn't wake it for a message, and each ask of that. */
let unwoken: string | undefined;
let wakesAsked: number;
/** What keeps it awake for a window joined to its hold, and each ask. */
let joined: string | undefined;
let joinsAsked: number;

beforeEach(() => {
	folder = realpathSync(mkdtempSync(join(tmpdir(), "worker-clock-park-")));
	events = createEventBus();
	exits = [];
	said = [];
	kept = 0;
	named = undefined;
	node = async () => "its hold here is marked parked and named";
	unwoken = undefined;
	wakesAsked = 0;
	joined = undefined;
	joinsAsked = 0;
	// No switch is written, as on a worker machine nobody switched: what
	// holds the clock there is shown as such a machine meets it.
	writeFileSync(join(folder, "session.jsonl"), "");
});

/**
 * Have the machine's switch say `line`: nothing written where it is
 * undefined, and a switch that stands and can't be read where it is
 * `unread`, as a folder in its place is.
 */
function switched(line: string | undefined): void {
	rmSync(parkSwitch(folder), { recursive: true, force: true });
	if (line === "unread") mkdirSync(parkSwitch(folder));
	else if (line !== undefined) writeFileSync(parkSwitch(folder), line);
}

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const session = (): Parkable => ({
	hasUI: true,
	cwd: folder,
	isIdle: () => true,
	hasPendingMessages: () => false,
	shutdown: () => {},
	ui: { getEditorText: () => "" },
	sessionManager: {
		getSessionId: () => SESSION,
		getSessionFile: () => join(folder, "session.jsonl"),
	} as unknown as Parkable["sessionManager"],
});

/** What its node was last asked to start a wake with. */
let named: readonly string[] | undefined;

const keepOwn: typeof keepOwnHold = async (keeping) => {
	kept += 1;
	named = keeping.command;
	return node();
};

/**
 * A session watched with a clock the case moves by hand, its pi begun
 * as the watch is unless the case says how long before.
 */
const clocked = (
	env: NodeJS.ProcessEnv = WORKER,
	more: { args?: readonly string[]; ranMs?: number } = {},
) => {
	const clock = { at: 1_000 };
	const watched = watch(session(), events, {
		env,
		args: more.args ?? [],
		switchPath: parkSwitch(folder),
		folder,
		startReads: folder,
		startedAt: clock.at - (more.ranMs ?? 0),
		now: () => clock.at,
		exitWith: (code) => exits.push(code),
		clock: false,
		say: (line) => said.push(line),
		keepOwn,
		nodeWakes: () => {
			wakesAsked += 1;
			return unwoken;
		},
		joined: () => {
			joinsAsked += 1;
			return joined;
		},
	});
	return { clock, watched };
};

describe("a worker machine's session, idle", () => {
	it.each([
		{ switched: "says on", line: "on\n", afterMs: PARK_AFTER_MS },
		{ switched: "isn't written", line: undefined, afterMs: PARK_AFTER_MS },
		{
			switched: "names it",
			line: `${SESSION}\n`,
			afterMs: NAMED_PARK_AFTER_MS,
		},
		{
			switched: "says off and names it",
			line: `off\n${SESSION}\n`,
			afterMs: NAMED_PARK_AFTER_MS,
		},
	])(
		"is parked by the clock where its switch $switched, once idle that rule's wait",
		async ({ line, afterMs }) => {
			switched(line);
			const { clock, watched } = clocked();

			clock.at += afterMs - 1;
			expect(watched.look(), "short of its wait").toBe("not idle long enough");
			expect(kept).toBe(0);
			expect(wakesAsked + joinsAsked, "no program before it is due").toBe(0);

			clock.at += 1;
			expect(watched.look(), "once it is due").toBeUndefined();
			await until("it to exit as parked", () => exits.length > 0);
			expect(kept, "its node was asked once").toBe(1);
			expect(exits).toEqual([PARKED_EXIT]);
		},
	);

	it("is parked ten minutes idle once its pi is a day old, as a plain pi anywhere", async () => {
		const { clock, watched } = clocked(WORKER, { ranMs: OLD_PI_MS });

		clock.at += OLD_PARK_AFTER_MS - 1;
		expect(watched.look()).toBe("not idle long enough");

		clock.at += 1;
		expect(watched.look()).toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
	});

	it.each([
		{ how: "its switch says off alone", env: WORKER, line: "off\n" },
		{
			how: "its switch says off and names another",
			env: WORKER,
			line: `off\n${OTHER}\n`,
		},
		// A switch that stands and doesn't say `on`, `off` or its name may
		// be one half written or mistyped, so it parks none.
		{
			how: "its switch names another alone",
			env: WORKER,
			line: `${OTHER}\n`,
		},
		{ how: "its switch stands empty", env: WORKER, line: "" },
		{
			how: "its switch says a word it doesn't know",
			env: WORKER,
			line: "of\n",
		},
		{ how: "its switch can't be read", env: WORKER, line: "unread" },
		// `off` is the one stop a machine's keeper has, so nothing but a
		// session's own name outranks it.
		{ how: "its switch says on and off", env: WORKER, line: "on\noff\n" },
		{
			how: "its switch says off and PI_PARK says on",
			env: { ...WORKER, PI_PARK: "on" },
			line: "off\n",
		},
		{
			how: "PI_PARK says off",
			env: { ...WORKER, PI_PARK: "off" },
			line: "on\n",
		},
		{
			how: "PI_PARK says off and no switch is written",
			env: { ...WORKER, PI_PARK: "off" },
			line: undefined,
		},
	])("is never parked by the clock where $how", ({ env, line }) => {
		switched(line);
		const { clock, watched } = clocked(env);

		// A day idle, far past every rule's wait.
		clock.at += 86_400_000;
		expect(watched.look()).toBe("parking is off");
		expect(kept).toBe(0);
		expect(exits).toEqual([]);
	});

	it("is held to home's rule where a holder runs it directly, so no switch parks none", () => {
		// Told a worker socket, and yet no session its node keeps: its
		// holder named a wake file and runs this very pi.
		writeFileSync(
			join(folder, "held.json"),
			JSON.stringify({ pid: process.pid }),
		);
		const { clock, watched } = clocked({
			...WORKER,
			MYCELIUM_WAKE: join(folder, "held.wake"),
		});

		clock.at += 86_400_000;
		expect(watched.look()).toBe("parking is off");
		expect(kept).toBe(0);
	});

	it("is not parked on a node that wouldn't wake it for a message, which is asked again half an hour on", async () => {
		unwoken = OLD_NODE;
		const { clock, watched } = clocked();

		clock.at += PARK_AFTER_MS;
		expect(watched.look()).toBe(OLD_NODE);
		clock.at += 60_000;
		expect(watched.look(), "a minute on").toBe(OLD_NODE);
		expect(wakesAsked, "its answer kept between looks").toBe(1);
		expect(joinsAsked, "no join asked of a node that wouldn't wake it").toBe(0);
		expect(kept).toBe(0);

		// Its node was updated meanwhile, as a worker machine's is in place.
		unwoken = undefined;
		clock.at += 30 * 60_000;
		expect(watched.look(), "asked again half an hour on").toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
		expect(wakesAsked).toBe(2);
	});

	it("is not parked while a window is joined to its hold, asked once in five minutes, and is once it has left", async () => {
		joined = WINDOW_JOINED;
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe(WINDOW_JOINED);
		clock.at += 60_000;
		expect(watched.look(), "a minute on").toBe(WINDOW_JOINED);
		expect(joinsAsked, "its answer kept while it holds").toBe(1);
		expect(kept).toBe(0);

		joined = undefined;
		clock.at += 4 * 60_000;
		expect(watched.look(), "five minutes on").toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
	});

	it("is not parked where nothing says its wake would begin where its conversation was made", () => {
		const { clock, watched } = clocked({
			...WORKER,
			PI_ROOM_BEGINS_WHERE_HELD: undefined,
		});
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe(WAKE_BEGINS_UNTOLD);
		expect(wakesAsked + joinsAsked, "no program was started").toBe(0);
		expect(kept).toBe(0);
	});

	it("is parked though its launcher started it with flags of its own, its wake named by its id and model alone", async () => {
		// What every session of one worker machine ran with on 16
		// December, when the clock read them as lost and parked none.
		const { clock, watched } = clocked(WORKER, {
			args: [
				"--no-extensions",
				"--no-approve",
				"--session-dir",
				"/sessions",
				"-e",
				"/harness/extensions/mesh-workflow",
				"--skill",
				"/harness/skills",
				"--tools",
				"+codemode,+tool_search",
				"--session",
				SESSION,
				"--model",
				"a/b",
			],
		});
		clock.at += PARK_AFTER_MS;

		expect(watched.look(), "nothing holds it").toBeUndefined();
		await until("it to exit as parked", () => exits.length > 0);
		expect(kept, "its node was asked to keep its hold").toBe(1);
		expect(
			named,
			"the launcher's words are its to give again, so the wake names none",
		).toEqual(["pi", "--session", SESSION, "--model", "a/b"]);
	});

	it("is not parked where its starter named a flag its wake would drop", () => {
		const { clock, watched } = clocked(WORKER, {
			args: ["--no-extensions", "--tools", "+codemode", "--no-tools"],
		});
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe("its wake would drop --no-tools");
		expect(kept).toBe(0);
	});

	it("starts no program while something else holds the park, or its log isn't written", () => {
		let refused = true;
		events.on(PARK_ASK, (data) => {
			if (refused) {
				(data as ParkAsk).refusals.push("peers wait on a hold it sent");
			}
		});
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		expect(watched.look()).toBe("peers wait on a hold it sent");

		refused = false;
		rmSync(join(folder, "session.jsonl"));
		expect(watched.look()).toBe("its log isn't written yet");
		expect(wakesAsked + joinsAsked).toBe(0);
	});

	it("tells what else it asks that the park is the clock's on a worker machine", async () => {
		const asks: ParkAsk[] = [];
		events.on(PARK_ASK, (data) => {
			asks.push({ ...(data as ParkAsk) });
		});
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;

		watched.look();
		await until("it to exit as parked", () => exits.length > 0);

		expect(asks.map((one) => one.clockOnWorker)).toEqual([true, true]);
	});

	it("is held by a window joined while its node was asked, and parks once it has left", async () => {
		let answer: (stands: string) => void = () => {};
		node = () =>
			new Promise((resolve) => {
				answer = resolve;
			});
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;
		expect(watched.look()).toBeUndefined();
		await until("its node to be asked", () => kept > 0);

		joined = WINDOW_JOINED;
		answer("its hold here is marked parked and named");
		await until("it to say what holds it", () => said.length > 0);

		expect(said).toEqual([`Not parked yet: ${WINDOW_JOINED}; ${OWES_PARK}.`]);
		expect(exits).toEqual([]);

		joined = undefined;
		clock.at += 5 * 60_000;
		expect(watched.look(), "once the window has left").toBeUndefined();
		expect(exits).toEqual([PARKED_EXIT]);
	});

	it("asks its node once where its park is refused, not at every look", async () => {
		node = async () => {
			throw new Error("its node wouldn't name what a wake starts it with");
		};
		const { clock, watched } = clocked();
		clock.at += PARK_AFTER_MS;
		watched.look();
		await until("it to say why it goes on", () => said.length > 0);

		clock.at += 60_000;
		const why = watched.look();
		await quietFor(5, 4);

		expect(why).toContain(
			"its last park failed, so it tries again half an hour on: its node wouldn't name what a wake starts it with",
		);
		expect(kept, "its node was asked once").toBe(1);
		expect(said, "its window was told once").toHaveLength(1);
		expect(exits).toEqual([]);
	});
});
