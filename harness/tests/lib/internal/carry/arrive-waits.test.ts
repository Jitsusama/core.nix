/**
 * How long an arrival waits for the files its done file names: by the
 * bytes still owed, counted from the last file that came, where the
 * done file sizes them, and ten minutes where it doesn't. On 7 December
 * a hub's 31 MB session file crossed at under 5 MB a minute, and its
 * arrival gave up at ten minutes with the file on its way. And how
 * often it looks while it waits: each tenth of a second for its first
 * ten seconds, then each second.
 */

import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { ArrivalLine } from "../../../../lib/internal/carry/arrive.ts";
import { arrivals, fakeClock, SESSION } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

const MIB = 1024 * 1024;
const MINUTE = 60_000;
const DONE = `${SESSION}.done.json`;

/**
 * A carried session whose done file gives the sizes `sized` answers for
 * the files it names, and none where it answers none, as an older
 * harness's. Each file sized, or the bundle where none is, is taken out
 * of the handover until `come` gives it back, as `take` does any other.
 */
async function owing(
	sized: (names: {
		bundle: string;
		session: string;
	}) => Record<string, unknown>,
) {
	const { from } = await carried();
	const file = join(from, DONE);
	const { sizes: _, ...done } = JSON.parse(readFileSync(file, "utf8"));
	const names = { bundle: done.trees[0].bundle, session: done.sessionFile };
	const sizes = sized(names);
	const unsized = Object.keys(sizes).length === 0;
	writeFileSync(file, JSON.stringify(unsized ? done : { ...done, sizes }));
	const away = (name: string) => join(from, "..", name);
	const take = (name: string) => renameSync(join(from, name), away(name));
	for (const name of unsized ? [names.bundle] : Object.keys(sizes)) take(name);
	return {
		from,
		...names,
		take,
		come: (name: string) => renameSync(away(name), join(from, name)),
	};
}

/** How many times `said` says it still waits. */
function waits(said: readonly ArrivalLine[]): number {
	return said.filter((line) => line.kind === "waiting").length;
}

/**
 * An arrival whose bundle comes `at` milliseconds into its wait, and
 * its done file `doneAt` where that is said; answers each time the
 * clock was slept to, which is each look after the first. Each comes
 * at the first look at or past its time, so a wrong pace shows in the
 * looks and not as a file that never came.
 */
async function lookedUntil(at: number, doneAt?: number): Promise<number[]> {
	const { from, bundle, take, come } = await owing(({ bundle }) => ({
		[bundle]: MIB,
	}));
	const still = new Map([[bundle, at]]);
	if (doneAt !== undefined) {
		take(DONE);
		still.set(DONE, doneAt);
	}
	const looks: number[] = [];
	const clock = fakeClock((now) => {
		looks.push(now);
		for (const [name, due] of still) {
			if (now < due) continue;
			come(name);
			still.delete(name);
		}
	});
	const { whole } = await arriveAt(folder(made, "arriving"), from, clock);
	expect(whole, "it came whole").toBe(true);
	return looks;
}

// A share on its way lands within seconds, and a look each second made
// a whole second of every such wait, whenever in it the file came.
describe("how often a waiting arrival looks for what it lacks", () => {
	it("takes up a file that comes three tenths of a second on at its next look, a tenth apart", async () => {
		expect(await lookedUntil(300)).toEqual([100, 200, 300]);
	});

	it("looks each second once it has waited ten", async () => {
		const looks = await lookedUntil(12_000);

		expect(looks.length, "a hundred looks in ten seconds, then two").toBe(102);
		expect(looks.slice(-3), "the last of them").toEqual([
			10_000, 11_000, 12_000,
		]);
	});

	it("counts those ten seconds from when it began to wait, not from when its done file came", async () => {
		const looks = await lookedUntil(12_000, 9_500);

		expect(looks.slice(-3), "the last of them").toEqual([
			10_000, 11_000, 12_000,
		]);
	});
});

describe("how long an arrival waits for what its done file names", () => {
	it("waits past ten minutes for a file the done file sizes, saying the bytes it still lacks", async () => {
		const { from, bundle, come } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 20 * MINUTE) come(bundle);
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(whole, "it came whole, twenty minutes on").toBe(true);
		expect(said[0]).toEqual({
			kind: "waiting",
			file: join(from, DONE),
			waited: 0,
			lacking: [join(from, bundle)],
			owed: 20 * MIB,
		});
	});

	it("gives up once what it lacks had a minute for each MiB and five more, saying how much was still to come", async () => {
		const { from, bundle } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));

		const { whole, said } = await arriveAt(folder(made, "arriving"), from);

		expect(whole, "an arrival that gave up is not whole").toBe(false);
		expect(waits(said), "it said so each half minute for 25 minutes").toBe(50);
		expect(said.at(-1)).toEqual({
			kind: "failed",
			why: `No file came to ${from} in 25 minutes, with 20.0 MiB still to come; still lacking ${join(from, bundle)}.`,
		});
	});

	it("counts that time from the last file that came", async () => {
		const { from, bundle, session, come } = await owing(
			({ bundle, session }) => ({ [session]: 5 * MIB, [bundle]: 20 * MIB }),
		);
		const clock = fakeClock((now) => {
			if (now === 28 * MINUTE) come(session);
			if (now === 50 * MINUTE) come(bundle);
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(
			whole,
			"25 MiB had 30 minutes; the 20 left had 25 from the 28th",
		).toBe(true);
		expect(
			said.flatMap((line) =>
				line.kind === "waiting" && line.waited === 29 * 60 ? [line.owed] : [],
			),
			"and what it lacks is counted again once a file comes",
		).toEqual([20 * MIB]);
	});

	it("gives up 25 minutes after the last file that came, saying those minutes", async () => {
		const { from, bundle, session, come } = await owing(
			({ bundle, session }) => ({ [session]: 5 * MIB, [bundle]: 20 * MIB }),
		);
		const clock = fakeClock((now) => {
			if (now === 28 * MINUTE) come(session);
		});

		const { said } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(waits(said), "each half minute for 53 minutes").toBe(106);
		expect(said.at(-1)).toEqual({
			kind: "failed",
			why: `No file came to ${from} in 25 minutes, with 20.0 MiB still to come; still lacking ${join(from, bundle)}.`,
		});
	});

	it("waits no less than ten minutes for a small file", async () => {
		const { from, bundle, come } = await owing(({ bundle }) => ({
			[bundle]: MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 9 * MINUTE) come(bundle);
		});

		const { whole } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(whole, "one MiB and five minutes is six, and it waited nine").toBe(
			true,
		);
	});

	it("waits ten minutes and no more where the done file sizes nothing, as an older harness's", async () => {
		const { from, bundle } = await owing(() => ({}));

		const { whole, said } = await arriveAt(folder(made, "arriving"), from);

		expect(whole, "an arrival that gave up is not whole").toBe(false);
		expect(waits(said)).toBe(20);
		expect(said[0]).toEqual({
			kind: "waiting",
			file: join(from, DONE),
			waited: 0,
			lacking: [join(from, bundle)],
		});
		expect(said.at(-1)).toEqual({
			kind: "failed",
			why: `Nothing whole came to ${join(from, DONE)} in 10 minutes; still lacking ${join(from, bundle)}.`,
		});
	});

	it("gives the files of a done file that came late five minutes from when it came", async () => {
		const { from, bundle, take, come } = await owing(() => ({}));
		take(DONE);
		const clock = fakeClock((now) => {
			if (now === 9 * MINUTE) come(DONE);
			if (now === 13 * MINUTE) come(bundle);
		});

		const { whole } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(whole, "its bundle came four minutes after it").toBe(true);
	});

	it("takes a size that is no count of bytes for none", async () => {
		for (const size of ["big", -1, 1.5, null, [20 * MIB]]) {
			const { from } = await owing(({ bundle }) => ({ [bundle]: size }));

			const { said } = await arriveAt(folder(made, "arriving"), from);

			expect(waits(said), `sized ${JSON.stringify(size)}`).toBe(20);
			expect(said[0], `sized ${JSON.stringify(size)}`).not.toHaveProperty(
				"owed",
			);
		}
	});

	it("takes sizes that are no list by name for none", async () => {
		for (const sizes of ["all of it", null]) {
			const { from, bundle } = await owing(() => ({}));
			const file = join(from, DONE);
			const done = JSON.parse(readFileSync(file, "utf8"));
			writeFileSync(file, JSON.stringify({ ...done, sizes }));

			const { said } = await arriveAt(folder(made, "arriving"), from);

			expect(
				waits(said),
				`the done file still reads, unsized, at ${JSON.stringify(sizes)}`,
			).toBe(20);
			expect(said[0]).toMatchObject({ lacking: [join(from, bundle)] });
		}
	});

	// A second carry of the session takes the earlier done file aside
	// before it writes its own, so a look may find none between the two.
	it("goes on waiting for what a done file named where it stops reading for a look, past ten minutes", async () => {
		const { from, bundle, take, come } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 12 * MINUTE) take(DONE);
			if (now === 12 * MINUTE + 2000) come(DONE);
			if (now === 20 * MINUTE) come(bundle);
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(whole, "it came whole, twenty minutes on").toBe(true);
		expect(
			said.filter((line) => line.kind === "failed"),
			"no look gave up",
		).toEqual([]);
	});

	// The swap a second carry makes lasts seconds, and a carry taken back
	// takes its done file for good: waited on by its sizes, that one held
	// a start for up to four hours where it had ended within ten minutes.
	it("stands by a done file that stopped reading for a minute, then gives up as an arrival with none", async () => {
		const { from, take } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 12 * MINUTE) take(DONE);
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(whole, "an arrival with no done file is not whole").toBe(false);
		expect(said.at(-1)).toEqual({
			kind: "failed",
			why: `Nothing whole came to ${join(from, DONE)} in 13 minutes; still lacking ${join(from, DONE)}.`,
		});
	});

	it("goes on by the done file a second carry wrote, where that names another file", async () => {
		const { from, bundle, take } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));
		const first = JSON.parse(readFileSync(join(from, DONE), "utf8"));
		const second = {
			...first,
			trees: [
				{ ...first.trees[0], bundle: "second.bundle" },
				...first.trees.slice(1),
			],
			sizes: { "second.bundle": 20 * MIB },
		};
		const clock = fakeClock((now) => {
			if (now === 12 * MINUTE) take(DONE);
			if (now === 12 * MINUTE + 2000) {
				writeFileSync(join(from, DONE), JSON.stringify(second));
			}
			if (now === 20 * MINUTE) {
				renameSync(join(from, "..", bundle), join(from, "second.bundle"));
			}
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(whole, "it came whole by the second done file").toBe(true);
		expect(
			said.flatMap((line) => (line.kind === "waiting" ? [line.lacking] : [])),
			"it waited for the file the second one named",
		).toContainEqual([join(from, "second.bundle")]);
		expect(
			said.filter((line) => line.kind === "failed"),
			"no look gave up",
		).toEqual([]);
	});

	it("never comes whole on a done file that is gone, though every file it named came", async () => {
		const { from, bundle, take, come } = await owing(({ bundle }) => ({
			[bundle]: 20 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 12 * MINUTE) take(DONE);
			if (now === 13 * MINUTE) come(bundle);
		});

		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
		);

		expect(whole, "the carry that named them may have been taken back").toBe(
			false,
		);
		expect(said.at(-1)).toMatchObject({
			kind: "failed",
			why: expect.stringContaining(`still lacking ${join(from, DONE)}.`),
		});
	});

	// A share takes a file of 512 MiB, and at a MiB a minute one of 300
	// is four hours and forty minutes crossing: past the four hours an
	// arrival once waited at the most, whatever it lacked.
	it("takes a large file that comes past four hours, inside its minute a MiB", async () => {
		const { from, bundle, come } = await owing(({ bundle }) => ({
			[bundle]: 300 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 280 * MINUTE) come(bundle);
		});

		const { whole } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(whole, "it came whole, four hours and forty minutes on").toBe(true);
	});

	it("gives a file as large as a share takes its minute a MiB before it gives up", async () => {
		const { from, bundle } = await owing(({ bundle }) => ({
			[bundle]: 512 * MIB,
		}));

		const { said } = await arriveAt(folder(made, "arriving"), from);

		expect(waits(said)).toBe(517 * 2);
		expect(said.at(-1)).toEqual({
			kind: "failed",
			why: `No file came to ${from} in 517 minutes, with 512.0 MiB still to come; still lacking ${join(from, bundle)}.`,
		});
	});

	it("waits for large files that keep coming no longer than all it lacked at first was given", async () => {
		const { from, session, come } = await owing(({ bundle, session }) => ({
			[session]: 300 * MIB,
			[bundle]: 300 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 304 * MINUTE) come(session);
		});

		const { said } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(said.at(-1)).toMatchObject({
			kind: "failed",
			why: expect.stringContaining(
				"Waited 605 minutes, the most an arrival waits, with 300.0 MiB still to come",
			),
		});
	});

	it("waits four hours at the most for files that could all have crossed in less, where one keeps coming just inside its time", async () => {
		const { from, session, come } = await owing(({ bundle, session }) => ({
			[session]: 100 * MIB,
			[bundle]: 100 * MIB,
		}));
		const clock = fakeClock((now) => {
			if (now === 204 * MINUTE) come(session);
		});

		const { said } = await arriveAt(folder(made, "arriving"), from, clock);

		expect(waits(said)).toBe(4 * 60 * 2);
		expect(said.at(-1)).toMatchObject({
			kind: "failed",
			why: expect.stringContaining(
				"Waited 240 minutes, the most an arrival waits, with 100.0 MiB still to come",
			),
		});
	});
});
