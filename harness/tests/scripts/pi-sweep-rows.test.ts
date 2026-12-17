/**
 * When pi-sweep ends the owner rows whose process is gone: last, after
 * a sweep that had its turn, with what the pass said told and its
 * trouble failing the run; and not at all after a sweep that had none.
 *
 * A file of its own beside pi-sweep-outside.test.ts, since here the
 * sweep and the pass are each stood in for whole, where that file
 * drives the sweep itself.
 */

import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { SweepEnd } from "../../extensions/work-integration/sweep.ts";
import type { RowsSaid } from "../../extensions/work-integration/sweep-rows.ts";
import { exitCodeOf, sweepOutside } from "../../scripts/pi-sweep.ts";

/** How the stood-in sweep ends, what the pass says, and what ran when. */
const seen = vi.hoisted(() => ({
	quests: "",
	end: "ran" as SweepEnd,
	rows: { lines: [] } as RowsSaid,
	order: [] as string[],
}));

vi.mock("../../extensions/quest-workflow/config.ts", () => ({
	questsRootNow: async () => seen.quests,
}));

vi.mock("../../lib/core/work/busy-among.ts", async (original) => ({
	...(await original<object>()),
	seesEveryProcess: async () => true,
	listsFirstProcess: async () => true,
}));

vi.mock("../../lib/internal/calls/probe.ts", () => ({
	askCall: async () => false,
}));

vi.mock("../../extensions/work-integration/sweep.ts", async (original) => ({
	...(await original<object>()),
	sweepAndLog: async () => {
		seen.order.push("sweep");
		return seen.end;
	},
}));

vi.mock("../../extensions/work-integration/sweep-rows.ts", () => ({
	endRowsAndLog: async () => {
		seen.order.push("rows");
		return seen.rows;
	},
}));

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "pi-sweep-rows-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
	seen.quests = join(root, "quests");
	mkdirSync(seen.quests);
	seen.end = "ran";
	seen.rows = { lines: [] };
	seen.order.length = 0;
});
afterEach(() => {
	vi.unstubAllEnvs();
	vi.restoreAllMocks();
	rmSync(root, { recursive: true, force: true });
});

/** One run, with every line it told its journal. */
async function run() {
	const told = vi.spyOn(process.stderr, "write").mockReturnValue(true);
	const swept = await sweepOutside({ env: {} });
	return { swept, told: told.mock.calls.map(([line]) => String(line)) };
}

it.each(["ran", "partly"] as const)(
	"ends rows last, once a sweep that %s has made its takes",
	async (end) => {
		seen.end = end;
		seen.rows = { lines: ["ended 2 owner rows whose process had gone"] };

		const { swept, told } = await run();

		expect(seen.order, "no tree goes by a row ended that run").toEqual([
			"sweep",
			"rows",
		]);
		expect(told).toContain(
			"pi-sweep: ended 2 owner rows whose process had gone\n",
		);
		expect(swept.troubles).toEqual([]);
	},
);

it("fails the run whose pass found an end on a row that runs", async () => {
	const trouble = "took an end off 1 owner row whose process runs";
	seen.rows = { lines: [trouble], trouble };

	const { swept } = await run();

	expect(swept).toEqual({ end: "ran", troubles: [trouble] });
	expect(exitCodeOf(swept), "so its unit fails, and is read").toBe(1);
});

it.each(["rested", "skipped", "failed"] as const)(
	"ends no row after a sweep that %s: it had no turn",
	async (end) => {
		seen.end = end;

		await run();

		expect(seen.order).toEqual(["sweep"]);
	},
);
