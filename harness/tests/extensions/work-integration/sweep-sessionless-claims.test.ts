/**
 * A session's own sweep asking its holders which trees a claim keeps
 * no clean snapshot by, handing the library what they name, and
 * writing how many aged snapshots a claim kept unjudged. The library's
 * sweep is stood in for, so only what the extension asks, hands it and
 * writes of its outcome is read here.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { registerTreeSweeps } from "../../../extensions/work-integration/sweep.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/index.ts";
import type { SweepClaims, SweepDeps } from "../../../lib/core/work/sweep.ts";
import { installTestHost } from "../../support/session-host.ts";

/** The claims each stood-in sweep was handed. */
const handed: SweepClaims[] = [];

/** What the next stood-in sweep's outcome holds beyond nothing taken. */
let more: Record<string, unknown> = {};

vi.mock("../../../lib/internal/calls/probe.ts", () => ({
	askCall: async () => false,
}));

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async (deps: SweepDeps) => {
		handed.push(
			typeof deps.claims === "function" ? await deps.claims() : deps.claims,
		);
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
	root = mkdtempSync(join(tmpdir(), "sweep-sessionless-claims-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
	vi.useFakeTimers();
	handed.length = 0;
	more = {};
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

/** The trees each stood-in sweep was handed as kept by no claim, if pinned. */
const pinned = (): unknown[] =>
	handed.map((one) => ("held" in one ? one.idleMayTakePinned : undefined));

/** The one line the sweep wrote of its run. */
const line = (): unknown =>
	JSON.parse(
		readFileSync(
			join(root, "state", "pi", "agentic-harness.pi", "work", "sweep.log"),
			"utf8",
		).trim(),
	);

describe("a session's own sweep, of the trees a claim keeps no clean snapshot by", () => {
	it("offers its holders a list for them and hands the sweep what they name", async () => {
		const events = createEventBus();
		const offered: boolean[] = [];
		events.on(WORK_TREE_CLAIMS, (data) => {
			const claims = data as TreeClaims;
			offered.push(claims.idleMayTakePinned !== undefined);
			claims.untilSpent?.push("/trees/snapshot-a");
			claims.idleMayTakePinned?.push("/trees/snapshot-a");
		});

		await firstSweep(events);

		expect(offered).toEqual([true]);
		expect(handed).toEqual([
			expect.objectContaining({
				untilSpent: ["/trees/snapshot-a"],
				idleMayTakePinned: ["/trees/snapshot-a"],
			}),
		]);
	});

	it("waits for a holder that names them once its hyphae are signed afresh", async () => {
		const events = createEventBus();
		events.on(WORK_TREE_CLAIMS, (data) => {
			const claims = data as TreeClaims;
			claims.answering?.push(
				Promise.resolve().then(() => {
					claims.idleMayTakePinned?.push("/trees/snapshot-b");
				}),
			);
		});

		await firstSweep(events);

		expect(pinned()).toEqual([["/trees/snapshot-b"]]);
	});

	it("hands the sweep no list where no holder names any", async () => {
		await firstSweep();

		expect(pinned()).toEqual([undefined]);
	});

	it("writes nothing of aged snapshots a claim kept where it kept none", async () => {
		await firstSweep();

		expect(line()).not.toHaveProperty("idleClaimed");
	});

	it("writes how many aged snapshots a claim kept from being judged", async () => {
		more = { idleClaimed: 75 };

		await firstSweep();

		expect(line()).toMatchObject({ idleClaimed: 75 });
	});
});
