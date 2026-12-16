/**
 * A sweep that outlives the load that started it still has its holders
 * told: what it took and couldn't say waits for the next sweep on the
 * machine, which says it before it begins.
 *
 * On 16 December a host reloaded a minute before a session's sweep
 * ended. The sweep had taken 35 trees and deleted 7 branches, pi
 * refused the old load's handle, and no quest was ever told, since no
 * sweep said a take twice.
 */
import {
	chmodSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	createExtensionRuntime,
	type EventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
	registerTreeSweeps,
	sweepAndLog,
} from "../../../extensions/work-integration/sweep.ts";
import {
	type SweptTrees,
	WORK_TREES_SWEPT,
} from "../../../lib/core/work/index.ts";
import { installTestHost } from "../../support/session-host.ts";

/** A tree a run takes, as the library's outcome names it. */
interface Taken {
	path: string;
	why: string;
	branch?: string;
	branchGone?: boolean;
	aside?: string;
	asideIn?: string;
}

const run = {
	/** What a run in flight waits on before it ends, where it waits. */
	ends: undefined as Promise<void> | undefined,
	/** What each run takes, the first run's first; nothing once spent. */
	takes: [] as Taken[][],
	/** Why the next runs rest, where they do. */
	rests: undefined as string | undefined,
	/** How many runs had their claims answered. */
	answered: 0,
	/** How many runs began, those that rested among them. */
	began: 0,
	/** How many of them rested, which write no line. */
	rested: 0,
};

// No call is on: the machine's own program is never asked.
vi.mock("../../../lib/internal/calls/probe.ts", () => ({
	askCall: async () => false,
}));

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (deps: { claims: () => Promise<unknown> }) => {
		const none = {
			taken: [],
			refused: [],
			kept: [],
			dropped: [],
			branches: [],
		};
		run.began += 1;
		if (run.rests !== undefined) {
			run.rested += 1;
			return { ...none, rested: run.rests };
		}
		// As the library does: asked before anything is judged, and an ask
		// that fails is the run's own failure.
		await deps.claims();
		run.answered += 1;
		const taken = run.takes.shift() ?? [];
		await run.ends;
		return { ...none, taken };
	},
}));

const FIRST_SWEEP_MS = 3 * 60 * 1000;
const SWEEP_EVERY_MS = 60 * 60 * 1000;

/** One tree taken with its branch left, one with it deleted, one put aside. */
const TOOK: Taken[] = [
	{ path: "/src/repo/.worktrees/spent", branch: "spent", why: "ended" },
	{
		path: "/src/repo/.worktrees/merged",
		branch: "merged",
		branchGone: true,
		why: "ended",
	},
	{
		path: "/src/repo/.worktrees/aside",
		why: "ended",
		aside: "refs/pi/aside/one",
		asideIn: "/src/repo",
	},
];

/** What holders are told of {@link TOOK}. */
const TOLD: SweptTrees = {
	paths: TOOK.map((tree) => tree.path),
	branchesGone: ["merged"],
	asides: [
		{
			path: "/src/repo/.worktrees/aside",
			ref: "refs/pi/aside/one",
			checkout: "/src/repo",
		},
	],
};

type Handler = (event: unknown, ctx: unknown) => unknown;

let root: string;
let host: ReturnType<typeof installTestHost>;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-told-past-a-reload-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.stubEnv("PI_SWEEP_ARMED", join(root, "armed"));
	vi.useFakeTimers();
	run.ends = undefined;
	run.takes = [];
	run.rests = undefined;
	run.answered = 0;
	run.began = 0;
	run.rested = 0;
	host = installTestHost();
});
afterEach(async () => {
	host.dispose();
	vi.useRealTimers();
	const lines = await sweepsLogged();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
	// Failed only once the case is cleared away, and by the case that
	// left the run, so its line can't be taken for the next case's.
	expect(
		lines.written,
		"the lines its runs wrote of themselves by the case's end",
	).toBeGreaterThanOrEqual(lines.owed);
});

/**
 * One load of the extension on a conversation's bus, its handle refused
 * as pi refuses one: by pi's own runtime, which a reload or a close
 * invalidates, taking the load's listeners off the bus as it does. Pi's
 * handle asks that runtime before every call, `events.emit` among them
 * (its `dist/core/extensions/loader.js`), and on 16 December its
 * refusal of that emit was the `why` of the sweep's line. A holder
 * loaded beside it writes what it hears into `heard`.
 */
function loadOn(bus: EventBus, heard: SweptTrees[]) {
	const runtime = createExtensionRuntime();
	const hooks = new Map<string, Handler[]>();
	const pi = {
		on(name: string, fn: Handler) {
			runtime.assertActive();
			hooks.set(name, [...(hooks.get(name) ?? []), fn]);
		},
		events: {
			emit(channel: string, data: unknown) {
				runtime.assertActive();
				bus.emit(channel, data);
			},
			on(channel: string, fn: (data: unknown) => void) {
				runtime.assertActive();
				return runtime.trackEventBusSubscription(bus.on(channel, fn));
			},
		},
	};
	pi.events.on(WORK_TREES_SWEPT, (data) => heard.push(data as SweptTrees));
	registerTreeSweeps(pi as never);
	const fire = (name: string, id: string) => {
		const ctx = { sessionManager: { getSessionId: () => id } };
		for (const fn of hooks.get(name) ?? []) fn({ reason: "reload" }, ctx);
	};
	return {
		/** Start the conversation `id` on this load. */
		starts: (id: string) => fire("session_start", id),
		/** End this load as pi does at a reload or a close of `id`. */
		ends(id: string) {
			fire("session_shutdown", id);
			runtime.invalidate();
		},
		/** Have pi refuse this load's handle, its hooks told nothing. */
		goesStale: () => runtime.invalidate(),
	};
}

/** Let the timers fire and what they started settle. */
async function after(ms: number): Promise<void> {
	await vi.advanceTimersByTimeAsync(ms);
}

/** The folder the sweep's log lies in, under the stubbed state. */
function workState(): string {
	return join(root, "state", "pi", "agentic-harness.pi", "work");
}

/** What a sweep's runner claims, and a tell of its that throws. */
const claimed = () => ({ held: [], untilSpent: [] });
const refused = async () => {
	throw new Error("the quests couldn't be walked");
};

/** The folder what nobody was told of waits in, and the files there. */
function untoldDir(): string {
	return join(workState(), "sweep-untold");
}
function waitingFiles(): string[] {
	return readdirSync(untoldDir()).filter((name) => name.endsWith(".json"));
}

/** A tell that writes what it is told into `heard`, as a holder would. */
function hearingInto(heard: SweptTrees[]) {
	return (
		paths: readonly string[],
		branchesGone: readonly string[],
		asides: NonNullable<SweptTrees["asides"]>,
	): void => {
		heard.push({
			paths: [...paths],
			branchesGone: [...branchesGone],
			asides: [...asides],
		});
	};
}

/** A later sweep's one take, its branch deleted, and what is told of it. */
const TOOK_LATER: Taken[] = [
	{
		path: "/src/repo/.worktrees/later",
		branch: "later",
		branchGone: true,
		why: "ended",
	},
];
const TOLD_LATER: SweptTrees = {
	paths: ["/src/repo/.worktrees/later"],
	branchesGone: ["later"],
	asides: [],
};

/**
 * Have a sweep take `took` and fail to tell it, with the clock at `at`
 * as it is kept: two kept in one millisecond have no order.
 */
async function keptUntoldAt(at: number, took: Taken[]): Promise<void> {
	const clock = vi.spyOn(Date, "now").mockReturnValue(at);
	try {
		run.takes = [took];
		await sweepAndLog({ claimed, swept: refused });
	} finally {
		clock.mockRestore();
	}
}

/** Two moments a sweep apart, the earlier first. */
const EARLIER = Date.UTC(2026, 11, 16, 11, 59);
const LATER = EARLIER + SWEEP_EVERY_MS;

/** The lines of the sweep's log, as the extension writes it. */
function logLines(): Record<string, unknown>[] {
	try {
		return readFileSync(join(workState(), "sweep.log"), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line) as Record<string, unknown>);
	} catch {
		return [];
	}
}

/** The line of what a sweep said of earlier sweeps' takes, the last one. */
function saidLine(): Record<string, unknown> | undefined {
	return logLines()
		.filter((line) => line.retold !== undefined)
		.at(-1);
}

/** How long a case's end waits for its runs' lines, at the most. */
const LINES_WAIT_MS = 5000;

/**
 * Wait, on the real clock, until every run that began and didn't rest
 * has written its own line, the one that says how long it took, and
 * answer how many are owed and how many are written. A run that leaves
 * the thread for a read no fake timer moves outlives a case driven by
 * timers, and then writes its line into the next case's log, since the
 * log's folder is read from the environment as the line is written.
 * Until 16 December one did: it weighed the folder the untold takes
 * wait in, which the list of work names didn't hold, and the case of
 * two kept sweeps found that line where it looked for its own one run
 * in eleven on a loaded machine. No run here leaves the thread now;
 * one that comes to waits here, and fails its own case at the bound.
 */
async function sweepsLogged(): Promise<{ owed: number; written: number }> {
	const owed = run.began - run.rested;
	const until = Date.now() + LINES_WAIT_MS;
	const written = () =>
		logLines().filter((line) => line.ms !== undefined).length;
	while (written() < owed && Date.now() < until) {
		await new Promise((turn) => setTimeout(turn, 10));
	}
	return { owed, written: written() };
}

/**
 * Have conversation `a` on `bus` begin a sweep that takes {@link TOOK},
 * and end its load, by a reload or a close, while that run is in flight.
 * Answers how to let the run end.
 */
async function sweptAcrossItsLoadsEnd(
	bus: EventBus,
	heard: SweptTrees[],
): Promise<() => Promise<void>> {
	const load = loadOn(bus, heard);
	load.starts("a");
	run.takes = [TOOK];
	let ended: () => void = () => {};
	run.ends = new Promise((done) => {
		ended = done;
	});
	await after(FIRST_SWEEP_MS);
	expect(run.answered, "runs in flight as the load ends").toBe(1);
	load.ends("a");
	return async () => {
		// Later runs wait on nothing.
		run.ends = undefined;
		ended();
		await after(0);
	};
}

it("tells holders at the conversation's next sweep what a sweep took across its reload", async () => {
	const bus = createEventBus();
	const heard: SweptTrees[] = [];
	const runEnds = await sweptAcrossItsLoadsEnd(bus, heard);
	loadOn(bus, heard).starts("a");
	await runEnds();
	expect(heard, "what holders heard as the old load's sweep ended").toEqual([]);

	await after(FIRST_SWEEP_MS);

	expect(heard, "what holders heard by the new load's first sweep").toEqual([
		TOLD,
	]);
});

it("tells them though that next sweep rests, and tells them once", async () => {
	const bus = createEventBus();
	const heard: SweptTrees[] = [];
	const runEnds = await sweptAcrossItsLoadsEnd(bus, heard);
	loadOn(bus, heard).starts("a");
	await runEnds();
	run.rests = "a sweep ended 3 minutes ago";

	await after(FIRST_SWEEP_MS);
	await after(SWEEP_EVERY_MS);

	expect(run.began, "the run in flight and the two that rested").toBe(3);
	expect(heard, "what holders heard over two sweeps that rested").toEqual([
		TOLD,
	]);
});

it("tells once between two sweeps begun in one turn, as two conversations' are", async () => {
	vi.useRealTimers();
	run.takes = [TOOK];
	await sweepAndLog({ claimed, swept: refused });
	const heard: SweptTrees[] = [];
	// A host's tell waits on nothing, as its emit returns once heard.
	const swept = hearingInto(heard);

	await Promise.all([
		sweepAndLog({ claimed, swept }),
		sweepAndLog({ claimed, swept }),
	]);

	expect(run.began, "the one that couldn't tell and the two after").toBe(3);
	expect(heard, "what the two sweeps' holders heard").toEqual([TOLD]);
});

it("tells another conversation's holders where the one that swept has closed", async () => {
	const runEnds = await sweptAcrossItsLoadsEnd(createEventBus(), []);
	await runEnds();
	const heard: SweptTrees[] = [];
	loadOn(createEventBus(), heard).starts("b");

	await after(FIRST_SWEEP_MS);

	expect(heard, "what the other conversation's holders heard").toEqual([TOLD]);
});

it("says in the sweep's log that the takes wait for the next sweep, and that it said them", async () => {
	const bus = createEventBus();
	const heard: SweptTrees[] = [];
	const runEnds = await sweptAcrossItsLoadsEnd(bus, heard);
	loadOn(bus, heard).starts("a");
	await runEnds();
	await after(FIRST_SWEEP_MS);

	const said = logLines().filter(
		(line) => line.unforgotten !== undefined || line.retold !== undefined,
	);
	expect(said, "the lines of the takes nobody heard at first").toMatchObject([
		{
			unforgotten: 3,
			unforgottenBranches: 1,
			why: expect.stringContaining("stale after session replacement"),
			unforgottenAsides: 1,
			waitsFor: "the next sweep",
		},
		{ retold: 3, retoldBranches: 1, retoldAsides: 1 },
	]);
});

it("keeps what two sweeps couldn't tell, and tells each by itself, the older first", async () => {
	vi.useRealTimers();
	// The later one is kept first, so the order told is the clock's.
	await keptUntoldAt(LATER, TOOK_LATER);
	await keptUntoldAt(EARLIER, TOOK);
	const heard: SweptTrees[] = [];

	await sweepAndLog({ claimed, swept: hearingInto(heard) });

	expect(heard, "each sweep's takes, by themselves").toEqual([
		TOLD,
		TOLD_LATER,
	]);
	expect(saidLine(), "the line of what it said").toMatchObject({
		retold: 4,
		retoldBranches: 2,
	});
	expect(waitingFiles(), "what still waits").toEqual([]);
});

it("has the folder they wait in said by no later sweep as one the harness never wrote", async () => {
	vi.useRealTimers();
	await keptUntoldAt(EARLIER, TOOK);
	expect(waitingFiles(), "the takes kept for the next sweep").toHaveLength(1);

	await sweepAndLog({ claimed, swept: hearingInto([]) });

	expect(existsSync(untoldDir()), "the folder stands, emptied").toBe(true);
	const own = logLines().filter((line) => line.ms !== undefined);
	expect(own, "each sweep's own line").toHaveLength(2);
	// It counted, so a folder it didn't know would be named.
	expect(own[1], "the later sweep's own line").toMatchObject({
		setAside: { folders: 0 },
	});
	expect(own[1], "the later sweep's own line").not.toHaveProperty(
		"unknownFolders",
	);
});

it("leaves waiting the sweep whose tell throws and removes the one it told", async () => {
	vi.useRealTimers();
	await keptUntoldAt(EARLIER, TOOK);
	await keptUntoldAt(LATER, TOOK_LATER);
	const heard: SweptTrees[] = [];

	await sweepAndLog({
		claimed,
		swept: (paths, branchesGone, asides) => {
			if (heard.length === 1) throw new Error("the quests couldn't be walked");
			hearingInto(heard)(paths, branchesGone, asides);
		},
	});

	const line = saidLine();
	expect(line, "the line of what it said and what waits").toMatchObject({
		retold: 3,
		retoldBranches: 1,
		retoldAsides: 1,
		unretold: 1,
		unretoldBranches: 1,
		why: "the quests couldn't be walked",
		waitsFor: "the next sweep",
	});
	expect(line?.unforgotten, "takes it counts as lost afresh").toBeUndefined();
	expect(waitingFiles(), "the files that still wait").toHaveLength(1);

	await sweepAndLog({ claimed, swept: hearingInto(heard) });

	expect(heard, "what holders heard once the tell held").toEqual([
		TOLD,
		TOLD_LATER,
	]);
	expect(waitingFiles(), "what still waits").toEqual([]);
});

it.skipIf(process.getuid?.() === 0)(
	"says in the log that a file it told wouldn't go, and tells it again",
	async () => {
		vi.useRealTimers();
		run.takes = [TOOK];
		await sweepAndLog({ claimed, swept: refused });
		const heard: SweptTrees[] = [];
		// A folder nothing can be taken from, as on a disk gone read-only.
		chmodSync(untoldDir(), 0o500);
		try {
			await sweepAndLog({ claimed, swept: hearingInto(heard) });
		} finally {
			chmodSync(untoldDir(), 0o700);
		}
		expect(saidLine(), "the line of what it said").toMatchObject({
			retold: 3,
			unremoved: expect.any(String),
		});

		await sweepAndLog({ claimed, swept: hearingInto(heard) });

		expect(heard, "what holders heard over the two sweeps").toEqual([
			TOLD,
			TOLD,
		]);
		expect(waitingFiles(), "what still waits").toEqual([]);
	},
);

it("passes over a file among them that holds no sweep's takes, and tells what waits beside it", async () => {
	vi.useRealTimers();
	run.takes = [TOOK];
	await sweepAndLog({ claimed, swept: refused });
	const stray = join(untoldDir(), "0-stray.json");
	writeFileSync(stray, '{"paths":"/src/repo"}');
	// A path in part: a holder forgets what lies under each, and every
	// tree lies under none.
	const inPart = join(untoldDir(), "0-in-part.json");
	writeFileSync(inPart, '{"paths":[""],"branchesGone":[],"asides":[]}');
	const noAsides = join(untoldDir(), "0-no-asides.json");
	writeFileSync(noAsides, '{"paths":["/src/repo/x"],"branchesGone":[]}');
	const heard: SweptTrees[] = [];

	await sweepAndLog({ claimed, swept: hearingInto(heard) });

	expect(heard, "what holders heard was taken").toEqual([TOLD]);
	expect(existsSync(stray), "the file that held no takes stands").toBe(true);
	expect(existsSync(inPart), "the file of a path in part stands").toBe(true);
	expect(existsSync(noAsides), "the file with no asides stands").toBe(true);
	expect(saidLine(), "the line of what it said").toMatchObject({
		retold: 3,
		passedOver: 3,
	});
});

it("tells a kept sweep's takes without an aside that names no whole tree or no ref", async () => {
	vi.useRealTimers();
	mkdirSync(untoldDir(), { recursive: true });
	const part = "/src/repo/.worktrees/part";
	writeFileSync(
		join(untoldDir(), "1-asides-in-part.json"),
		JSON.stringify({
			paths: [part],
			branchesGone: [],
			asides: [
				// Every listed tree lies under a path of nothing.
				{ path: "", ref: "refs/pi/aside/two", checkout: "/src/repo" },
				{ path: part, checkout: "/src/repo" },
			],
		}),
	);
	const heard: SweptTrees[] = [];

	await sweepAndLog({ claimed, swept: hearingInto(heard) });

	expect(heard, "what holders heard was taken").toEqual([
		{ paths: [part], branchesGone: [], asides: [] },
	]);
});

it("says why in the sweep's log where what it couldn't tell couldn't be kept either", async () => {
	vi.useRealTimers();
	run.takes = [TOOK];
	// A file where the folder would be made, so nothing is kept in it.
	mkdirSync(workState(), { recursive: true });
	writeFileSync(untoldDir(), "");
	const journal: string[] = [];

	await sweepAndLog({
		claimed,
		swept: refused,
		told: (why) => {
			journal.push(why);
		},
	});

	const [line] = logLines().filter((one) => one.unforgotten !== undefined);
	expect(line, "the line of the takes nobody heard").toMatchObject({
		unforgotten: 3,
		unkept: expect.any(String),
	});
	expect(line?.waitsFor, "what it says they wait for").toBeUndefined();
	// The log lies in the folder that couldn't keep them.
	expect(
		journal.filter((said) => said.includes('"unkept"')),
		"what the runner's journal was told of them",
	).toEqual([
		expect.stringMatching(
			/^holders weren't told what was taken: \{"unforgotten":3,/,
		),
	]);
});

it("fails a sweep whose handle pi refuses as its claims are asked, before anything is judged", async () => {
	const load = loadOn(createEventBus(), []);
	load.starts("a");
	run.takes = [TOOK];
	// As where a reload lands while the run waits to hear of a call: its
	// timer has fired, so no shutdown stops it.
	load.goesStale();

	await after(FIRST_SWEEP_MS);

	expect(run.answered, "runs that went on past their claims").toBe(0);
	expect(logLines(), "what the sweep logged").toMatchObject([
		{ failed: expect.stringContaining("stale after session replacement") },
	]);
});
