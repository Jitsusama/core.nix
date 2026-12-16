/**
 * Which live hyphae somebody still works on, as the taking of kept
 * work asks it: every live hypha is read, whether or not it lists a
 * tree, and a reading that isn't whole says why.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { livingHyphae } from "../../../../extensions/quest-workflow/sessions/living-hyphae.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import type { RecordSeen } from "../../../../lib/internal/quest/sessions/last-living.ts";

const DAY = 24 * 60 * 60 * 1000;
const NOW = Date.parse("2026-12-16T12:00:00.000Z");
const WEEK = SWEEP_NUMBERS.sessionlessHyphaDays * DAY;
const OVER_A_WEEK_AGO = new Date(NOW - WEEK - 60_000).toISOString();
const INSIDE_THE_WEEK = new Date(NOW - WEEK + 60_000).toISOString();

const BENCHED = "QEST-20261101-AAAAAA";
const WORKED = "QEST-20261101-BBBBBB";
const SEALED = "QEST-20261101-CCCCCC";

let root: string;

beforeEach(() => {
	clearDiscoveryCache();
	root = mkdtempSync(join(tmpdir(), "living-hyphae-"));
});

afterEach(() => {
	clearDiscoveryCache();
	rmSync(root, { recursive: true, force: true });
});

/** Write hypha `id` whose one session started at `started`, listing `trees`. */
function hypha(
	id: string,
	started: string,
	trees: readonly string[] = [],
	status = "active",
): void {
	mkdirSync(join(root, id), { recursive: true });
	const listed = trees
		.map(
			(path) =>
				`  - path: ${path}\n    providerId: git-worktree\n` +
				`    repoRoot: ${path}\n    origin: adopted\n`,
		)
		.join("");
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: quest\nstatus: ${status}\npriority: active\n` +
			"rank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n" +
			`sessions:\n  - id: s-${id}\n    started: ${started}\n    status: detached\n` +
			(listed === "" ? "" : `trees:\n${listed}`) +
			"---\n\n# A hypha\n\n## Summary\n\nA hypha.\n",
	);
}

/** The reading, this machine holding `seen` and its unread records touched at `unreadAt`. */
function read(
	seen: readonly RecordSeen[] = [],
	unreadAt = Number.NEGATIVE_INFINITY,
) {
	return livingHyphae(root, {
		records: () => ({ seen: [...seen], unreadAt }),
		now: () => NOW,
	});
}

it("names each live hypha with a session inside the week and the trees it lists, a tree or none", async () => {
	hypha(WORKED, INSIDE_THE_WEEK, ["/trees/skiff"]);
	hypha("QEST-20261101-DDDDDD", INSIDE_THE_WEEK);
	hypha(BENCHED, OVER_A_WEEK_AGO, ["/trees/tern"]);

	expect(await read()).toEqual({
		living: [
			{ id: WORKED, trees: ["/trees/skiff"] },
			{ id: "QEST-20261101-DDDDDD", trees: [] },
		],
	});
});

it("names no hypha that is sealed, however lately its session started", async () => {
	hypha(SEALED, INSIDE_THE_WEEK, ["/trees/skiff"], "concluded");

	expect(await read()).toEqual({ living: [] });
});

it("says why where a record that wouldn't read may hide a living session", async () => {
	hypha(BENCHED, OVER_A_WEEK_AGO);

	expect(await read([], Date.parse(INSIDE_THE_WEEK))).toEqual({
		unread: `a session record that wouldn't read was touched at ${INSIDE_THE_WEEK}, inside the week`,
	});
	expect(await read([], Number.POSITIVE_INFINITY)).toEqual({
		unread: "a registry of session records couldn't be listed or looked at",
	});
	expect(
		await read([], Date.parse(OVER_A_WEEK_AGO)),
		"one untouched for over a week hides none",
	).toEqual({ living: [] });
});

it("reads a root that isn't there as unread, never as nobody living", async () => {
	// A shared store that dropped out since the sweep began: read as
	// whole it would say every hypha had ended.
	const gone = join(root, "gone");

	const said = await livingHyphae(gone, {
		records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
		now: () => NOW,
	});

	expect(said).toEqual({ unread: `the quests aren't at ${gone}` });
});

it("says why where a hypha's folder was left out of the walk", async () => {
	hypha(WORKED, INSIDE_THE_WEEK);
	mkdirSync(join(root, "QEST-20261101-EEEEEE"));
	writeFileSync(join(root, "QEST-20261101-EEEEEE", "README.md"), "no hypha");

	expect(await read()).toEqual({
		unread: expect.stringContaining(
			"QEST-20261101-EEEEEE can't be read for its claims",
		),
	});
});
