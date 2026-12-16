/**
 * A machine's turns to make a tree, taken by arrivals that are each a
 * process of their own: how many make trees at once across them, what
 * a turn left by a process that is gone costs, and that a tree is
 * always made, with a turn or without one.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	mostAtOnce,
	treeTurns,
} from "../../../../lib/internal/carry/tree-turns.ts";
import { arrivals, fakeClock } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** A process id no process has. */
const NO_PROCESS = 0x7fffffff;

/** Whether this runs as root, which no folder's mode keeps out. */
const root = process.getuid?.() === 0;

/** Resolves once everything asked so far has run. */
function settled(): Promise<void> {
	return new Promise((resolve) => setImmediate(resolve));
}

/** Resolves once `holds` does, or throws where it never comes to. */
async function until(holds: () => boolean): Promise<void> {
	for (let tries = 0; tries < 50; tries += 1) {
		if (holds()) return;
		await settled();
	}
	throw new Error("it never came to hold");
}

/**
 * A clock that moves only as it is slept on, and lets everything else
 * asked run before a sleep ends: one that waits its turn would
 * otherwise sleep out its whole wait before a turn could be given back.
 */
function yieldingClock(at: (now: number) => void = () => {}) {
	let now = 0;
	return {
		now: () => now,
		sleep: async (ms: number) => {
			await settled();
			now += ms;
			at(now);
		},
	};
}

/** A piece of work that ends when the test ends it. */
function held() {
	let end: () => void = () => {};
	const ended = new Promise<void>((resolve) => {
		end = resolve;
	});
	let began = false;
	return {
		work: async () => {
			began = true;
			await ended;
			return "made";
		},
		began: () => began,
		end: () => end(),
	};
}

/** The turns of a machine that makes `most` trees at once, and what they said. */
function machine(most: number, turns = join(folder(made, "turns"), "of")) {
	const said: string[] = [];
	const clock = yieldingClock();
	const turn = treeTurns({
		folder: turns,
		most,
		clock,
		say: (line) => said.push(line),
	});
	return { turn, turns, said, clock };
}

/** Writes turn `at` in `turns` as a process `pid` took it `ago` ms ago. */
function takenBy(turns: string, at: number, pid: number, ago = 0): void {
	mkdirSync(turns, { recursive: true });
	writeFileSync(
		join(turns, `${at}.turn`),
		JSON.stringify({ pid, at: Date.now() - ago, mark: "another's" }),
	);
}

describe("a machine's turns to make a tree", () => {
	// One arrival makes eight together, and is never held by itself.
	it("makes as many at once as half its cores, and never fewer than one arrival makes together", () => {
		expect(mostAtOnce(48)).toBe(24);
		expect(mostAtOnce(17)).toBe(8);
		expect(mostAtOnce(2)).toBe(8);
	});

	it("makes each tree an arrival brings in the machine's turn", async () => {
		const { from } = await carried();
		let turns = 0;

		const { whole } = await arriveAt(
			folder(made, "osprey"),
			from,
			fakeClock(),
			[],
			{
				turns: (work) => {
					turns += 1;
					return work();
				},
			},
		);

		expect(whole).toBe(true);
		expect(turns).toBe(1);
	});

	it("makes a tree at once where a turn is free, and gives the turn back", async () => {
		const { turn, turns, said } = machine(2);

		expect(await turn(async () => "made")).toBe("made");

		expect(readdirSync(turns)).toEqual([]);
		expect(said).toEqual([]);
	});

	it("holds the tree past the machine's count until a turn is given back", async () => {
		const { turn, said } = machine(2);
		const [first, second, third] = [held(), held(), held()];

		const all = [first, second, third].map((one) => turn(one.work));
		await settled();
		expect([first.began(), second.began(), third.began()]).toEqual([
			true,
			true,
			false,
		]);

		first.end();
		await until(third.began);
		second.end();
		third.end();
		expect(await Promise.all(all)).toEqual(["made", "made", "made"]);
		expect(said).toEqual([
			"its trees wait their turn: this machine is making 2 trees at once, for the arrivals beside this one.",
		]);
	});

	it("counts the turns another arrival holds, a process of its own", async () => {
		const { turn, turns } = machine(2);
		takenBy(turns, 0, process.ppid);
		const [first, second] = [held(), held()];

		const all = [turn(first.work), turn(second.work)];
		await settled();

		expect([first.began(), second.began()]).toEqual([true, false]);
		first.end();
		second.end();
		await Promise.all(all);
		expect(readdirSync(turns)).toEqual(["0.turn"]);
	});

	it("takes a turn whose process is gone, and one held past any tree's making", async () => {
		const { turn, turns, said } = machine(2);
		takenBy(turns, 0, NO_PROCESS);
		takenBy(turns, 1, process.ppid, 31 * 60_000);
		const [first, second] = [held(), held()];

		const all = [turn(first.work), turn(second.work)];
		await settled();

		expect([first.began(), second.began()]).toEqual([true, true]);
		first.end();
		second.end();
		await Promise.all(all);
		expect(said).toEqual([]);
	});

	it("gives its turn back where the tree's making throws", async () => {
		const { turn, turns } = machine(1);

		await expect(
			turn(async () => {
				throw new Error("no tree");
			}),
		).rejects.toThrow("no tree");

		expect(readdirSync(turns)).toEqual([]);
	});

	// A machine's other arrivals may hold their turns for as long as
	// their trees take, and a session waits on this one.
	it("makes the tree without a turn once it has waited five minutes, and says so", async () => {
		const { turn, turns, said, clock } = machine(1);
		takenBy(turns, 0, process.ppid);

		expect(await turn(async () => "made")).toBe("made");

		expect(clock.now()).toBeGreaterThanOrEqual(5 * 60_000);
		expect(clock.now()).toBeLessThan(6 * 60_000);
		expect(said).toEqual([
			"its trees wait their turn: this machine is making 1 tree at once, for the arrivals beside this one.",
			"a tree waited 5 minutes for its turn and is made without one.",
		]);
		expect(existsSync(join(turns, "0.turn"))).toBe(true);
	});

	it("waits no longer once the arrival is told to stop", async () => {
		const turns = join(folder(made, "turns"), "of");
		takenBy(turns, 0, process.ppid);
		const stop = new AbortController();
		const clock = yieldingClock(() => stop.abort());
		const turn = treeTurns({
			folder: turns,
			most: 1,
			clock,
			signal: stop.signal,
			say: () => {},
		});

		expect(await turn(async () => "made")).toBe("made");

		expect(clock.now()).toBeLessThan(1000);
	});

	it.skipIf(root)(
		"makes the tree without a turn where its folder can't be written, and says why once",
		async () => {
			const shut = folder(made, "shut");
			chmodSync(shut, 0o500);
			const { turn, said } = machine(2, join(shut, "turns"));

			expect(await turn(async () => "made")).toBe("made");
			expect(await turn(async () => "made")).toBe("made");

			chmodSync(shut, 0o700);
			expect(said).toHaveLength(1);
			expect(said[0]).toMatch(
				/^couldn't take a turn to make a tree, so each is made without one: /,
			);
		},
	);
});
