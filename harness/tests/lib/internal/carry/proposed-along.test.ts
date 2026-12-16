/**
 * The record of the changes a quest's sessions put up crosses a carry
 * with a session: its done file names each change its quest's record
 * keeps, when each merged where it had, and the changes the session
 * keeps under its own name, and the machine it lands on keeps each
 * beside what it holds, marked as carried.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	keepArrivedProposed,
	proposedAlong,
} from "../../../../lib/internal/carry/proposed-along.ts";
import { carryRest } from "../../../../lib/internal/carry/rest.ts";
import { carriedOf } from "../../../../lib/mesh/looks/carried.ts";
import {
	keepProposed,
	keptProposed,
	ownChangesBeside,
	proposedFileOf,
} from "../../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
} from "../../../../lib/mesh/looks/own-landed.ts";
import { arrivals, fakeClock, QUEST, SESSION } from "./support/arriving.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { questHere, restingHome } from "./support/resting.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** The change numbered `n` of a repository the quest works in. */
const change = (n: number): string =>
	`https://github.com/kestrel/harbour/pull/${n}`;

/** When a change merged, as the machine left read it. */
const MERGED_AT = Date.parse("2026-12-15T19:40:52.000Z");

/** When the carry arrived. */
const ARRIVED_AT = MERGED_AT + 3_600_000;

/** Another quest than the one carried for. */
const OTHER = "QEST-20261201-OTHER1";

/** What becomes of a change that isn't kept, as every telling ends. */
const STAYS =
	"Each is still kept in the record of the machine it left, and a change it proposes again here is kept here then.";

/** The file at `file`, as its bytes say it. */
const written = (file: string): Record<string, unknown> =>
	JSON.parse(readFileSync(file, "utf8"));

/**
 * A machine's looks folder, named `name`, and the record of proposed
 * changes kept beside it.
 */
function machine(name: string) {
	const looks = join(folder(made, name), "looks");
	return { looks, record: ownChangesBeside(looks) };
}

/** The file `owner`'s record under `record` keeps `url` in. */
function fileOf(record: string, owner: string, url: string): string {
	const file = proposedFileOf(record, owner, url);
	if (file === undefined) throw new Error(`${url} names no change`);
	return file;
}

describe("what a session's carry names of what its quest put up", () => {
	it("are the changes its quest's record keeps, when each merged, and its own", () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [change(1), change(2), change(3)]);
		keepProposed(record, SESSION, [change(2)]);
		keepProposed(record, OTHER, [change(9)]);
		// The first merged with a time its host gave; the third on a host
		// that gives none, so it merged when it was first read merged.
		keepStands(
			{ file: fileOf(record, QUEST, change(1)) },
			{ state: "merged", readAt: MERGED_AT + 60_000, mergedAt: MERGED_AT },
		);
		keepStands(
			{ file: fileOf(record, QUEST, change(3)) },
			{ state: "merged", readAt: MERGED_AT + 5 },
		);
		keepStands(
			{ file: fileOf(record, QUEST, change(2)) },
			{ state: "open", readAt: MERGED_AT },
		);

		const along = proposedAlong(SESSION, QUEST, looks);

		expect(along?.session).toEqual([change(2)]);
		expect(
			[...(along?.quest ?? [])].sort((a, b) => a.url.localeCompare(b.url)),
		).toEqual([
			{ url: change(1), merged: MERGED_AT },
			{ url: change(2) },
			{ url: change(3), merged: MERGED_AT + 5 },
		]);
		expect(along).not.toHaveProperty("more");
		expect(along).not.toHaveProperty("unlisted");
	});

	it("are only its own where it has no quest", () => {
		const { looks, record } = machine("left");
		keepProposed(record, SESSION, [change(3)]);

		expect(proposedAlong(SESSION, undefined, looks)).toEqual({
			session: [change(3)],
		});
	});

	it("are no more than the most a done file names, of either, and it says how many it left", () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [change(1), change(2), change(3)]);
		keepProposed(record, SESSION, [change(1), change(2), change(3)]);

		const along = proposedAlong(SESSION, QUEST, looks, 2);

		expect(along?.quest).toHaveLength(2);
		expect(along?.session).toHaveLength(2);
		expect(along?.more).toBe(2);
	});

	it("leave out a change spelled as no pull request's address, and count it as left", () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [
			change(1),
			"https://github.com/kestrel/harbour",
			`${change(2)}/files`,
		]);

		expect(proposedAlong(SESSION, QUEST, looks)).toEqual({
			quest: [{ url: change(1) }],
			more: 2,
		});
	});

	it("are nothing where neither keeps a change", () => {
		const { looks } = machine("left");

		expect(proposedAlong(SESSION, QUEST, looks)).toBeUndefined();
	});

	it("say that its quest's record couldn't be listed, and still name its own", () => {
		const { looks, record } = machine("left");
		keepProposed(record, SESSION, [change(3)]);
		// A link to itself stands where the quest's folder would be, which
		// no account can list.
		symlinkSync(QUEST, join(record, QUEST));

		expect(proposedAlong(SESSION, QUEST, looks)).toEqual({
			session: [change(3)],
			unlisted: true,
		});
	});
});

describe("the changes a carried session's quest put up, in its done file", () => {
	/** What the done file of a session at rest says once it is carried. */
	async function restCarried(looksFrom: string) {
		const { home, trees, into } = await restingHome(made, "app");
		const file = join(folder(made, "sessions"), `2026-12-16_${SESSION}.jsonl`);
		writeFileSync(file, `{"type":"session","id":"${SESSION}"}\n`);
		const resting = [{ id: SESSION, cwd: trees.app ?? "", file }];
		const whole = await carryRest({
			here: questHere({ quest: QUEST, resting }),
			looksFrom,
			timed: () => undefined,
			clock: { now: () => 0 },
			say: () => undefined,
			home,
			into,
			exec,
		});
		expect(whole, "the carry is whole").toBe(true);
		return written(doneFileOf(into, SESSION));
	}

	it("are what its machine's record holds of them", async () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [change(1)]);
		keepStands(
			{ file: fileOf(record, QUEST, change(1)) },
			{ state: "merged", readAt: MERGED_AT, mergedAt: MERGED_AT },
		);

		const done = await restCarried(looks);

		expect(done.proposed).toEqual({
			quest: [{ url: change(1), merged: MERGED_AT }],
		});
	});

	it("are left unsaid where it holds none", async () => {
		const done = await restCarried(machine("none").looks);

		expect(Object.keys(done)).not.toContain("proposed");
	});
});

describe("the changes a carried session's quest put up, where it lands", () => {
	/** A done file of `session` carried for its quest, naming `proposed`. */
	const handover = (proposed: unknown, quest = QUEST, session = SESSION) => ({
		session,
		quest,
		cwd: "src/app",
		trees: [],
		proposed,
	});

	/** A machine arrived on: its record, and what it is told. */
	function landing() {
		const { looks, record } = machine("state");
		const left: string[] = [];
		return {
			record,
			left,
			arriving: {
				scratch: join(folder(made, "workspaces"), QUEST),
				looksInto: looks,
				wantsLeft: (why: string) => {
					left.push(why);
				},
			},
		};
	}

	it("are kept under the quest arrived for and under the session, each as it was spelled", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({
				quest: [{ url: change(1) }, { url: change(2) }],
				session: [change(2)],
			}),
			arriving,
		);

		expect(keptProposed(record, [QUEST]).sort()).toEqual([
			change(1),
			change(2),
		]);
		expect(keptProposed(record, [SESSION])).toEqual([change(2)]);
		expect(left, "and nothing is said of them").toEqual([]);
	});

	it("are the quest's own there, beside what it kept", () => {
		const { record, arriving } = landing();
		keepProposed(record, QUEST, [change(7)]);

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }, { url: change(2) }] }),
			arriving,
		);

		expect(
			ownChanges(record, QUEST)
				.map((one) => one.url)
				.sort(),
		).toEqual([change(1), change(2), change(7)]);
	});

	it("are each marked as carried, with when it arrived and when it merged", () => {
		const { record, arriving } = landing();

		keepArrivedProposed(
			handover({
				quest: [{ url: change(1), merged: MERGED_AT }, { url: change(2) }],
				session: [change(2)],
			}),
			arriving,
			undefined,
			ARRIVED_AT,
		);

		expect(carriedOf(fileOf(record, QUEST, change(1)))).toEqual({
			at: ARRIVED_AT,
			merged: MERGED_AT,
		});
		expect(carriedOf(fileOf(record, QUEST, change(2)))).toEqual({
			at: ARRIVED_AT,
		});
		expect(carriedOf(fileOf(record, SESSION, change(2)))).toEqual({
			at: ARRIVED_AT,
		});
	});

	it.each([
		["later than the arrival", ARRIVED_AT + 1],
		["before any time", -1],
		["no whole number", 1.5],
		["no number", "then"],
	])("are marked with no merge time where the one named is %s", (_, merged) => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ quest: [{ url: change(1), merged }] }),
			arriving,
			undefined,
			ARRIVED_AT,
		);

		expect(carriedOf(fileOf(record, QUEST, change(1)))).toEqual({
			at: ARRIVED_AT,
		});
		expect(left).toEqual([]);
	});

	it("leave a change kept there as it is spelled there, and unmarked", () => {
		const { record, left, arriving } = landing();
		const spelled = "https://GitHub.com/Kestrel/Harbour/pull/1";
		keepProposed(record, QUEST, [spelled]);

		keepArrivedProposed(
			handover({ quest: [{ url: change(1), merged: MERGED_AT }] }),
			arriving,
			undefined,
			ARRIVED_AT,
		);

		expect(keptProposed(record, [QUEST])).toEqual([spelled]);
		expect(
			carriedOf(fileOf(record, QUEST, change(1))),
			"a change this machine's own tool put up is judged as one",
		).toBeUndefined();
		expect(left).toEqual([]);
	});

	it("leave the mark an earlier arrival made as it is", () => {
		const { record, arriving } = landing();
		const first = handover({ quest: [{ url: change(1) }] });

		keepArrivedProposed(first, arriving, undefined, ARRIVED_AT);
		keepArrivedProposed(first, arriving, undefined, ARRIVED_AT + 60_000);

		expect(carriedOf(fileOf(record, QUEST, change(1)))).toEqual({
			at: ARRIVED_AT,
		});
	});

	it.each([
		["a host alone", "https://github.com"],
		[
			"a repository, which would refuse every look beneath it",
			"https://github.com/kestrel/harbour",
		],
		["a folder of documents", "https://docs.example.com/document/d"],
		["a pull request's tab", `${change(4)}/files`],
		["an address with a query", `${change(4)}?w=1`],
		["two lines", `${change(4)}\n${change(5)}`],
		["an address with a space in it", `${change(4)} x`],
		["an address ending in a mark no list draws", `${change(4)}\u202e`],
		[
			"an address past the most characters",
			`https://github.com/kestrel/${"x".repeat(300)}/pull/4`,
		],
		["another scheme", "ftp://github.com/kestrel/harbour/pull/4"],
		["a number", 7],
	])("pass over %s as no pull request's address", (_, url) => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ quest: [{ url }, { url: change(8) }], session: [url] }),
			arriving,
		);

		expect(keptProposed(record, [QUEST])).toEqual([change(8)]);
		expect(keptProposed(record, [SESSION])).toEqual([]);
		expect(left).toEqual([
			`Of the 2 changes its done file says its hypha put up and the 1 it says session ${SESSION} did, 1 and 0 are kept here; 2 are not: 2 read as no pull request's address. ${STAYS}`,
		]);
	});

	it("pass over an entry of the quest's that is no record", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ quest: ["no change at all", { url: change(8) }] }),
			arriving,
		);

		expect(keptProposed(record, [QUEST])).toEqual([change(8)]);
		expect(left[0]).toMatch(/1 is not: 1 read as no pull request's address\./);
	});

	it("pass over the quest's where its done file names another quest than the one arrived for", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }], session: [change(2)] }, OTHER),
			arriving,
		);

		expect(existsSync(join(record, QUEST)), "the quest arrived for").toBe(
			false,
		);
		expect(existsSync(join(record, OTHER)), "the quest it names").toBe(false);
		expect(keptProposed(record, [SESSION])).toEqual([change(2)]);
		expect(left).toEqual([
			`Of the 1 change its done file says its hypha put up and the 1 it says session ${SESSION} did, 0 and 1 are kept here; 1 is not: 1 is its hypha's, where its done file names another hypha than the one it arrived for. ${STAYS}`,
		]);
	});

	it("pass over a change another quest's record there keeps, which stays that quest's", () => {
		const { record, left, arriving } = landing();
		keepProposed(record, OTHER, [change(1)]);

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }, { url: change(2) }] }),
			arriving,
		);

		expect(keptProposed(record, [QUEST])).toEqual([change(2)]);
		expect(keptProposed(record, [OTHER])).toEqual([change(1)]);
		expect(left).toEqual([
			`Of the 2 changes its done file says its hypha put up and the 0 it says session ${SESSION} did, 1 and 0 are kept here; 1 is not: 1 is kept here by another hypha. ${STAYS}`,
		]);
	});

	it("pass over the session's where its done file names a quest as the session", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ session: [change(1)] }, QUEST, OTHER),
			arriving,
		);

		expect(existsSync(join(record, OTHER)), "that quest's record").toBe(false);
		expect(left).toEqual([
			`Of the 0 changes its done file says its hypha put up and the 1 it says session ${OTHER} did, 0 and 0 are kept here; 1 is not: 1 is its session's, where its done file names a hypha as the session. ${STAYS}`,
		]);
	});

	it("keep no more than the most a done file names, of either", () => {
		const { record, left, arriving } = landing();
		const three = [change(1), change(2), change(3)];

		keepArrivedProposed(
			handover({ quest: three.map((url) => ({ url })), session: three }),
			arriving,
			2,
		);

		expect(keptProposed(record, [QUEST])).toHaveLength(2);
		expect(keptProposed(record, [SESSION])).toHaveLength(2);
		expect(left).toEqual([
			`Of the 3 changes its done file says its hypha put up and the 3 it says session ${SESSION} did, 2 and 2 are kept here; 2 are not: 2 came after the first 2, the most read. ${STAYS}`,
		]);
	});

	it("say what its done file says it left on the machine it left", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({ session: [change(1)], more: 3, unlisted: true }),
			arriving,
		);

		expect(keptProposed(record, [SESSION])).toEqual([change(1)]);
		expect(left).toEqual([
			`Of the 0 changes its done file says its hypha put up and the 1 it says session ${SESSION} did, 0 and 1 are kept here. It says 3 more are kept on the machine it left that it doesn't name. It says its hypha's record couldn't be listed on the machine it left, so it names none of it. ${STAYS}`,
		]);
	});

	it("read a count of what was left that is no count as none", () => {
		const { left, arriving } = landing();

		keepArrivedProposed(
			handover({ session: [change(1)], more: "many", unlisted: "yes" }),
			arriving,
		);
		keepArrivedProposed(handover({ more: -4 }), arriving);

		expect(left).toEqual([]);
	});

	it("keep nothing where its done file says nothing of them, or no record", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(handover(undefined), arriving);
		keepArrivedProposed(handover([change(1)]), arriving);
		keepArrivedProposed(handover({}), arriving);
		keepArrivedProposed(handover({ quest: "all of them" }), arriving);

		expect(existsSync(record), "no record was made").toBe(false);
		expect(left).toEqual([]);
	});

	it("keep the session's where the quest's can't be written, and say what stopped it", () => {
		// A file stands where the quest's folder would be, so only the
		// keeping under the quest fails.
		const { record, left, arriving } = landing();
		mkdirSync(record, { recursive: true });
		writeFileSync(join(record, QUEST), "");

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }], session: [change(2)] }),
			arriving,
		);

		expect(keptProposed(record, [SESSION])).toEqual([change(2)]);
		expect(left).toHaveLength(1);
		expect(left[0]).toMatch(
			/^Of the 1 change its done file says its hypha put up and the 1 it says session .+ did, 0 and 1 are kept here; 1 is not: 1 couldn't be written \(.+\)\. Each is still kept /,
		);
	});

	it("are kept and marked by an arrival that ends whole", async () => {
		const sent = await carried();
		const done = doneFileOf(sent.from, SESSION);
		writeFileSync(
			done,
			JSON.stringify({
				...written(done),
				proposed: {
					quest: [{ url: change(1), merged: 1 }],
					session: [change(1)],
				},
			}),
		);
		const { looks, record } = machine("state");

		const { whole } = await arriveAt(
			folder(made, "arriving"),
			sent.from,
			fakeClock(),
			[],
			{
				sessions: folder(made, "store"),
				looksInto: looks,
				wantsInto: join(folder(made, "state"), "wants"),
			},
		);

		expect(whole, "the arrival is whole").toBe(true);
		expect(keptProposed(record, [QUEST, SESSION])).toEqual([
			change(1),
			change(1),
		]);
		expect(carriedOf(fileOf(record, QUEST, change(1)))?.merged).toBe(1);
	});
});
