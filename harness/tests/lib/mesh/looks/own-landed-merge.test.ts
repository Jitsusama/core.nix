/**
 * What a read that finds a change merged keeps of the merge itself:
 * what the change is called, the commit it merged as, whether that is
 * a merge commit and whether `review_offer merge` or a keeper's loop
 * made it. The net under a merge nobody said (untold.ts) goes by
 * these.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	type OwnChange,
	ownChanges,
	type Stands,
	standsFrom,
	standsOf,
} from "../../../../lib/mesh/looks/own-landed.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const PULL = "https://github.com/acme/widgets/pull/7";
const OID = "0123456789abcdef0123456789abcdef01234567";

/** A change merged onto trunk by `review_offer merge`, with all a read keeps of it. */
const BY_TOOL: Stands = {
	state: "merged",
	readAt: NOON,
	onTrunk: true,
	base: "main",
	title: "Count the Widgets Twice",
	commit: OID,
	mergeCommit: true,
	byTool: true,
	mergeRead: true,
	moves: "both",
};

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "own-landed-merge-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** The one change the quest proposed, as kept. */
function kept(): OwnChange {
	const [change] = ownChanges(dir, QUEST);
	if (change === undefined) throw new Error("the change is not kept");
	return change;
}

/** How GitHub's answer says a merged pull request stands, by its merge commit. */
function merged(mergeCommit: unknown) {
	return standsFrom(
		1,
		{
			data: {
				p0: {
					defaultBranchRef: { name: "main" },
					pullRequest: {
						state: "MERGED",
						baseRefName: "main",
						title: "Count the\n  Widgets Twice",
						mergeCommit,
					},
				},
			},
		},
		NOON,
	)[0];
}

describe("GitHub's word of a pull request found merged", () => {
	const ours =
		"Merge pull request #7 from someone/a-change\n\nCount the Widgets Twice\n\nCo-Authored-By: AI (Claude Opus 5.5 via Pi) <noreply@pi.dev>\n";

	it("says what it is called and the commit it merged as", () => {
		expect(
			merged({
				oid: OID.toUpperCase(),
				message: ours,
				parents: { totalCount: 2 },
			}),
			"a merge commit review_offer made",
		).toEqual(BY_TOOL);
	});

	it("says a merge commit typed in a shell is no tool's", () => {
		const typed = merged({
			oid: OID,
			message: "Merge pull request #7 from someone/a-change",
			parents: { totalCount: 2 },
		});

		expect(typed).toMatchObject({ commit: OID, mergeCommit: true });
		expect(typed).not.toHaveProperty("byTool");
	});

	// A squash gathers the trailers of the commits it squashed, which
	// every commit a session makes carries, so its message tells nothing.
	it("reads nothing of who made a squash from its message", () => {
		const squashed = merged({
			oid: OID,
			message: ours,
			parents: { totalCount: 1 },
		});

		expect(squashed).toMatchObject({ commit: OID });
		expect(squashed).not.toHaveProperty("mergeCommit");
		expect(squashed).not.toHaveProperty("byTool");
	});

	it("keeps no commit where what it names is none", () => {
		const unnamed = merged({ oid: "not a commit" });

		expect(unnamed).not.toHaveProperty("commit");
		expect(unnamed, "read all the same").toMatchObject({ mergeRead: true });
	});
});

describe("another host's word of a change found merged", () => {
	it("keeps what such a host calls it and the commit it merged as", () => {
		expect(
			standsOf(
				{
					state: "merged",
					base: "main",
					title: "Count the Widgets Twice",
					mergeCommit: OID,
				},
				NOON,
			),
		).toEqual({
			state: "merged",
			readAt: NOON,
			onTrunk: true,
			base: "main",
			title: "Count the Widgets Twice",
			commit: OID,
			mergeRead: true,
			moves: "both",
		});
	});

	it("keeps no commit of a change that hasn't merged", () => {
		const open = standsOf({ state: "open", mergeCommit: OID }, NOON);

		expect(open).not.toHaveProperty("commit");
		expect(open).not.toHaveProperty("mergeRead");
	});
});

describe("what is kept of a merge beside the change", () => {
	it("is read back whole", () => {
		keepProposed(dir, QUEST, [PULL]);

		keepStands(kept(), BY_TOOL);

		expect(kept().stands).toEqual(BY_TOOL);
	});

	// A settled change is never read again, so what a version before
	// this one kept is all that will ever be known of it.
	it("says nothing of the merge where an earlier version kept it", () => {
		keepProposed(dir, QUEST, [PULL]);
		const before = { v: 1, state: "merged", readAt: NOON, onTrunk: true };
		writeFileSync(
			kept().file.replace(/\.json$/, ".state"),
			JSON.stringify(before),
		);

		expect(kept().stands).toEqual({
			state: "merged",
			readAt: NOON,
			onTrunk: true,
		});
	});

	it("reads back a loop's mark with the line its writer left", () => {
		keepProposed(dir, QUEST, [PULL]);
		const { byTool: _, ...merged } = BY_TOOL;
		const byLoop = {
			person: "Try the count.",
			noticeKind: "interest",
		} as const;

		keepStands(kept(), { ...merged, byLoop });

		expect(kept().stands).toEqual({ ...merged, byLoop });
	});

	// The file is whatever was written to it.
	it("reads back of a loop's line only what a line may hold", () => {
		keepProposed(dir, QUEST, [PULL]);
		const byLoop = { person: "Try\nthe count.", noticeKind: "needs", undo: 3 };
		writeFileSync(
			kept().file.replace(/\.json$/, ".state"),
			JSON.stringify({ v: 1, state: "merged", readAt: NOON, byLoop }),
		);

		expect(kept().stands?.byLoop).toEqual({ person: "Try the count." });
	});
});
