/**
 * A wait for word whose time passes after its session started again
 * says the seconds it was asked for. It ran on to the time it was to
 * end at, and counted its seconds from where it was taken up: a wait
 * asked for 900 seconds, carried through a start 84 seconds before
 * its end, said "No word in 84 seconds". On 18 December 2026 a cell
 * read four such lines as waits cut short, laid a second wait for the
 * rest each time, and so woke 20 to 28 minutes apart where it had
 * asked for 15. So a carry takes the seconds asked with the wait, and
 * the line says those and how long ago the session started again.
 */
import { describe, expect, it } from "vitest";
import { takeUpWait } from "../../../extensions/mesh-workflow/tools/sense.ts";
import { until } from "../../support/until.ts";
import { cell, holding, taken, UNIT, useCells } from "./support/sense.ts";

useCells();

/** What a wait asked for `seconds` leaves for the process that takes it up. */
async function carriedFor(seconds?: number) {
	const before = cell({
		read: holding(taken(7)),
		waits: [new Promise(() => {})],
	});
	await before.call({ action: "want", said: UNIT });
	await before.call({ action: "wait", seconds });
	await before.settled();
	return before.carries[0]?.what() ?? { kind: "none" };
}

/** A cell whose pi started `later` seconds after the wait was laid. */
function startedAgain(later: number) {
	const after = cell({ read: holding(taken(7)) });
	after.pass(later);
	return after;
}

describe("a wait for word whose time passes after its session started again", () => {
	it("says the seconds it was asked for, and how long ago the session started again", async () => {
		const work = await carriedFor(900);
		const after = startedAgain(816);

		takeUpWait(work, after.sensing)?.start(after.start());
		await until("its time passes", () => after.finished.length > 0);

		expect(after.finished[0]?.summary).toMatch(
			/^No word in 900 seconds of what this cell wants: the wait ran its whole time and ended when it was due, 84 seconds after this session started again\. Its senses still stand: carry on, or wait again with mesh_sense/,
		);
	});

	it("keeps the seconds asked through a second start", async () => {
		const work = await carriedFor(900);
		const after = startedAgain(300);

		const taking = takeUpWait(work, after.sensing);
		taking?.start(after.start());

		expect(work).toEqual(expect.objectContaining({ asked: 900 }));
		expect(taking?.carry?.what()).toEqual(
			expect.objectContaining({ asked: 900 }),
		);
	});

	it("says no length it wasn't told, of a wait written before the seconds asked went with it", async () => {
		const { asked: _asked, ...older } = await carriedFor(900);
		const after = startedAgain(816);

		takeUpWait(older, after.sensing)?.start(after.start());
		await until("its time passes", () => after.finished.length > 0);

		expect(after.finished[0]?.summary).toMatch(
			/^No word of what this cell wants by the time its wait was due, 84 seconds after this session started again: the wait ran its whole time\. Its senses still stand/,
		);
	});
});

describe("a wait for word that names no time", () => {
	it("carries no seconds asked", async () => {
		expect(await carriedFor()).not.toHaveProperty("asked");
	});
});
