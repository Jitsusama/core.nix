/**
 * A cell that ends itself lets go the time it named to be woken at:
 * a will is the word of a session that means to go on, and one left
 * standing names a wake for a session that is gone.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type OwnEnding,
	ownEnd,
} from "../../../extensions/mesh-workflow/tools/end-self.ts";
import { keepWill, willOf } from "../../../lib/mesh/own-wake.ts";

const NOW = Date.parse("2026-12-16T06:00:00Z");
const SESSION = "skiff-session";

let dir = "";
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "end-self-will-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A cell on no hypha, which ends at once, saying each close it asked. */
function cell(closed: string[]): OwnEnding {
	return {
		session: SESSION,
		cell: "SKIFF1",
		aliases: (address) => [address],
		quest: undefined,
		reading: {
			asker: { by: "no-quest" },
			open: 0,
			landed: { reached: 0, mergedOnly: 0, unknown: 0 },
			unanswered: [],
			waits: 0,
		},
		open: undefined,
		web: [],
		mayBeTheirs: async () => undefined,
		whose: async () => ({ whose: "person", serves: false }),
		dir,
		now: () => NOW,
		messagesSince: () => [],
		put: async () => ({ unsent: "it puts nothing on this road" }),
		row: {
			side: "laid",
			state: () => "gone",
			lay: async () => ({ written: false, said: "" }),
			settle: () => {
				// No row is laid on this road.
			},
		},
		journal: () => true,
		close: (by) => closed.push(by),
		stay: () => {
			// It never stays on this road.
		},
	};
}

describe("a cell ending itself that named a time to be woken at", () => {
	it("lets that time go as it ends", async () => {
		const closed: string[] = [];
		keepWill(dir, {
			session: SESSION,
			cell: "SKIFF1",
			since: NOW - 60_000,
			wakes_at: new Date(NOW + 24 * 60 * 60_000).toISOString(),
		});

		await ownEnd(cell(closed), {});

		expect(closed, "it ended").toHaveLength(1);
		expect(willOf(dir, SESSION)).toBeUndefined();
	});
});
