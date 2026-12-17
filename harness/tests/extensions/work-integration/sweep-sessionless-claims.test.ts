/**
 * A session's own sweep asking its holders which trees a claim keeps
 * no clean snapshot by, handing the library what they name, and
 * writing how many aged snapshots a claim kept unjudged. The library's
 * sweep is stood in for where a line is read, so only what the
 * extension writes of its outcome is read there.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sweepAndLog } from "../../../extensions/work-integration/sweep.ts";
import { holdsAsked } from "../../../extensions/work-integration/sweep-holds.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/index.ts";

/** What the stood-in sweep's outcome holds beyond nothing taken. */
let more: Record<string, unknown> = {};

/** A sweep's outcome that took, refused and kept nothing. */
const NOTHING = { taken: [], refused: [], kept: [], dropped: [], branches: [] };

vi.mock("../../../lib/core/work/sweep.ts", () => ({
	sweepEndedTrees: async () => ({ ...NOTHING, ...more }),
}));

/** A bus on which one holder answers the sweep's question by `answer`. */
function heldBy(answer: (claims: TreeClaims) => void) {
	const events = createEventBus();
	events.on(WORK_TREE_CLAIMS, (data) => answer(data as TreeClaims));
	return events;
}

describe("a session's own sweep, of the trees a claim keeps no clean snapshot by", () => {
	it("offers its holders a list for them and hands the sweep what they name", async () => {
		const offered: boolean[] = [];

		const holds = await holdsAsked(
			heldBy((claims) => {
				offered.push(claims.idleMayTakePinned !== undefined);
				claims.untilSpent?.push("/trees/snapshot-a");
				claims.idleMayTakePinned?.push("/trees/snapshot-a");
			}),
		);

		expect(offered).toEqual([true]);
		expect(holds).toMatchObject({
			untilSpent: ["/trees/snapshot-a"],
			idleMayTakePinned: ["/trees/snapshot-a"],
		});
	});

	it("waits for a holder that names them once its hyphae are signed afresh", async () => {
		const holds = await holdsAsked(
			heldBy((claims) => {
				claims.answering?.push(
					Promise.resolve().then(() => {
						claims.idleMayTakePinned?.push("/trees/snapshot-b");
					}),
				);
			}),
		);

		expect(holds.idleMayTakePinned).toEqual(["/trees/snapshot-b"]);
	});

	it("hands the sweep no list where no holder names any", async () => {
		const holds = await holdsAsked(createEventBus());

		expect(holds).not.toHaveProperty("idleMayTakePinned");
	});
});

describe("the line a sweep writes, of aged snapshots a claim kept", () => {
	let root: string;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "sweep-sessionless-claims-"));
		vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
		vi.stubEnv("XDG_DATA_HOME", join(root, "data"));
		more = {};
	});

	afterEach(() => {
		vi.unstubAllEnvs();
		rmSync(root, { recursive: true, force: true });
	});

	/** The one line a sweep that held nothing wrote of its run. */
	async function line(): Promise<unknown> {
		await sweepAndLog({
			claimed: () => ({ held: [], untilSpent: [] }),
			swept() {},
		});
		const log = join(root, "state", "pi", "agentic-harness.pi", "work");
		return JSON.parse(readFileSync(join(log, "sweep.log"), "utf8").trim());
	}

	it("says nothing of them where a claim kept none", async () => {
		expect(await line()).not.toHaveProperty("idleClaimed");
	});

	it("says how many a claim kept from being judged", async () => {
		more = { idleClaimed: 75 };

		expect(await line()).toMatchObject({ idleClaimed: 75 });
	});
});
