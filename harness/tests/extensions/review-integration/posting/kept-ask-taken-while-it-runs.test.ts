/**
 * One pi alone holds what a session was asked, whoever counts its pid.
 *
 * A second pi that opens the same session is kept from the record
 * while its holder runs, by looking the holder's pid up. Where each
 * pi counts its pids in a namespace of its own, as on a worker
 * machine, that pid names nobody to the second, which takes the
 * record as one left by a pi that ended. So the pi it was taken from
 * lets go: before it reads or writes what it was asked it reads whose
 * the record is, and one in another's hold costs it what it kept. The
 * price is a second word, never a second review on one.
 *
 * Each case runs as a pi whose home is its own folder, on a machine
 * that keeps asks.
 */

import { readFileSync, readlinkSync, writeFileSync } from "node:fs";
import { afterEach, describe, expect, it } from "vitest";
import { startTicksFromProcSync } from "../../../../lib/internal/process-ticks.ts";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../../lib/internal/session/no-person.ts";
import { link, REFUSED, session } from "../../support/asked-review.ts";
import {
	begins,
	KEEPS,
	keepsAsks,
	record,
	recordAt,
	startsAgain,
} from "../../support/kept-asks.ts";

keepsAsks();
afterEach(forgetNoPerson);

/** The session's node says its start has no person, as a worker machine's can. */
const nodeSaysNobody = () =>
	learnNoPerson({ MYCELIUM_WORKER_SOCKET: "/run/skiff/worker.sock" }, () =>
		Promise.resolve(true),
	);

/** A pid namespace no process of the suite counts in. */
const ANOTHER = "pid:[4026539999]";

/**
 * Lay the record down as a second pi would on taking it: a generation
 * on, in the hold of a process told from this one by `apart`. Answers
 * it as it lies.
 */
const takenBy = (apart: (mine: Record<string, unknown>) => object) => {
	const at = recordAt() ?? "";
	const lay = JSON.parse(readFileSync(at, "utf8"));
	writeFileSync(
		at,
		JSON.stringify({ ...lay, gen: lay.gen + 1, holder: apart(lay.holder) }),
	);
	return readFileSync(at, "utf8");
};

/** Started a tick later, as the next pi a launcher starts is. */
const later = (mine: Record<string, unknown>) => ({
	...mine,
	ticks: Number(mine.ticks) + 1,
});

describe.skipIf(!KEEPS)("an ask another pi took while this one runs", () => {
	it("posts nothing here: the pi it was taken from lets it go", async () => {
		const { stub, hears, reviews, posts } = session([470]);
		await begins(stub);
		hears(`review ${link(470)}`);
		const theirs = takenBy(later);

		expect(await reviews(470)).toMatch(REFUSED);
		expect(posts()).toBe(0);
		expect(record(), "the record as its taker holds it").toBe(theirs);
	});

	it("is not written over, and a word typed here since still posts once", async () => {
		const { stub, hears, reviews, posts } = session([471, 472]);
		await begins(stub);
		hears(`review ${link(471)}`);
		const theirs = takenBy(later);

		hears(`review ${link(472)}`);

		expect(record(), "the record as its taker holds it").toBe(theirs);
		expect(await reviews(471)).toMatch(REFUSED);
		expect(await reviews(472)).toContain("Posted");
		expect(posts()).toBe(1);
	});

	it("is let go to a taker told apart by its pid namespace alone", async () => {
		const { stub, hears, reviews, posts } = session([473]);
		await begins(stub);
		hears(`review ${link(473)}`);
		takenBy((mine) => ({ ...mine, space: ANOTHER }));

		expect(await reviews(473)).toMatch(REFUSED);
		expect(posts()).toBe(0);
	});

	it("lets nothing go while the record is its own", async () => {
		const { stub, hears, reviews, posts } = session([474]);
		await begins(stub);
		hears(`review ${link(474)}`);

		expect(await reviews(474)).toContain("Posted");
		expect(posts()).toBe(1);
	});
});

describe.skipIf(!KEEPS)("the pi a record names as its holder", () => {
	it("is named with the pid namespace it counts in", async () => {
		const { stub, hears } = session([475]);
		await begins(stub);
		hears(`review ${link(475)}`);

		expect(JSON.parse(record() ?? "{}").holder.space).toBe(
			readlinkSync("/proc/self/ns/pid"),
		);
	});

	it("is looked up in no table where it counts in another namespace: its record is taken at a start", async () => {
		const { stub, hears, reviews, posts } = session([476]);
		await begins(stub);
		hears(`review ${link(476)}`);
		// A pid and a start that name a running process here, the one
		// that started this, and name another in the holder's namespace.
		takenBy((mine) => ({
			...mine,
			pid: process.ppid,
			ticks: startTicksFromProcSync(process.ppid),
			space: ANOTHER,
		}));

		await startsAgain(stub);

		expect(await reviews(476)).toContain("Posted");
		expect(posts()).toBe(1);
	});
});

describe.skipIf(!KEEPS)(
	"a kept ask in a session its node says has no person",
	() => {
		it("posts nothing and lies nowhere: no person typed what a file brought", async () => {
			const { stub, hears, reviews, posts } = session([477]);
			await begins(stub);
			hears(`review ${link(477)}`);
			await startsAgain(stub);

			await nodeSaysNobody();

			expect(await reviews(477)).toMatch(REFUSED);
			expect(posts()).toBe(0);
			expect(record(), "the record is removed").toBeUndefined();
		});

		it("still posts where the node says a person is there", async () => {
			const { stub, hears, reviews, posts } = session([478]);
			await begins(stub);
			hears(`review ${link(478)}`);
			await startsAgain(stub);

			await learnNoPerson({ MYCELIUM_WORKER_SOCKET: "/run/skiff/w.sock" }, () =>
				Promise.resolve(false),
			);

			expect(await reviews(478)).toContain("Posted");
			expect(posts()).toBe(1);
		});
	},
);
