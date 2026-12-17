/**
 * The left-behind marks the open list holds stand through a pass the
 * node gave no answer to: every session's pass rewrites the one list,
 * and one that isn't answered must not undo one that was.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	keepDesktopListsCurrent,
	questIndexPath,
	questsIn,
} from "../../../../extensions/quest-workflow/quest-index.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import { takenUpFrom } from "../../../../lib/internal/quest/discovery/left-behind.ts";
import type { LivenessSnapshot } from "../../../../lib/internal/quest/sessions/session-liveness.ts";

const BEGAN_HERE = "QEST-20260101-MISSON";
const LEFT = "QEST-20260101-CHILDQ";
const TAKEN_UP_AGAIN = "QEST-20260101-MIDDLE";

/** What an answered pass wrote of a quest kestrel left. */
const mark = { on: "kestrel", takenUp: "2026-01-01T09:00:00Z" };

let root: string;

/** An open quest's README. */
function quest(id: string, head: string, body: string): void {
	mkdirSync(join(root, id), { recursive: true });
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: quest\npriority: active\nrank: 1\nstarted: 2026-01-01\nupdated: 2026-01-01T03:00:00Z\nstatus: active\n${head}---\n\n${body}\n`,
	);
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-index-marks-"));
	clearDiscoveryCache();
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	clearDiscoveryCache();
});

describe("a pass the node gave no answer to", () => {
	it("keeps the mark the list held of a quest no session runs on here, and of no other", () => {
		quest(BEGAN_HERE, "", "# Began here");
		quest(LEFT, "", "# Began on kestrel");
		quest(
			TAKEN_UP_AGAIN,
			"sessions:\n  - id: s-here\n    status: active\n",
			"# Taken up again here",
		);
		const now = new Date("2026-01-02T00:00:00Z");
		const running: LivenessSnapshot = {
			now,
			activity: new Map([["s-here", now.toISOString()]]),
			observations: new Map(),
			conflicted: new Set(),
		};

		const listed = questsIn(
			discoverQuests(root).index,
			running,
			root,
			undefined,
			undefined,
			undefined,
			undefined,
			new Map([
				[LEFT, mark],
				[TAKEN_UP_AGAIN, mark],
			]),
		);

		expect(
			listed.find((entry) => entry.id === LEFT)?.leftBehind,
			"what an answered pass wrote stands",
		).toEqual(mark);
		expect(
			listed.find((entry) => entry.id === TAKEN_UP_AGAIN)?.sessions,
			"the case stands on a session read as running here",
		).toEqual(["s-here"]);
		expect(
			listed.find((entry) => entry.id === TAKEN_UP_AGAIN),
			"a quest a session runs on here is not left behind",
		).not.toHaveProperty("leftBehind");
		expect(
			listed.find((entry) => entry.id === BEGAN_HERE),
			"a quest the list held no mark of gains none",
		).not.toHaveProperty("leftBehind");
	});

	it("leaves in the written list the mark the pass before it wrote", async () => {
		const state = mkdtempSync(join(tmpdir(), "quest-index-marks-state-"));
		const before = process.env.XDG_STATE_HOME;
		process.env.XDG_STATE_HOME = state;
		try {
			quest(LEFT, "", "# Began on kestrel");
			const written = () =>
				JSON.parse(readFileSync(questIndexPath(), "utf8")).quests[0].leftBehind;

			await keepDesktopListsCurrent(root, async () =>
				takenUpFrom({
					made: "2026-01-03T12:00:00Z",
					quests: {
						[LEFT]: {
							began_on: "kestrel",
							taken_up: "2026-01-01T09:00:00Z",
							last_write: null,
							named_by: [],
						},
					},
				}),
			);
			const marked = written();
			await keepDesktopListsCurrent(root, async () => undefined);

			expect(marked, "the answered pass marks it").toEqual(mark);
			expect(written(), "the pass with no answer leaves the mark").toEqual(
				mark,
			);
		} finally {
			if (before === undefined) delete process.env.XDG_STATE_HOME;
			else process.env.XDG_STATE_HOME = before;
			rmSync(state, { recursive: true, force: true });
		}
	});
});
