/**
 * What a session's own sweep asks the library for where it paces its
 * takes, and what it says of a paced run: bounded where no sweeper
 * outside the hosts has said it starts, as it was where one has, and
 * told why a holder's claims couldn't all be read. Its line also says
 * the boot it judged by. The library's sweep and the machine's boot
 * are stood in for, so only what the extension hands the sweep and
 * writes of its outcome is read here.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	registerTreeSweeps,
	sweepAndLog,
	sweepLockPath,
} from "../../../extensions/work-integration/sweep.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/index.ts";
import type { SweepClaims, SweepDeps } from "../../../lib/core/work/sweep.ts";
import { markSweeperHere } from "../../../lib/core/work/sweep-rest.ts";
import { installTestHost } from "../../support/session-host.ts";

/** What each stood-in sweep was handed of its pacing, and its claims. */
const handed: {
	paused: boolean;
	most: number | undefined;
	finishes: boolean;
	claims: SweepClaims;
}[] = [];

/** What the next stood-in sweep's outcome holds beyond nothing taken. */
let more: Record<string, unknown> = {};

/** When the stood-in machine says it booted. */
const boot = vi.hoisted(() => ({ at: undefined as number | undefined }));

vi.mock("../../../lib/internal/machine/booted.ts", async (original) => ({
	...(await original<
		typeof import("../../../lib/internal/machine/booted.ts")
	>()),
	machineBooted: () => boot.at,
}));

vi.mock("../../../lib/internal/calls/probe.ts", () => ({
	askCall: async () => false,
}));

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (deps: SweepDeps) => {
		handed.push({
			paused: deps.betweenIdleTakes !== undefined,
			most: deps.pacedTakes,
			finishes: deps.treesDir !== undefined,
			claims:
				typeof deps.claims === "function" ? await deps.claims() : deps.claims,
		});
		return {
			taken: [],
			refused: [],
			kept: [],
			dropped: [],
			branches: [],
			...more,
		};
	},
}));

let root: string;
let host: ReturnType<typeof installTestHost>;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "sweep-host-paced-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.useFakeTimers();
	handed.length = 0;
	more = {};
	boot.at = Date.parse("2026-12-05T03:49:19Z");
	host = installTestHost();
});

afterEach(() => {
	host.dispose();
	vi.useRealTimers();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

type Hook = (event: unknown, ctx: unknown) => unknown;

/** Starts one session's sweeps on `events` and lets its first one run. */
async function firstSweep(events = createEventBus()): Promise<void> {
	const hooks: Hook[] = [];
	registerTreeSweeps({
		on: (name: string, fn: Hook) => {
			if (name === "session_start") hooks.push(fn);
		},
		events,
	} as never);
	for (const fn of hooks) {
		fn({ reason: "startup" }, { sessionManager: { getSessionId: () => "a" } });
	}
	await vi.advanceTimersByTimeAsync(3 * 60 * 1000);
}

/** The one line the sweep wrote of its run. */
const line = (): unknown =>
	JSON.parse(
		readFileSync(
			join(root, "state", "pi", "agentic-harness.pi", "work", "sweep.log"),
			"utf8",
		).trim(),
	);

describe("a session's own sweep", () => {
	it("paces where no sweeper outside has said it starts here, five tries a run, finishing stopped removals", async () => {
		await firstSweep();

		expect(
			handed.map(({ paused, most, finishes }) => ({ paused, most, finishes })),
		).toEqual([{ paused: true, most: 5, finishes: true }]);
	});

	it("is as it was where a sweeper outside has said it starts here", async () => {
		// One loading none of this host's providers, so the host still sweeps.
		markSweeperHere(sweepLockPath(), Date.now() - 60 * 1000, [
			"another-provider",
		]);

		await firstSweep();

		expect(
			handed.map(({ paused, most, finishes }) => ({ paused, most, finishes })),
		).toEqual([{ paused: false, most: undefined, finishes: false }]);
	});

	it("hands the sweep why a holder's claims couldn't all be read", async () => {
		const unread = "a quest was left out of the reading of the quests";
		const events = createEventBus();
		events.on(WORK_TREE_CLAIMS, (data) => {
			(data as TreeClaims).unread = unread;
		});

		await firstSweep(events);

		expect(handed.map((one) => one.claims)).toEqual([
			expect.objectContaining({ unread }),
		]);
	});

	it("says how many trees a paced run left untried, and the claims it couldn't read", async () => {
		const unread = "a quest was left out of the reading of the quests";
		more = { pacedLeft: 3, pacedUnread: unread };

		await firstSweep();

		expect(line()).toMatchObject({ pacedLeft: 3, pacedUnread: unread });
	});

	it.each([
		[
			"when the machine says it booted",
			1796442559000,
			"2026-12-05T03:49:19.000Z",
		],
		["that the machine says no boot, as null", undefined, null],
	])("says %s, the boot its run judged by", async (_, at, booted) => {
		boot.at = at;

		await firstSweep();

		expect(line()).toMatchObject({ booted });
	});
});

describe("a runner outside the hosts", () => {
	it("is left unbounded, finishing stopped removals", async () => {
		await sweepAndLog({
			claimed: () => ({ held: [], untilSpent: [] }),
			swept() {},
			betweenIdleTakes: async () => {},
		});

		expect(
			handed.map(({ paused, most, finishes }) => ({ paused, most, finishes })),
		).toEqual([{ paused: true, most: undefined, finishes: true }]);
	});
});
