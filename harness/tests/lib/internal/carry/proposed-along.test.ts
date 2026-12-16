/**
 * The record of the changes a quest's sessions put up crosses a carry
 * with a session: its done file names each change its quest's record
 * keeps, how each landing was left, and the changes the session keeps
 * under its own name, and the machine it lands on keeps each beside
 * what it holds, before the session's log is placed.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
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
import {
	keepProposed,
	keptProposed,
	ownChangesBeside,
	proposedFileOf,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { ownChanges } from "../../../../lib/mesh/looks/own-landed.ts";
import {
	judgedOf,
	keepJudged,
	toJudge,
} from "../../../../lib/mesh/looks/untold.ts";
import { arrivals, fakeClock, QUEST, SESSION } from "./support/arriving.ts";
import { exec, folder, removeAll } from "./support/machines.ts";
import { questHere, restingHome } from "./support/resting.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** The change numbered `n` of a repository the quest works in. */
const change = (n: number): string =>
	`https://github.com/kestrel/harbour/pull/${n}`;

/** When a landing was judged on the machine left. */
const JUDGED_AT = Date.parse("2026-12-15T19:40:52.000Z");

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
	it("are the changes its quest's record keeps, how each landing was left, and its own", () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [change(1), change(2)]);
		keepProposed(record, SESSION, [change(2)]);
		keepProposed(record, "QEST-20261201-OTHER1", [change(9)]);
		keepJudged(fileOf(record, QUEST, change(1)), "untold", JUDGED_AT);

		const along = proposedAlong(SESSION, QUEST, looks);

		expect(along?.session).toEqual([change(2)]);
		expect(
			[...(along?.quest ?? [])].sort((a, b) => a.url.localeCompare(b.url)),
		).toEqual([
			{ url: change(1), told: { how: "untold", at: JUDGED_AT } },
			{ url: change(2) },
		]);
	});

	it("are only its own where it has no quest", () => {
		const { looks, record } = machine("left");
		keepProposed(record, SESSION, [change(3)]);

		expect(proposedAlong(SESSION, undefined, looks)).toEqual({
			session: [change(3)],
		});
	});

	it("are no more than the most a done file names, of either", () => {
		const { looks, record } = machine("left");
		keepProposed(record, QUEST, [change(1), change(2), change(3)]);
		keepProposed(record, SESSION, [change(1), change(2), change(3)]);

		const along = proposedAlong(SESSION, QUEST, looks, 2);

		expect(along?.quest).toHaveLength(2);
		expect(along?.session).toHaveLength(2);
	});

	it("are nothing where neither keeps a change, or the record can't be listed", () => {
		const { looks, record } = machine("left");

		expect(proposedAlong(SESSION, QUEST, looks)).toBeUndefined();

		// A file stands where the quest's folder would be.
		mkdirSync(record, { recursive: true });
		writeFileSync(join(record, QUEST), "");
		expect(proposedAlong(SESSION, QUEST, looks)).toBeUndefined();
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
		keepJudged(fileOf(record, QUEST, change(1)), "said", JUDGED_AT);

		const done = await restCarried(looks);

		expect(done.proposed).toEqual({
			quest: [{ url: change(1), told: { how: "said", at: JUDGED_AT } }],
		});
	});

	it("are left unsaid where it holds none", async () => {
		const done = await restCarried(machine("none").looks);

		expect(Object.keys(done)).not.toContain("proposed");
	});
});

describe("the changes a carried session's quest put up, where it lands", () => {
	/** A done file of the session carried for its quest, naming `proposed`. */
	const handover = (proposed: unknown, quest = QUEST) => ({
		session: SESSION,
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

	it("count as the quest's own there, so a moved session's count doesn't begin again", () => {
		const { record, arriving } = landing();
		keepProposed(record, QUEST, [change(7)]);

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }, { url: change(2) }] }),
			arriving,
		);

		expect(ownChanges(record, QUEST).map((one) => one.url)).toHaveLength(3);
	});

	it("arrive with how each landing was left, so none is said a second time", () => {
		const { record, arriving } = landing();
		const told = { how: "untold", at: JUDGED_AT };

		keepArrivedProposed(
			handover({ quest: [{ url: change(1), told }, { url: change(2) }] }),
			arriving,
		);

		expect(judgedOf(fileOf(record, QUEST, change(1)))).toEqual(told);
		expect(judgedOf(fileOf(record, QUEST, change(2)))).toBeUndefined();
		// What the net would judge of the first, were it read as merged.
		const merged = ownChanges(record, QUEST).map((one) => ({
			...one,
			stands: {
				state: "merged" as const,
				onTrunk: true,
				mergeRead: true as const,
				readAt: JUDGED_AT,
				mergedAt: JUDGED_AT,
			},
		}));
		expect(
			toJudge(merged, JUDGED_AT + 3_600_000).map((one) => one.url),
		).toEqual([change(2)]);
	});

	it("leave a change kept there as it is spelled there, and a judgement that stands there", () => {
		const { record, left, arriving } = landing();
		const spelled = "https://GitHub.com/Kestrel/Harbour/pull/1";
		keepProposed(record, QUEST, [spelled]);
		keepJudged(fileOf(record, QUEST, spelled), "said", JUDGED_AT - 5);

		keepArrivedProposed(
			handover({
				quest: [{ url: change(1), told: { how: "untold", at: JUDGED_AT } }],
			}),
			arriving,
		);

		expect(keptProposed(record, [QUEST])).toEqual([spelled]);
		expect(judgedOf(fileOf(record, QUEST, change(1)))).toEqual({
			how: "said",
			at: JUDGED_AT - 5,
		});
		expect(left).toEqual([]);
	});

	it("pass over what names no change, and keep a change whose judgement doesn't read", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({
				quest: [
					{ url: "https://github.com" },
					{ url: `${change(4)}\nhttps://github.com/kestrel/harbour/pull/5` },
					{ url: `${change(6)}/${"x".repeat(3_000)}` },
					{ url: 7 },
					"no change at all",
					{ url: change(8), told: { how: "shouted", at: JUDGED_AT } },
					{ url: change(9), told: { how: "said", at: "then" } },
				],
				session: [change(8), "ftp://kestrel/harbour/pull/1", 3],
			}),
			arriving,
		);

		expect(keptProposed(record, [QUEST]).sort()).toEqual([
			change(8),
			change(9),
		]);
		expect(keptProposed(record, [SESSION])).toEqual([change(8)]);
		expect(
			readdirSync(join(record, QUEST)).filter((name) => name.endsWith(".told")),
		).toEqual([]);
		expect(left).toEqual([
			`Of the 10 changes its done file says session ${SESSION} and its quest put up, 3 are kept here and 7 are not: 7 read as no change. Each is still kept in the record of the machine it left, and a change it proposes again here is kept here then.`,
		]);
	});

	it("pass over the quest's where its done file names another quest than the one arrived for", () => {
		const { record, left, arriving } = landing();
		const other = "QEST-20261201-OTHER1";

		keepArrivedProposed(
			handover({ quest: [{ url: change(1) }], session: [change(2)] }, other),
			arriving,
		);

		expect(existsSync(join(record, QUEST)), "the quest arrived for").toBe(
			false,
		);
		expect(existsSync(join(record, other)), "the quest it names").toBe(false);
		expect(keptProposed(record, [SESSION])).toEqual([change(2)]);
		expect(left).toEqual([
			`Of the 2 changes its done file says session ${SESSION} and its quest put up, 1 is kept here and 1 is not: 1 is its quest's, where its done file names another quest than the one it arrived for. Each is still kept in the record of the machine it left, and a change it proposes again here is kept here then.`,
		]);
	});

	it("keep no more than the most a done file names", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(
			handover({
				quest: [{ url: change(1) }, { url: change(2) }, { url: change(3) }],
			}),
			arriving,
			2,
		);

		expect(keptProposed(record, [QUEST])).toHaveLength(2);
		expect(left[0]).toMatch(/1 came after the first 2, the most read/);
	});

	it("keep nothing where its done file says nothing of them, or no record", () => {
		const { record, left, arriving } = landing();

		keepArrivedProposed(handover(undefined), arriving);
		keepArrivedProposed(handover([change(1)]), arriving);
		keepArrivedProposed(handover({}), arriving);
		keepArrivedProposed(handover({ quest: "all of them" }), arriving);

		expect(existsSync(record)).toBe(false);
		expect(left).toEqual([]);
	});

	it("throw nothing where they can't be kept, and say what stopped it", () => {
		// A file stands where the record would be, so the keeping fails.
		const { record, left, arriving } = landing();
		mkdirSync(join(record, ".."), { recursive: true });
		writeFileSync(record, "");

		keepArrivedProposed(handover({ quest: [{ url: change(1) }] }), arriving);

		expect(left).toHaveLength(1);
		expect(left[0]).toMatch(
			/^Of the 1 change its done file says session .* put up, 0 are kept here and 1 is not: 1 couldn't be written \(.+\)\. /,
		);
	});

	it("are kept as an arrival lands, before its log is placed", async () => {
		const sent = await carried();
		const done = doneFileOf(sent.from, SESSION);
		writeFileSync(
			done,
			JSON.stringify({
				...written(done),
				proposed: {
					quest: [{ url: change(1), told: { how: "kept", at: JUDGED_AT } }],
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
		expect(judgedOf(fileOf(record, QUEST, change(1)))).toEqual({
			how: "kept",
			at: JUDGED_AT,
		});
	});
});
