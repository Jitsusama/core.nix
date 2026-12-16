/**
 * A sweep's line in its log counts the trees set aside whole and names
 * each folder beside them the harness never wrote; a paced run takes
 * back the trees past their days, and one inside a host takes none.
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	realpathSync,
	rmSync,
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
		useSigns: () => ({ busyAmong: async () => new Set<string>() }),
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

/** One sweep, paced or in a host: its line in the log, and what it told. */
async function sweep(
	paced: boolean,
): Promise<{ line: Record<string, unknown>; told: string[] }> {
	const told: string[] = [];
	await sweepAndLog({
		claimed: () => ({ held: [], untilSpent: [], claimedBy: new Map() }),
		swept() {},
		told: (line) => told.push(line),
		...(paced ? { betweenIdleTakes: async () => {} } : {}),
	});
	const lines = readFileSync(join(work(), "sweep.log"), "utf8")
		.trim()
		.split("\n");
	return { line: JSON.parse(lines.at(-1) ?? "{}"), told };
}

/** Whether anything stands at `path`, in a word a failure can say. */
function there(path: string): "there" | "gone" {
	return existsSync(path) ? "there" : "gone";
}

/** Set the clock a day past the days a tree set aside stands. */
function pastTheDays(): void {
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(Date.now() + (SWEEP_NUMBERS.setAsideDays + 1) * 86_400_000);
}

it("says no tree is set aside, by number, where none is", async () => {
	const { line, told } = await sweep(true);

	expect(line.setAside).toEqual({
		folders: 0,
		files: 0,
		mb: 0,
		days: SWEEP_NUMBERS.setAsideDays,
	});
	expect(line.unknownFolders).toBeUndefined();
	expect(told.filter((one) => one.includes("set aside"))).toEqual([]);
});

it("counts the trees set aside, in its line and its journal", async () => {
	setAside("snapshot-a-0a1b2c3d");
	setAside("snapshot-b-4e5f6a7b");

	const { line, told } = await sweep(true);

	expect(line.setAside).toMatchObject({ folders: 2, files: 4, waiting: 2 });
	expect(told).toContain(
		"counted 2 trees set aside whole, 4 files in 0 MiB: took none, 2 under 7 days",
	);
});

it("tells a host's journal the count alone", async () => {
	setAside("snapshot-a-0a1b2c3d");

	expect((await sweep(false)).told).toContain(
		"counted 1 tree set aside whole, 2 files in 0 MiB",
	);
});

it("takes a tree past its days where it paces its removals, and says so", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();

	const { line, told } = await sweep(true);

	expect(line.setAside).toMatchObject({
		folders: 1,
		took: [{ path: stands, files: 2 }],
	});
	expect(there(stands)).toBe("gone");
	expect(told).toContain(
		"counted 1 tree set aside whole, 2 files in 0 MiB: took 1",
	);
});

it("takes none inside a host, however long one has stood", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();

	const { line } = await sweep(false);

	expect(line.setAside).toMatchObject({ folders: 1, files: 2 });
	expect((line.setAside as { took?: unknown }).took).toBeUndefined();
	expect(there(stands)).toBe("there");
});

it("takes none in a run that stood down, and counts all the same", async () => {
	const stands = setAside("snapshot-a-0a1b2c3d");
	pastTheDays();
	stand.outcome = { ...stand.outcome, stoodDownFor: "a switch standing armed" };

	const { line } = await sweep(true);

	expect(line.setAside).toMatchObject({ folders: 1 });
	expect(there(stands)).toBe("there");
});

it("names a folder beside the trees that the harness never wrote, and takes nothing of it", async () => {
	const laid = join(work(), "aside-1UEH9D", "e9c32a05-stale-2130");
	mkdirSync(laid, { recursive: true });
	writeFileSync(join(laid, "README.md"), "laid by hand\n");
	mkdirSync(join(work(), "cut"), { recursive: true });
	pastTheDays();

	const { line, told } = await sweep(true);

	expect(line.unknownFolders).toEqual([
		{ name: "aside-1UEH9D", files: 1, mb: 0 },
	]);
	expect(told).toContain(
		"found 1 folder in the work state folder that the harness never wrote, and takes nothing of it: aside-1UEH9D (1 file, 0 MiB)",
	);
	expect(there(join(laid, "README.md"))).toBe("there");
});

it("says nothing of them in a run that found another running", async () => {
	setAside("snapshot-a-0a1b2c3d");
	stand.outcome = { ...stand.outcome, skipped: "another sweep holds the lock" };

	const { line } = await sweep(true);

	expect(line.skipped).toBe("another sweep holds the lock");
	expect(line.setAside).toBeUndefined();
});
