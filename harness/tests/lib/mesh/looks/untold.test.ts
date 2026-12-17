/**
 * A merge nobody said: how the net judges a change found on trunk,
 * what the landing it says holds, and that each is judged once.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Queued } from "../../../../lib/internal/session/queued-notes.ts";
import { cameBy, keepCarried } from "../../../../lib/mesh/looks/carried.ts";
import { keepProposed } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../../../lib/mesh/looks/own-landed.ts";
import {
	judge,
	keepByFault,
	keepJudged,
	type Landed,
	toJudge,
	UNTOLD_LINE,
	UNTOLD_WAIT_MS,
	UNTOLD_WITHIN_MS,
	untoldTelling,
	wentByFault,
} from "../../../../lib/mesh/looks/untold.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const COMMIT = "0123456789abcdef0123456789abcdef01234567";
const PULL = "https://github.com/acme/widgets/pull/7";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "untold-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A change merged onto trunk twenty minutes before noon, as its host said. */
const MERGED: Stands = {
	state: "merged",
	readAt: NOON - MINUTE,
	mergedAt: NOON - 20 * MINUTE,
	onTrunk: true,
	base: "main",
	head: "someone/change-7",
	title: "Count the Widgets Twice",
	commit: COMMIT,
	mergeCommit: true,
	mergeRead: true,
};

/** The quest's change at `url`, kept as standing as `stands` says. */
function landed(stands: Stands, url = PULL): Landed {
	keepProposed(dir, QUEST, [url]);
	const [kept] = ownChanges(dir, QUEST).filter((one) => one.url === url);
	if (kept === undefined) throw new Error(`${url} is not kept`);
	keepStands(kept, stands);
	return { ...kept, stands };
}

/** A note a session kept of queueing the change. */
const NOTE: Queued = {
	change: {
		provider: "github",
		repo: { key: "github:acme/widgets" },
		id: "7",
		label: "acme/widgets#7",
	},
	since: "2026-12-16T11:00:00.000Z",
	person: "Try the count on the home page.",
	noticeKind: "interest",
};

describe("what the net does of a change found on trunk", () => {
	it("says a landing nobody said as untold, with what undoes it", () => {
		const verdict = judge(landed(MERGED), { said: false }, NOON);

		expect(verdict).toEqual({
			judged: "untold",
			landing: {
				ref: "widgets#7",
				what: "Count the Widgets Twice",
				url: PULL,
				commit: COMMIT,
				onto: "main",
				undo: `git revert -m 1 ${COMMIT}`,
				person: UNTOLD_LINE,
				untold: true,
			},
		});
		// The one line of it the person reads, cold, in what landed: no
		// word of the harness's own in it.
		expect(UNTOLD_LINE).toBe(
			"Merged without a word to you, so what it changes for you hasn't been said.",
		);
	});

	it("says the undoing in words where the commit isn't known for a merge commit", () => {
		const { mergeCommit: _, ...squashedOrRebased } = MERGED;

		const verdict = judge(landed(squashedOrRebased), { said: false }, NOON);

		expect(verdict).toMatchObject({
			landing: {
				undo: `revert ${COMMIT} on main, with -m 1 where it is a merge commit`,
			},
		});
	});

	// A merge typed in the shell after review_offer merge failed of it
	// is the tool's fault, counted apart from a session's side road.
	it("says an untold landing was by the tool's fault where it was marked so", () => {
		const change = landed(MERGED);
		expect(wentByFault(change.file), "before it is marked").toBe(false);

		keepByFault([change], `${PULL}/`, NOON);

		expect(wentByFault(change.file), "once marked").toBe(true);
		expect(judge(change, { said: false, byFault: true }, NOON)).toMatchObject({
			judged: "untold",
			landing: { untold: true, byFault: true },
		});
		const unmarked = judge(change, { said: false, byFault: false }, NOON);
		expect("landing" in unmarked && unmarked.landing).not.toHaveProperty(
			"byFault",
		);
	});

	it("marks nothing for a change the hypha never proposed", () => {
		const change = landed(MERGED);

		keepByFault([change], "https://github.com/acme/widgets/pull/8", NOON);

		expect(wentByFault(change.file), "the one it did propose").toBe(false);
	});

	it("names the change as its host's tools do where one claims it", () => {
		const verdict = judge(
			landed(MERGED, "https://changes.example/acme/widgets/41"),
			{ said: false, label: "quay/world#41" },
			NOON,
		);

		expect(verdict).toMatchObject({ landing: { ref: "world#41" } });
	});

	it("says nothing more of one a session said landed here", () => {
		expect(judge(landed(MERGED), { said: true }, NOON)).toEqual({
			judged: "said",
		});
	});

	it("says nothing of one whose merge commit review_offer made", () => {
		const verdict = judge(
			landed({ ...MERGED, byTool: true }),
			{ said: false },
			NOON,
		);

		expect(verdict).toEqual({ judged: "said" });
	});

	it("leaves one a running session noted as queued for that session to say", () => {
		const verdict = judge(
			landed(MERGED),
			{ said: false, note: { note: NOTE, kept: true } },
			NOON,
		);

		expect(verdict).toEqual({ leave: true });
	});

	it("says one an ended session noted with the line, kind and undoing it kept", () => {
		const verdict = judge(
			landed(MERGED),
			{
				said: false,
				note: {
					note: { ...NOTE, undo: "Run the migration back, then revert." },
					kept: false,
				},
			},
			NOON,
		);

		expect(verdict).toEqual({
			judged: "kept",
			landing: {
				ref: "widgets#7",
				what: "Count the Widgets Twice",
				url: PULL,
				commit: COMMIT,
				onto: "main",
				undo: "Run the migration back, then revert.",
				person: "Try the count on the home page.",
				noticeKind: "interest",
			},
		});
	});

	it("works the undoing out where an ended session's note gave none", () => {
		const verdict = judge(
			landed(MERGED),
			{ said: false, note: { note: NOTE, kept: false } },
			NOON,
		);

		expect(verdict).toMatchObject({
			judged: "kept",
			landing: { undo: `git revert -m 1 ${COMMIT}` },
		});
	});

	it.each([
		["nobody said", {}],
		["an ended session noted", { note: { note: NOTE, kept: false } }],
		["a running session noted", { note: { note: NOTE, kept: true } }],
	])("says nothing of a merge more than a day old that %s", (_, known) => {
		const old = {
			...MERGED,
			mergedAt: NOON - UNTOLD_WITHIN_MS - MINUTE,
		};

		expect(judge(landed(old), { said: false, ...known }, NOON)).toEqual({
			judged: "old",
		});
	});
});

describe("which changes the net judges", () => {
	it("waits ten minutes past the merge", () => {
		const fresh = landed({ ...MERGED, mergedAt: NOON - UNTOLD_WAIT_MS + 1 });

		expect(toJudge([fresh], NOON)).toEqual([]);
		expect(toJudge([fresh], NOON + 1)).toEqual([fresh]);
	});

	it("counts from when it was read as merged where its host says no time", () => {
		const { mergedAt: _, ...timeless } = MERGED;
		const read = landed({ ...timeless, readAt: NOON - UNTOLD_WAIT_MS });

		expect(toJudge([read], NOON)).toEqual([read]);
	});

	it.each([
		["open", { state: "open", readAt: NOON - 20 * MINUTE }],
		["closed", { state: "closed", readAt: NOON - 20 * MINUTE }],
		["merged beneath another", { ...MERGED, onTrunk: false }],
	] as const)("passes over a change that is %s", (_, stands) => {
		expect(toJudge([landed(stands)], NOON)).toEqual([]);
	});

	// A settled change is never read again, so one a version before the
	// net found merged holds no commit to undo it by, nor whose merge
	// it was: the first pass after a lay would say each of those untold.
	it("passes over one found merged before reads asked what it merged as", () => {
		const before: Stands = {
			state: "merged",
			readAt: NOON - 20 * MINUTE,
			mergedAt: NOON - 20 * MINUTE,
			onTrunk: true,
			base: "main",
		};

		expect(toJudge([landed(before)], NOON + 60 * MINUTE)).toEqual([]);
	});

	it("judges a change once, whichever session asks after", () => {
		const change = landed(MERGED);

		expect(keepJudged(change.file, "untold", NOON), "the first to judge").toBe(
			true,
		);
		expect(keepJudged(change.file, "said", NOON), "a second to judge").toBe(
			false,
		);

		expect(toJudge([change], NOON + MINUTE)).toEqual([]);
		expect(
			JSON.parse(readFileSync(change.file.replace(/\.json$/, ".told"), "utf8")),
		).toEqual({ v: 1, how: "untold", at: NOON });
	});

	it("leaves the record of what the hypha proposed as it was", () => {
		const change = landed(MERGED);

		keepJudged(change.file, "untold", NOON);

		expect(ownChanges(dir, QUEST).map((one) => one.url)).toEqual([PULL]);
	});
});

describe("what the net does of a change a carry brought into the record", () => {
	/** When the carry arrived: ten minutes before noon. */
	const CAME = NOON - 10 * MINUTE;

	/** The quest's change standing as `stands`, marked as carried at {@link CAME}. */
	function carried(stands: Stands, merged?: number): Landed {
		const change = landed(stands);
		keepCarried(change.file, CAME, merged);
		const [read] = ownChanges(dir, QUEST);
		if (read?.stands === undefined) throw new Error("it stands nowhere");
		return { ...read, stands: read.stands };
	}

	/** What is known of `change` with no landing kept and no note. */
	const known = (change: Landed) => ({ said: false, ...cameBy(change.file) });

	it("says nothing of one that merged before it came, and keeps it as carried", () => {
		const change = carried(MERGED);

		expect(judge(change, known(change), NOON)).toEqual({ judged: "carried" });
	});

	it("judges one the done file says merged as carried, never untold, on a host that gives no merge time", () => {
		const { mergedAt: _, ...untimed } = MERGED;
		const change = carried(untimed, CAME - 30 * MINUTE);

		expect(change.stands.mergedAt, "merged when its mark says").toBe(
			CAME - 30 * MINUTE,
		);
		expect(judge(change, known(change), NOON)).toEqual({ judged: "carried" });
	});

	it("says nothing of one whose host gives no merge time and whose mark gives none", () => {
		const { mergedAt: _, ...untimed } = MERGED;
		const change = carried({ ...untimed, readAt: NOON - 15 * MINUTE });

		expect(judge(change, known(change), NOON)).toEqual({ judged: "carried" });
	});

	it("says one its host says merged after it came, by its name and never its title", () => {
		const change = carried({ ...MERGED, mergedAt: CAME + MINUTE });

		const verdict = judge(change, known(change), NOON + 10 * MINUTE);

		expect(verdict).toMatchObject({
			judged: "untold",
			landing: {
				ref: "widgets#7",
				what: "widgets#7 merged",
				url: PULL,
				untold: true,
			},
		});
	});

	// A change their own account wrote in its own repository is one of
	// their sessions' making, as one this machine's tool put up is: its
	// title stands on their list on the same trust, whoever named it.
	it("says their own account's own by its title on their list, and by its name alone to its session", () => {
		const change = carried({
			...MERGED,
			mergedAt: CAME + MINUTE,
			author: "acme",
			own: true,
		});

		const verdict = judge(change, known(change), NOON + 10 * MINUTE);

		expect(verdict).toMatchObject({
			judged: "untold",
			landing: { ref: "widgets#7", what: "Count the Widgets Twice" },
		});
		if (!("landing" in verdict) || verdict.landing === undefined) {
			throw new Error("no landing was said");
		}
		const telling = untoldTelling(verdict.landing, true);
		expect(telling).toContain("widgets#7, widgets#7 merged, which this hypha");
		expect(telling).not.toContain("Count the Widgets Twice");
	});

	it("says one that is not their account's own by its name alone, whoever its file says wrote it", () => {
		const change = carried({
			...MERGED,
			mergedAt: CAME + MINUTE,
			author: "others",
		});

		expect(judge(change, known(change), NOON + 10 * MINUTE)).toMatchObject({
			landing: { what: "widgets#7 merged" },
		});
	});

	// A read keeps a loop's line only of the account's own change in its
	// own repository, so it is no word a done file chose; and such a
	// read says the change is the account's own, so its title stands.
	it("says one a keeper's loop merged after it came with the line its writer left, and its title", () => {
		const change = carried({
			...MERGED,
			mergedAt: CAME + MINUTE,
			author: "acme",
			own: true,
			byLoop: { person: "Try the count on the home page." },
		});

		const verdict = judge(change, known(change), NOON + 10 * MINUTE);

		expect(verdict).toMatchObject({
			judged: "kept",
			landing: {
				what: "Count the Widgets Twice",
				person: "Try the count on the home page.",
			},
		});
		expect("landing" in verdict && verdict.landing).not.toHaveProperty(
			"untold",
		);
	});

	it("says one an ended session here noted as queued with the note's line, by its name", () => {
		const change = carried(MERGED);

		const verdict = judge(
			change,
			{ ...known(change), note: { note: NOTE, kept: false } },
			NOON,
		);

		expect(verdict).toMatchObject({
			judged: "kept",
			landing: { what: "widgets#7 merged", person: NOTE.person },
		});
	});

	it("says nothing more of one a session said landed here, as of any change", () => {
		const change = carried({ ...MERGED, mergedAt: CAME + MINUTE });

		expect(
			judge(change, { ...known(change), said: true }, NOON + 10 * MINUTE),
		).toEqual({ judged: "said" });
	});

	it("judges a change this machine's own tool put up as it ever did", () => {
		const change = landed(MERGED);

		expect(cameBy(change.file)).toEqual({});
		expect(judge(change, known(change), NOON)).toMatchObject({
			judged: "untold",
			landing: { what: "Count the Widgets Twice" },
		});
	});
});

describe("what the reading session is told of an untold landing", () => {
	it("says what landed, that nobody said it, and what undoes it", () => {
		const verdict = judge(landed(MERGED), { said: false }, NOON);
		if (!("landing" in verdict) || verdict.landing === undefined) {
			throw new Error("no landing was said");
		}

		expect(untoldTelling(verdict.landing)).toBe(
			`widgets#7, Count the Widgets Twice, which this hypha put up, is merged, and nobody said it landed, so its person was told nothing of it. It is now on their list as a merge that told them nothing. In the reply that ends your next run, tell them what it changes for them, and that you revert it at their word. What undoes it: git revert -m 1 ${COMMIT}. Ask them nothing over it.`,
		);
	});

	it("says to work the undoing out where its host named no commit", () => {
		const { commit: _, mergeCommit: __, ...unnamed } = MERGED;
		const verdict = judge(landed(unnamed), { said: false }, NOON);
		if (!("landing" in verdict) || verdict.landing === undefined) {
			throw new Error("no landing was said");
		}

		expect(untoldTelling(verdict.landing)).toContain(
			"Its host named no commit, so work out what undoes it from the landed commit.",
		);
	});
});
