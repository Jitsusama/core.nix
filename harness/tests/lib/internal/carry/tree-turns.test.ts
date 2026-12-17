/**
 * A machine's turns to make a tree, taken by arrivals that are each a
 * process of their own: how many make trees at once across them, what
 * a turn left behind costs, and that a tree is always made, with a
 * turn or without one. That two processes never take one turn is its
 * own file, tree-turns-processes.test.ts, since it starts them.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	HELD_MOST_MS,
	mostAtOnce,
	treeTurns,
	turnOf,
	turnsFolder,
} from "../../../../lib/internal/carry/tree-turns.ts";
import { until } from "../../../support/until.ts";
import { arrivals, fakeClock } from "./support/arriving.ts";
import { exec, folder, removeAll } from "./support/machines.ts";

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

/** What is said once where every turn is taken. */
const waits = (most: string, turns: string): string =>
	`its trees wait their turn: each of this machine's ${most} to make a tree is taken, as ${turns} holds them.`;

/** Writes `body` as turn `at` in `turns`. */
function laid(turns: string, at: number, body: string): void {
	mkdirSync(turns, { recursive: true });
	writeFileSync(join(turns, `${at}.turn`), body);
}

/**
 * Writes turn `at` in `turns` as a process `pid` here took it `ago` ms
 * ago, with whatever of it `over` says otherwise.
 */
function takenBy(
	turns: string,
	at: number,
	pid: number,
	ago = 0,
	over: Record<string, unknown> = {},
): void {
	const said = JSON.parse(turnOf(pid, Date.now() - ago));
	laid(turns, at, JSON.stringify({ ...said, ...over }));
}

/** The turns that lie in `turns`, by name. */
const lying = (turns: string): string[] =>
	existsSync(turns)
		? readdirSync(turns).filter((name) => name.endsWith(".turn"))
		: [];

describe("a machine's turns to make a tree", () => {
	// One arrival makes eight together, and is never held by itself.
	it("makes as many at once as half its cores, and never fewer than one arrival makes together", () => {
		expect(mostAtOnce(48)).toBe(24);
		expect(mostAtOnce(17)).toBe(8);
		expect(mostAtOnce(2)).toBe(8);
	});

	it("makes a tree at once where a turn is free, and gives the turn back", async () => {
		const { turn, turns, said } = machine(2);

		expect(await turn(async () => "made")).toBe("made");

		expect(readdirSync(turns)).toEqual([]);
		expect(said).toEqual([]);
	});

	it("holds the tree past the machine's count until a turn is given back", async () => {
		const { turn, turns, said } = machine(2);
		const [first, second, third] = [held(), held(), held()];

		const all = [first, second, third].map((one) => turn(one.work));
		await settled();
		expect([first.began(), second.began(), third.began()]).toEqual([
			true,
			true,
			false,
		]);

		first.end();
		await until("the third tree to begin", third.began);
		second.end();
		third.end();
		expect(await Promise.all(all)).toEqual(["made", "made", "made"]);
		expect(said).toEqual([waits("2 turns", turns)]);
	});

	it("counts a turn a running process is named in", async () => {
		const { turn, turns } = machine(2);
		takenBy(turns, 0, process.ppid);
		const [first, second] = [held(), held()];

		const all = [turn(first.work), turn(second.work)];
		await settled();

		expect([first.began(), second.began()]).toEqual([true, false]);
		first.end();
		second.end();
		await Promise.all(all);
		expect(lying(turns)).toEqual(["0.turn"]);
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

	// A tree far behind its trunk may hold its turn longer than a turn
	// is believed, and another arrival's then lies where its own did.
	it("leaves a turn another arrival took since as that arrival's", async () => {
		const { turn, turns } = machine(1);
		const slow = held();

		const making = turn(slow.work);
		await settled();
		const anothers = turnOf(process.ppid, Date.now());
		laid(turns, 0, anothers);
		slow.end();
		await making;

		expect(readFileSync(join(turns, "0.turn"), "utf8")).toBe(anothers);
	});
});

describe("a turn left behind", () => {
	/** Whether a tree is made at once on a machine of one turn, laid by `lay`. */
	async function takenAtOnce(
		lay: (turns: string) => void,
	): Promise<{ at: boolean; turns: string }> {
		const { turn, turns, clock } = machine(1);
		lay(turns);
		await turn(async () => "made");
		return { at: clock.now() === 0, turns };
	}

	it("is taken where its process is gone", async () => {
		const { at, turns } = await takenAtOnce((turns) =>
			takenBy(turns, 0, NO_PROCESS),
		);

		expect(at, "the tree was made with no wait").toBe(true);
		expect(lying(turns), "and given back").toEqual([]);
	});

	it("is taken once it is older than any tree takes to bring, and not a minute before", async () => {
		const minute = 60_000;

		const past = await takenAtOnce((turns) =>
			takenBy(turns, 0, process.ppid, HELD_MOST_MS + minute),
		);
		const within = await takenAtOnce((turns) =>
			takenBy(turns, 0, process.ppid, HELD_MOST_MS - minute),
		);

		expect(past.at, "past it").toBe(true);
		expect(within.at, "within it").toBe(false);
		expect(HELD_MOST_MS, "a tree has an hour to reach origin").toBeGreaterThan(
			3_600_000,
		);
	});

	it("is taken where it is dated further ahead than a turn is held", async () => {
		const { at } = await takenAtOnce((turns) =>
			takenBy(turns, 0, process.ppid, -(HELD_MOST_MS + 60_000)),
		);

		expect(at, "the tree was made with no wait").toBe(true);
	});

	it("is taken where it names no holder, empty or not a turn's own words", async () => {
		const empty = await takenAtOnce((turns) => laid(turns, 0, ""));
		const torn = await takenAtOnce((turns) => laid(turns, 0, '{"pid":'));
		const other = await takenAtOnce((turns) => laid(turns, 0, '["a turn"]'));

		expect([empty.at, torn.at, other.at]).toEqual([true, true, true]);
	});

	it("is taken where the machine has booted since, though a process has its pid", async () => {
		const { at } = await takenAtOnce((turns) =>
			takenBy(turns, 0, process.ppid, 0, { boot: "an-earlier-boot" }),
		);

		expect(at, "the tree was made with no wait").toBe(true);
	});

	// A room's pi is counted in a namespace of its own, where its pid
	// names another process, or none, to an arrival outside it.
	it("is held where its pid was counted in another namespace, though no process here has it", async () => {
		const { at, turns } = await takenAtOnce((turns) =>
			takenBy(turns, 0, NO_PROCESS, 0, { ns: "pid:[1]" }),
		);

		expect(at, "the tree waited for a turn").toBe(false);
		expect(lying(turns), "and it still lies there").toEqual(["0.turn"]);
	});
});

describe("a tree that finds no turn", () => {
	// A machine's other arrivals may hold their turns for as long as
	// their trees take, and a session waits on this arrival.
	it("is made without one once its arrival's trees have waited five minutes, and says so", async () => {
		const { turn, turns, said, clock } = machine(1);
		takenBy(turns, 0, process.ppid);

		expect(await turn(async () => "made")).toBe("made");

		expect(clock.now()).toBeGreaterThanOrEqual(5 * 60_000);
		expect(clock.now()).toBeLessThan(6 * 60_000);
		expect(said).toEqual([
			waits("1 turn", turns),
			"its trees waited 5 minutes for a turn, so each still to make is made without one where none is free.",
		]);
		expect(lying(turns), "the turn another holds still lies there").toEqual([
			"0.turn",
		]);
	});

	it("waits those five minutes once for an arrival, not once for each of its trees", async () => {
		const { turn, turns, said, clock } = machine(1);
		takenBy(turns, 0, process.ppid);
		await turn(async () => "the first");
		const waited = clock.now();

		expect(await turn(async () => "the second")).toBe("the second");
		expect(await turn(async () => "the third")).toBe("the third");

		expect(clock.now(), "no longer for the trees after it").toBe(waited);
		expect(said).toHaveLength(2);
	});

	it("takes a turn that is free again after its arrival's wait ran out", async () => {
		const { turn, turns } = machine(1);
		takenBy(turns, 0, NO_PROCESS, 0, { ns: "pid:[1]" });
		await turn(async () => "the first");
		laid(turns, 0, "");
		let held: string[] = [];

		await turn(async () => {
			held = lying(turns);
		});

		expect(held).toEqual(["0.turn"]);
		expect(lying(turns)).toEqual([]);
	});

	it("waits no longer once the arrival is told to stop, and says nothing of it", async () => {
		const turns = join(folder(made, "turns"), "of");
		takenBy(turns, 0, process.ppid);
		const stop = new AbortController();
		const clock = yieldingClock(() => stop.abort());
		const said: string[] = [];
		const turn = treeTurns({
			folder: turns,
			most: 1,
			clock,
			signal: stop.signal,
			say: (line) => said.push(line),
		});

		expect(await turn(async () => "made")).toBe("made");

		expect(clock.now()).toBeLessThan(1000);
		expect(said).toEqual([waits("1 turn", turns)]);
	});

	it.skipIf(root)(
		"is made without one where the folder can't be written, and says why once",
		async () => {
			const shut = folder(made, "shut");
			chmodSync(shut, 0o500);
			const { turn, turns, said } = machine(2, join(shut, "turns"));

			expect(await turn(async () => "made")).toBe("made");
			expect(await turn(async () => "made")).toBe("made");

			chmodSync(shut, 0o700);
			expect(said).toHaveLength(1);
			expect(said[0]).toContain(
				`couldn't take a turn to make a tree in ${turns}, so each is made without one: `,
			);
		},
	);

	it("is made all the same where saying that it waits throws", async () => {
		const turns = join(folder(made, "turns"), "of");
		takenBy(turns, 0, process.ppid);
		const turn = treeTurns({
			folder: turns,
			most: 1,
			clock: yieldingClock(),
			say: () => {
				throw new Error("nobody to tell");
			},
		});

		expect(await turn(async () => "made")).toBe("made");
	});
});

describe("the trees an arrival brings", () => {
	it("are each made inside a turn it is given", async () => {
		const { from } = await carried();
		const home = folder(made, "osprey");
		const tree = join(home, "src", "app");
		const stood: boolean[] = [];

		const { whole } = await arriveAt(home, from, fakeClock(), [], {
			turns: async (work) => {
				stood.push(existsSync(tree));
				const made = await work();
				stood.push(existsSync(tree));
				return made;
			},
		});

		expect(whole, "the session arrived whole").toBe(true);
		expect(stood, "no tree before its turn, and one by its end").toEqual([
			false,
			true,
		]);
	});

	it("take this machine's own turns where it is given none", async () => {
		const { from } = await carried();
		const turns = turnsFolder();
		const held = new Set<number>();
		// Looked at as each command of the arrival runs, its git among them.
		const looking: Exec = (...call) => {
			for (const name of lying(turns)) {
				held.add(JSON.parse(readFileSync(join(turns, name), "utf8")).pid);
			}
			return exec(...call);
		};

		const { whole } = await arriveAt(
			folder(made, "osprey"),
			from,
			fakeClock(),
			[],
			{},
			looking,
		);

		expect(whole, "the session arrived whole").toBe(true);
		expect([...held], "a turn of this process's lay there").toEqual([
			process.pid,
		]);
		expect(lying(turns), "and none once it has arrived").toEqual([]);
	});
});
