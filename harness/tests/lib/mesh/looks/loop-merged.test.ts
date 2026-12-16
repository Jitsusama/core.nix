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
import {
	keptOfLeft,
	leftLine,
} from "../../../../lib/mesh/looks/left-quests.ts";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	ownQueryFor,
	type Stands,
	standsFrom,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { standsSaid } from "../../../../lib/mesh/looks/stands-kept.ts";
import {
	judge,
	type Landed,
	UNTOLD_LINE,
} from "../../../../lib/mesh/looks/untold.ts";
import { writtenByIn } from "../../../../lib/mesh/looks/written-by.ts";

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

/** An account as GitHub names one, or nothing of it where `login` is blank. */
function account(login: string): { login: string } | null {
	return login === "" ? null : { login };
}

/**
 * What GitHub says of pull request 7, merged as `message` says, to
 * `viewer` of a change `author` wrote in `owner`'s repository; a blank
 * one is an account GitHub names nothing of.
 */
function read(
	message: string,
	{ viewer = "acme", owner = "acme", author = "acme", parents = 2 } = {},
) {
	const [stands] = standsFrom(
		1,
		{
			data: {
				viewer: account(viewer),
				p0: {
					owner: account(owner),
					defaultBranchRef: { name: "main" },
					pullRequest: {
						state: "MERGED",
						mergedAt: new Date(NOON - 20 * MINUTE).toISOString(),
						baseRefName: "main",
						title: "Count the Widgets Twice",
						author: account(author),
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
	it("is asked with who is signed in, whose each repository is and who wrote each change", () => {
		const query = ownQueryFor([{ owner: "acme", repo: "widgets", number: 7 }]);

		expect(query).toContain("query { viewer { login } p0: repository(");
		expect(query).toContain("{ owner { login } defaultBranchRef { name }");
		expect(query).toContain("title author { login } mergeCommit {");
	});

	it("keeps the writer's line of the signed-in account's own change in its own repository", () => {
		expect(read(WITH_LINE, { viewer: "Acme", owner: "acme" }).byLoop).toEqual({
			person: LINE,
			noticeKind: "interest",
			undo: "put the setting back",
		});
	});

	// Elsewhere whoever writes or merges could write the line, so it is
	// never kept; nor where nobody is named, which is no match of names.
	it.each([
		["the repository is another's", { owner: "others" }],
		["another account wrote the change", { author: "others" }],
		["its host doesn't say who is signed in", { viewer: "" }],
		["its host names nobody at all", { viewer: "", owner: "", author: "" }],
	])("keeps the mark alone where %s", (_where, whose) => {
		expect(read(WITH_LINE, whose).byLoop).toEqual({});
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
	it.each([
		["the loop copied none", () => read(loopMessage())],
		["the line isn't one to show", () => read(WITH_LINE, { owner: "others" })],
	])("says one untold, and as the loop's, where %s", (_where, stands) => {
		const change = landed(stands());
		expect(change.stands.byLoop, "the mark alone is kept").toEqual({});

		expect(judge(change, { said: false }, NOON)).toMatchObject({
			judged: "untold",
			landing: { person: UNTOLD_LINE, untold: true, byLoop: true },
		});
	});

	// A quest with no session left is judged the same, and its landing
	// kept under no session: the writer's line where one came, and the
	// fixed line of a left quest, never untold, where none did.
	it("gives a quest with no session left the writer's line, or the left quest's own", () => {
		const whose = { quest: QUEST, machine: "skiff" };
		const said = judge(landed(read(WITH_LINE)), { said: false }, NOON);
		if (!("landing" in said) || said.landing === undefined) {
			throw new Error("no landing was judged");
		}

		const withLine = keptOfLeft(said.landing, NOON, whose);
		const without = keptOfLeft(
			{ ...said.landing, person: UNTOLD_LINE, untold: true, byLoop: true },
			NOON,
			whose,
		);

		expect(withLine).toMatchObject({ person: LINE, noSession: true });
		expect(without).toMatchObject({ person: leftLine(OID), noSession: true });
		expect(without).not.toHaveProperty("untold");
		expect(without).not.toHaveProperty("byLoop");
	});

	// A note of a comment that queued the change keeps no line.
	it("goes by the loop's line where a session's note kept none", () => {
		const note = {
			change: {
				provider: "github",
				repo: { key: "github:acme/widgets" },
				id: "7",
				label: "acme/widgets#7",
			},
			since: "2026-12-16T11:00:00.000Z",
		};

		expect(
			judge(
				landed(read(WITH_LINE)),
				{ said: false, note: { note, kept: false } },
				NOON,
			),
		).toMatchObject({
			judged: "kept",
			landing: { person: LINE, noticeKind: "interest" },
		});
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

// A carried change's row keeps its title only where the signed-in
// account wrote the change (untold.ts): a fenced command holds none
// of its credentials, so it can only name a change another wrote.
describe("GitHub's word of who wrote a change", () => {
	it("keeps who wrote the change, and that it is the signed-in account's own in its own repository", () => {
		expect(read(WITH_LINE, { viewer: "Acme" })).toMatchObject({
			author: "acme",
			own: true,
		});
	});

	// The keepers of another's repository can rewrite a change's title,
	// and nobody signed in is no match of names.
	it.each([
		["another account wrote the change", { author: "others" }, "others"],
		["the repository is another's", { owner: "others" }, "acme"],
		["its host doesn't say who is signed in", { viewer: "" }, "acme"],
	])("keeps the writer alone where %s", (_where, whose, author) => {
		const stands = read(WITH_LINE, whose);

		expect(stands.author).toBe(author);
		expect(stands).not.toHaveProperty("own");
	});

	it("keeps no writer where its host names none, whoever is signed in", () => {
		const stands = read(WITH_LINE, { author: "" });

		expect(stands).not.toHaveProperty("author");
		expect(stands).not.toHaveProperty("own");
	});

	// What another machine wrote of a change is text a reader can't
	// trust: whose account was signed in there is that machine's to know.
	it("takes no word from another machine's file that the change is this account's own", () => {
		const said = { state: "merged", readAt: NOON, author: "acme" };

		expect(standsSaid({ ...said, own: true })).toEqual(said);
	});

	it("reads the writer back from the change's file as it was kept", () => {
		const change = landed(read(loopMessage()));

		expect(change.stands).toMatchObject({ author: "acme", own: true });
	});

	// A file is whatever was written to it: nothing in it makes a
	// change the account's own that names no writer a host could give.
	it.each([
		["it names no writer", { own: true }],
		["its writer is no name", { author: 7, own: true }],
		[
			"its writer is more than one word",
			{ author: "acme and others", own: true },
		],
		[
			"its writer runs past a name's length",
			{ author: "a".repeat(101), own: true },
		],
	])(
		"reads no writer and nothing its own from a file where %s",
		(_where, kept) => {
			expect(writtenByIn(kept)).toEqual({});
		},
	);

	it("reads the change as its own only where the file says so outright", () => {
		expect(writtenByIn({ author: "Acme", own: "true" })).toEqual({
			author: "acme",
		});
	});
});
