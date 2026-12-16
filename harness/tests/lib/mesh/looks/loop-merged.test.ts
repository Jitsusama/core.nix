/**
 * A change a keeper's loop merged for its writer: what a read of its
 * host keeps of the loop's mark and of the line the writer left, and
 * how the net under a merge nobody said judges it. What is kept of it
 * beside the change is in own-landed-merge.test.ts.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	ownQueryFor,
	type Stands,
	standsFrom,
} from "../../../../lib/mesh/looks/own-landed.ts";
import {
	judge,
	type Landed,
	UNTOLD_LINE,
} from "../../../../lib/mesh/looks/untold.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;
const PULL = "https://github.com/acme/widgets/pull/7";
const OID = "0123456789abcdef0123456789abcdef01234567";
const LINE = "Try the count on the home page.";

/** The message a loop ends a merge commit's with, the writer's `copied` lines above its mark. */
function loopMessage(...copied: string[]): string {
	return [
		"Merge pull request #7 from someone/a-change",
		"",
		"Count the Widgets Twice",
		"",
		...copied,
		"Merged-By-Loop: KEEPER1 for WRITER2",
	].join("\n");
}

/**
 * What GitHub says of pull request 7, merged as `message` says, to
 * `viewer` of `owner`'s repository: to nobody it names where `viewer`
 * is blank.
 */
function read(
	message: string,
	{ viewer = "acme", owner = "acme", parents = 2 } = {},
) {
	const [stands] = standsFrom(
		1,
		{
			data: {
				...(viewer === "" ? {} : { viewer: { login: viewer } }),
				p0: {
					owner: { login: owner },
					defaultBranchRef: { name: "main" },
					pullRequest: {
						state: "MERGED",
						mergedAt: new Date(NOON - 20 * MINUTE).toISOString(),
						baseRefName: "main",
						title: "Count the Widgets Twice",
						mergeCommit: {
							oid: OID,
							message,
							parents: { totalCount: parents },
						},
					},
				},
			},
		},
		NOON - MINUTE,
	);
	return stands as Stands;
}

const WITH_LINE = loopMessage(
	`Landing line: ${LINE}`,
	"Landing kind: interest",
	"Landing undo: put the setting back",
);

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "loop-merged-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** The quest's one change as kept, standing as `stands` says. */
function landed(stands: Stands): Landed {
	keepProposed(dir, QUEST, [PULL]);
	const [before] = ownChanges(dir, QUEST);
	if (before === undefined) throw new Error("the change is not kept");
	keepStands(before, stands);
	return ownChanges(dir, QUEST)[0] as Landed;
}

describe("GitHub's word of a merge a keeper's loop made", () => {
	it("is asked with who is signed in and whose each repository is", () => {
		const query = ownQueryFor([{ owner: "acme", repo: "widgets", number: 7 }]);

		expect(query).toContain("query { viewer { login } p0: repository(");
		expect(query).toContain("{ owner { login } defaultBranchRef { name }");
	});

	it("keeps the writer's line where the repository is the signed-in account's own", () => {
		expect(read(WITH_LINE, { viewer: "Acme", owner: "acme" }).byLoop).toEqual({
			person: LINE,
			noticeKind: "interest",
			undo: "put the setting back",
		});
	});

	// Elsewhere whoever merges could write the line, so it is never kept.
	it("keeps the mark alone where the repository is another's", () => {
		expect(read(WITH_LINE, { owner: "others" }).byLoop).toEqual({});
	});

	it("keeps the mark alone where its host doesn't say who is signed in", () => {
		expect(read(WITH_LINE, { viewer: "" }).byLoop).toEqual({});
	});

	it("keeps the mark alone of a loop's merge that copied no line", () => {
		expect(read(loopMessage()).byLoop).toEqual({});
	});

	it("reads no loop from a squash, or from a merge without the mark", () => {
		expect(read(WITH_LINE, { parents: 1 }), "a squash").not.toHaveProperty(
			"byLoop",
		);
		expect(
			read("Merge pull request #7 from someone/a-change"),
			"a merge typed in a shell",
		).not.toHaveProperty("byLoop");
	});
});

describe("what the net does of a change a keeper's loop merged", () => {
	it("says the landing with the line its writer left, on any machine", () => {
		expect(judge(landed(read(WITH_LINE)), { said: false }, NOON)).toEqual({
			judged: "kept",
			landing: {
				ref: "widgets#7",
				what: "Count the Widgets Twice",
				url: PULL,
				commit: OID,
				onto: "main",
				person: LINE,
				noticeKind: "interest",
				undo: "put the setting back",
			},
		});
	});

	it("works out the undoing where the writer left none", () => {
		const verdict = judge(
			landed(read(loopMessage(`Landing line: ${LINE}`))),
			{ said: false },
			NOON,
		);

		expect(verdict).toMatchObject({
			judged: "kept",
			landing: { person: LINE, undo: `git revert -m 1 ${OID}` },
		});
		expect("landing" in verdict && verdict.landing).not.toHaveProperty(
			"untold",
		);
	});

	// The merge was taken out of its writer's hands, so it is counted
	// as the road's and not as a session's silence.
	it("says one that carries no line untold, and as the loop's", () => {
		for (const stands of [
			read(loopMessage()),
			read(WITH_LINE, { owner: "others" }),
		]) {
			expect(judge(landed(stands), { said: false }, NOON)).toMatchObject({
				judged: "untold",
				landing: { person: UNTOLD_LINE, untold: true, byLoop: true },
			});
		}
	});

	it("says no loop of an untold merge that carries no mark", () => {
		const verdict = judge(
			landed(read("Merge pull request #7 from someone/a-change")),
			{ said: false },
			NOON,
		);

		expect(verdict).toMatchObject({ judged: "untold" });
		expect("landing" in verdict && verdict.landing).not.toHaveProperty(
			"byLoop",
		);
	});

	it("goes by a note a session of this machine kept before the loop's copy", () => {
		const note = {
			change: {
				provider: "github",
				repo: { key: "github:acme/widgets" },
				id: "7",
				label: "acme/widgets#7",
			},
			since: "2026-12-16T11:00:00.000Z",
			person: "The note's own line.",
		};
		const change = landed(read(WITH_LINE));

		expect(
			judge(change, { said: false, note: { note, kept: true } }, NOON),
			"its session still runs",
		).toEqual({ leave: true });
		expect(
			judge(change, { said: false, note: { note, kept: false } }, NOON),
			"its session ended",
		).toMatchObject({
			judged: "kept",
			landing: { person: "The note's own line." },
		});
	});

	it("says nothing more of one already said, or past its day", () => {
		const change = landed(read(WITH_LINE));

		expect(judge(change, { said: true }, NOON)).toEqual({ judged: "said" });
		expect(judge(change, { said: false }, NOON + DAY)).toEqual({
			judged: "old",
		});
	});
});
