/**
 * A tree sweep that failed, or left trees unjudged, says so into the
 * machine's count of its own pains, once a run, and a sweep that did
 * what it is for says nothing.
 *
 * On 10 December one machine's sweep "took four trees, left 52 ended
 * trees unjudged" and "took 16 trees in its thirteen runs", said only
 * in its own log and journal, which nobody read until the disk hurt.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import type { SweepOutcome } from "../../../lib/core/work/sweep.ts";
import { painsFolder } from "../../../lib/internal/pain/kept.ts";
import { signOf } from "../../../lib/internal/pain/met.ts";
import { markKept } from "../../../lib/internal/pain/sore.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { strainsKept } from "../../../lib/mesh/strain.ts";
import { painsIn } from "../../lib/internal/pain/support/seeded.ts";

const run = {
	/** What the next run comes to, where it reaches an end. */
	outcome: undefined as Partial<SweepOutcome> | undefined,
	/** What the next run throws, where it fails. */
	throws: undefined as string | undefined,
};

/** The door a program's pain is said through, which a case can shut or break. */
const door = { hangs: false, throws: false };

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (): Promise<SweepOutcome> => {
		if (run.throws !== undefined) throw new Error(run.throws);
		return {
			taken: [],
			refused: [],
			kept: [],
			dropped: [],
			branches: [],
			...run.outcome,
		};
	},
}));

vi.mock("../../../lib/internal/pain/said.ts", async (original) => {
	const real =
		await original<typeof import("../../../lib/internal/pain/said.ts")>();
	return {
		...real,
		sayProgramPain: (...asked: Parameters<typeof real.sayProgramPain>) => {
			if (door.throws) return Promise.reject(new Error("the door broke"));
			return door.hangs ? new Promise(() => {}) : real.sayProgramPain(...asked);
		},
	};
});

/** What the sweep's lines are kept under, where a tool's name is. */
const SWEEP = "program:tree-sweep";
const FAILED = "A sweep failed before its end";
const UNJUDGED = "A sweep left trees unjudged";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-pain-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.stubEnv("PI_SWEEP_ARMED", join(root, "armed"));
	// Whatever account runs the suite: as root the sweep says nothing.
	vi.spyOn(process, "getuid").mockReturnValue(1000);
	run.outcome = undefined;
	run.throws = undefined;
	door.hangs = false;
	door.throws = false;
});
afterEach(() => {
	vi.useRealTimers();
	vi.restoreAllMocks();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** One sweep as a runner asks it, and how it ended. */
function swept() {
	return sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [] }),
		swept: () => {},
	});
}

/** One sweep that comes to `outcome`, and how it ended. */
function sweeps(outcome: Partial<SweepOutcome> = {}) {
	run.throws = undefined;
	run.outcome = outcome;
	return swept();
}

/** One sweep that fails as it runs, and how it ended. */
function sweepFails() {
	run.throws = "the trees' records couldn't be read";
	return swept();
}

/** The words of each pain the machine's count holds, oldest first. */
function painsSaid(): unknown[] {
	return painsIn(painsFolder()).map((pain) => pain.words);
}

/** A tree a run kept for the next, as its outcome names it. */
const KEPT = { path: "/src/repo/.worktrees/left", why: "kept for the next" };

it("says a sweep that failed, as a program's own pain", async () => {
	expect(await sweepFails(), "how the sweep ended").toBe("failed");

	expect(painsIn(painsFolder())).toEqual([
		{
			kind: "failed",
			tool: SWEEP,
			words: FAILED,
			sign: signOf("failed", SWEEP, FAILED),
			at: expect.stringMatching(/^\d{4}-\d{2}-\d{2}T/u),
			session: "program",
		},
	]);
});

it("says a sweep that left idle snapshots unjudged", async () => {
	expect(
		await sweeps({ idleUnjudged: "the machine couldn't say who holds trees" }),
		"how the sweep ended",
	).toBe("partly");

	expect(painsSaid()).toEqual([UNJUDGED]);
});

it("says a sweep that left other providers' trees unjudged", async () => {
	expect(
		await sweeps({ othersUnjudged: "a judgement threw" }),
		"how the sweep ended",
	).toBe("partly");

	expect(painsSaid()).toEqual([UNJUDGED]);
});

it("says a sweep that stopped judging with ended trees left", async () => {
	expect(
		await sweeps({ kept: [KEPT], endedLeft: 52 }),
		"how the sweep ended",
	).toBe("ran");

	expect(painsSaid()).toEqual([UNJUDGED]);
});

it("says a sweep that stopped judging with another provider's trees left", async () => {
	expect(
		await sweeps({ kept: [KEPT], othersLeft: 232 }),
		"how the sweep ended",
	).toBe("ran");

	expect(painsSaid()).toEqual([UNJUDGED]);
});

it("says it once of a run that left trees unjudged every way", async () => {
	await sweeps({
		kept: [KEPT],
		endedLeft: 52,
		othersLeft: 232,
		idleUnjudged: "a take failed",
		othersUnjudged: "a judgement threw",
	});

	expect(painsSaid()).toEqual([UNJUDGED]);
});

it("says nothing of a sweep that kept trees by rule or left idle ones", async () => {
	// Kept by rule, left by a host's pace, and the idle share, which is
	// bounded by count on purpose: a run that took none.
	await sweeps({
		kept: [KEPT, KEPT],
		pacedLeft: 2,
		idleLeft: 7,
		idleWorktreesLeft: 3,
		idleProvidedLeft: 4,
		idlePast: true,
	});

	expect(painsSaid()).toEqual([]);
});

it("says nothing of a sweep that rested or found another running", async () => {
	expect(
		await sweeps({ rested: "a sweep ended 40 s ago" }),
		"how the one that rested ended",
	).toBe("rested");
	expect(
		await sweeps({ skipped: "another sweep is running" }),
		"how the one turned away ended",
	).toBe("skipped");

	expect(painsSaid()).toEqual([]);
});

it("says nothing of a sweep that stood down, before it began or part way", async () => {
	await sweeps({ stoodDownFor: "a call the person is on" });
	await sweeps({
		kept: [KEPT],
		endedLeft: 52,
		stoodDownFor: "a call the person is on",
	});
	await sweeps({ othersLeft: 232, stoodDownFor: "an armed switch" });

	expect(painsSaid()).toEqual([]);
});

it("makes the fifth alike in a day sore, marked for a session and kept as a strain", async () => {
	for (let time = 0; time < 5; time++) await sweepFails();

	const sign = signOf("failed", SWEEP, FAILED);
	expect(await markKept(painsFolder(), sign)).toMatchObject({
		program: true,
		met: 5,
		told: [],
	});
	expect(await strainsKept(stateDir("mesh-workflow"), Date.now())).toEqual([
		expect.objectContaining({
			strain: `strain/failed/${sign}`,
			moved: "stands",
			why: "the program tree-sweep said one pain of its own 5 times in a day",
		}),
	]);
});

it("counts a failed run and an unjudged one apart", async () => {
	for (let time = 0; time < 4; time++) await sweepFails();
	await sweeps({ kept: [KEPT], endedLeft: 3 });

	expect(
		await markKept(painsFolder(), signOf("failed", SWEEP, FAILED)),
		"the mark of four failed runs and one unjudged",
	).toBeUndefined();
});

it("ends as it did where the count can keep no line", async () => {
	// A file where the pains' folder would be made takes no line.
	mkdirSync(dirname(painsFolder()), { recursive: true });
	writeFileSync(painsFolder(), "");

	expect(await sweepFails(), "how the sweep ended").toBe("failed");
	expect(
		await sweeps({ idleUnjudged: "a take failed" }),
		"how the next ended",
	).toBe("partly");
});

it("ends as it did where the count's door throws", async () => {
	door.throws = true;

	expect(await sweepFails(), "how the sweep ended").toBe("failed");
	expect(
		await sweeps({ kept: [KEPT], endedLeft: 52 }),
		"how the next ended",
	).toBe("ran");
});

it("leaves no wait behind it once the count has answered", async () => {
	vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });

	await sweepFails();

	expect(painsSaid()).toEqual([FAILED]);
	expect(vi.getTimerCount(), "the waits still set").toBe(0);
});

it("says nothing as root, whose files the sessions couldn't use", async () => {
	vi.spyOn(process, "getuid").mockReturnValue(0);

	expect(await sweepFails(), "how the sweep ended").toBe("failed");

	expect(painsSaid()).toEqual([]);
});

it("waits two seconds and no longer on a count that never answers", async () => {
	door.hangs = true;
	// The run's own reads are real, and only its waits go by this clock.
	vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
	let end: string | undefined;
	const ended = sweepFails().then((how) => {
		end = how;
		return how;
	});
	// Until the run has come to its wait, or ended with none, by the real
	// clock, which a loaded disk's reads go by; a run that does neither
	// in five seconds fails the case below.
	const until = Date.now() + 5000;
	while (vi.getTimerCount() === 0 && end === undefined && Date.now() < until) {
		await new Promise((turn) => setImmediate(turn));
	}
	expect(vi.getTimerCount(), "the waits the run has set").toBe(1);

	await vi.advanceTimersByTimeAsync(1999);
	expect(end, "how it ended, a millisecond short of two seconds").toBe(
		undefined,
	);
	await vi.advanceTimersByTimeAsync(1);

	expect(await ended, "how the sweep ended").toBe("failed");
	expect(vi.getTimerCount(), "the timers the wait left behind it").toBe(0);
});
