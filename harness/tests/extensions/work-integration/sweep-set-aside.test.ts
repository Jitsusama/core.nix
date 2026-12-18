/**
 * A sweep's log counts the trees set aside whole and names each folder
 * beside them the harness never wrote, in a line of its own after the
 * sweep's; a paced run takes back the trees past their days, and one
 * inside a host takes none.
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import { SWEEP_NUMBERS } from "../../../lib/core/work/sweep-numbers.ts";

const stand = vi.hoisted(() => ({
	/** What the library's sweep answers, a run at a time. */
	outcome: {} as object,
	/** What the machine says works in the trees asked about. */
	busy: (async () => new Set<string>()) as () => Promise<
		ReadonlySet<string> | undefined
	>,
	/** Set to have the count's own reading of the machine's signs fail. */
	signsFail: false,
}));

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async () => stand.outcome,
}));

// The machine's processes can't be read from a test's own namespace on
// every machine, and no test's tree has one working in it.
vi.mock(
	"../../../extensions/work-integration/use-signs.ts",
	async (original) => ({
		...(await original<
			typeof import("../../../extensions/work-integration/use-signs.ts")
		>()),
		// The sweep asks with the boot and the parks; the count with nothing.
		useSigns: (...sweeps: unknown[]) => {
			if (sweeps.length === 0 && stand.signsFail) {
				throw new Error("the signs\ncan't be read");
			}
			return { busyAmong: () => stand.busy() };
		},
	}),
);

let root: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "sweep-set-aside-")));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.stubEnv("PI_WORK_ROOT", work());
	stand.outcome = {
		taken: [],
		refused: [],
		kept: [],
		dropped: [],
		branches: [],
	};
	stand.busy = async () => new Set<string>();
	stand.signsFail = false;
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** The sweep's own folder, where its log lies and trees are set aside. */
function work(): string {
	return join(root, "state", "pi", "agentic-harness.pi", "work");
}

/** A tree set aside whole, as reclaim leaves one whose repository is gone. */
function setAside(name: string): string {
	const path = join(work(), "stranded", name);
	mkdirSync(join(path, "src"), { recursive: true });
	writeFileSync(join(path, ".git-was"), "gitdir: /gone/.git/worktrees/a\n");
	writeFileSync(join(path, "src", "main.ts"), "a checkout\n");
	return path;
}

/** What one sweep left: the lines it wrote to the log, and what it told. */
interface Swept {
	/** The sweep's own line, which counts the trees set aside. */
	ran: Record<string, unknown>;
	/** The line after it, of what a paced run took of them, where one was written. */
	took: Record<string, unknown>;
	told: string[];
	/** How often it paused before a tree. */
	paused: number;
}

/** One sweep, paced or in a host, with the log empty before it. */
async function sweep(
	paced: boolean,
	standsDownFor?: () => string | undefined,
): Promise<Swept> {
	const told: string[] = [];
	let paused = 0;
	rmSync(join(work(), "sweep.log"), { force: true });
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy: new Map() }),
		swept() {},
		told: (line) => told.push(line),
		...(standsDownFor === undefined ? {} : { standsDownFor }),
		...(paced
			? {
					betweenIdleTakes: async () => {
						paused += 1;
					},
				}
			: {}),
	});
	const lines = readFileSync(join(work(), "sweep.log"), "utf8")
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line) as Record<string, unknown>);
	expect(lines.length, "lines one sweep writes").toBeLessThanOrEqual(2);
	return { ran: lines[0] ?? {}, took: lines[1] ?? {}, told, paused };
}

/** Whether anything stands at `path`, in a word a failure can say. */
function there(path: string): "there" | "gone" {
	return existsSync(path) ? "there" : "gone";
}

/**
 * Set the clock a day past the days a tree set aside stands, and on
 * to an hour whose turn begins a take with the first tree by name.
 */
function pastTheDays(): void {
	const turns = 6 * 3_600_000;
	const past = Date.now() + (SWEEP_NUMBERS.setAsideDays + 1) * 86_400_000;
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(past - (past % turns) + turns);
}

it("says no tree is set aside, by number, in the sweep's own line and no other", async () => {
	const { ran, took, told } = await sweep(true);

	expect(ran.setAside).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	expect(ran.unknownFolders).toBeUndefined();
	expect(took).toEqual({});
	expect(told.filter((one) => one.includes("set aside"))).toEqual([]);
});

it("counts the trees set aside in its line, and says which wait in a line after it", async () => {
	setAside("snapshot-a-0a1b2c3d");
	setAside("snapshot-b-4e5f6a7b");

	const { ran, took, told } = await sweep(true);

	expect(ran.setAside).toEqual({
		folders: 2,
		files: 4,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	expect(took.setAside).toMatchObject({ folders: 2, waiting: 2 });
	expect(Object.keys(took).sort()).toEqual(["at", "ms", "pid", "setAside"]);
	expect(told).toContain("counted 2 trees set aside whole, 4 files in 0 MiB");
	expect(told).toContain(
		"took none of 2 trees set aside whole, 2 under 7 days",
	);
});

it("counts alone in a run that paces no removals, however long a tree has stood", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();

	const { ran, took, told } = await sweep(false);

	expect(ran.setAside).toMatchObject({ folders: 1, files: 2 });
	expect(took).toEqual({});
	expect(told.filter((one) => one.includes("set aside"))).toEqual([
		"counted 1 tree set aside whole, 2 files in 0 MiB",
	]);
	expect(there(stands)).toBe("there");
});

it("takes none past its days once the file that holds the machine's whole sweep is laid, though its tree sweep ended unheld", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();
	const hold = join(work(), "sweep-list-only");
	writeFileSync(hold, "sixteen days off\n");

	const { took, told } = await sweep(true);

	expect(took.setAside).toMatchObject({
		folders: 1,
		stoodDownFor: `the hold laid at ${hold}`,
	});
	expect(there(stands)).toBe("there");
	expect(told.at(-1)).toContain(`stood down for the hold laid at ${hold}`);
});

it("takes a tree past its days where it paces its removals, after its own line is written", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();

	const { ran, took, told } = await sweep(true);

	// As the run found them, before it took any.
	expect(ran.setAside).toMatchObject({ folders: 1, files: 2 });
	expect(took.setAside).toMatchObject({
		folders: 1,
		took: [{ path: stands, files: 2, unproven: true }],
	});
	expect(there(stands)).toBe("gone");
	expect(told.at(-1)).toBe("took 1 of 1 tree set aside whole");
});

it("moves what was no checkout's out beside the trees set aside, and says how much stands there", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	const late = new Date(Date.now() + 3_600_000);
	writeFileSync(join(stands, "notes.md"), "written by a reader\n");
	utimesSync(join(stands, "notes.md"), late, late);
	pastTheDays();

	const first = await sweep(true);
	const second = await sweep(false);

	const out = join(work(), "stranded-kept", "snapshot-a-0a1b2c3d");
	expect(readFileSync(join(out, "notes.md"), "utf8")).toBe(
		"written by a reader\n",
	);
	expect(first.took.setAside).toMatchObject({
		took: [{ keptOut: { at: out, files: 1, paths: ["notes.md"] } }],
		keptOut: { folders: 1, files: 1, mb: 0 },
	});
	const stood = `the oldest ${SWEEP_NUMBERS.setAsideDays + 1} days old`;
	expect(first.told.at(-1)).toBe(
		`took 1 of 1 tree set aside whole, what was moved out of trees that went stands in 1 folder, 1 file in 0 MiB, ${stood}`,
	);
	// And every sweep after counts it, a host's too.
	expect(second.ran.setAside).toMatchObject({
		folders: 0,
		keptOut: {
			folders: 1,
			files: 1,
			oldestDays: SWEEP_NUMBERS.setAsideDays + 1,
		},
	});
	expect(second.told).toContain(
		`counted 0 trees set aside whole, 0 files in 0 MiB: what was moved out of trees that went stands in 1 folder, 1 file in 0 MiB, ${stood}`,
	);
});

it("neither counts nor takes in a run that stood down", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();
	stand.outcome = { ...stand.outcome, stoodDownFor: "a switch standing armed" };

	const { ran, took, told } = await sweep(true);

	expect(ran.setAside).toBeUndefined();
	expect(told.filter((one) => one.includes("set aside"))).toEqual([]);
	expect(took).toEqual({});
	expect(there(stands)).toBe("there");
});

it("pauses before each tree it reads to take, and stands down between two where the run is told to", async () => {
	const first = setAside("snapshot-a-0a1b2c3d");
	const second = setAside("snapshot-b-4e5f6a7b");
	pastTheDays();
	let asked = 0;

	const { took, told, paused } = await sweep(true, () => {
		asked += 1;
		return asked > 1 ? "a switch standing armed" : undefined;
	});

	expect(took.setAside).toMatchObject({
		took: [{ path: first }],
		stoodDownFor: "a switch standing armed",
	});
	expect(told.at(-1)).toBe(
		"took 1 of 2 trees set aside whole, stood down for a switch standing armed",
	);
	expect(paused).toBe(1);
	expect(there(second)).toBe("there");
});

it("keeps every tree where the machine can't say what works in it, and says the first's reason", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();
	stand.busy = async () => undefined;

	const { told } = await sweep(true);

	expect(told.at(-1)).toBe(
		"took none of 1 tree set aside whole, kept 1 (this machine can't say whether something works in it, so it stays)",
	);
	expect(there(stands)).toBe("there");
});

it("leaves the sweep's own line on file where the take fails, and says so on one line", async () => {
	setAside("snapshot-a-0a1b2c3d");
	stand.signsFail = true;

	const { ran, took, told } = await sweep(true);

	expect(ran.setAside).toMatchObject({ folders: 1 });
	expect(took.setAside).toEqual({ failed: "the signs can't be read" });
	expect(told.at(-1)).toBe(
		"couldn't take back the trees set aside whole: the signs can't be read",
	);
});

it("names a folder beside the trees that the harness never wrote, and takes nothing of it", async () => {
	const laid = join(work(), "aside-1UEH9D", "e9c32a05-stale-2130");
	mkdirSync(laid, { recursive: true });
	writeFileSync(join(laid, "README.md"), "laid by hand\n");
	mkdirSync(join(work(), "cut"), { recursive: true });
	pastTheDays();

	const { ran, told } = await sweep(true);

	expect(ran.unknownFolders).toEqual([
		{ name: "aside-1UEH9D", files: 1, mb: 0 },
	]);
	expect(told).toContain(
		"found 1 folder in the work state folder that the harness never wrote, and takes nothing of it: aside-1UEH9D (1 file, 0 MiB)",
	);
	expect(there(join(laid, "README.md"))).toBe("there");
});

it("tells its journal a folder's name on one line, whatever a hand named it", async () => {
	mkdirSync(join(work(), "laid\npi-sweep: sweep took 40"), { recursive: true });

	const { told } = await sweep(false);

	expect(told.filter((one) => one.includes("\n"))).toEqual([]);
	expect(told).toContain(
		"found 1 folder in the work state folder that the harness never wrote, and takes nothing of it: laid pi-sweep: sweep took 40 (0 files, 0 MiB)",
	);
});

it("says nothing of them in a run that found another running", async () => {
	setAside("snapshot-a-0a1b2c3d");
	stand.outcome = { ...stand.outcome, skipped: "another sweep holds the lock" };

	const { ran, took } = await sweep(true);

	expect(ran.skipped).toBe("another sweep holds the lock");
	expect(ran.setAside).toBeUndefined();
	expect(took).toEqual({});
});
