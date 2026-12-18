/**
 * A want its node refuses for now: kept standing, and told once when
 * the node takes it.
 *
 * A node refuses a sense whose unit no row of its machine's table
 * opens to the cell, and says so with `shut`. Until 18 December 2026
 * the tool lowered such a want at once and told its cell to ask the
 * network to open the table and to read the thing itself meanwhile.
 * When the table was opened nothing asked again: the cell polled for
 * ever, or never learned. The person, that day, wants every source
 * "easily connected to any cell that needs it". The node judges every
 * sense a presence holds again at each gathering, so the want stays in
 * the presence and the node's next record of it is the cell's word.
 */

import { describe, expect, it } from "vitest";
import {
	type SenseState,
	takeUpWait,
} from "../../../extensions/mesh-workflow/tools/sense.ts";
import {
	STOOD_KEPT,
	takeStoodUp,
} from "../../../extensions/mesh-workflow/tools/sense-carried.ts";
import { SENSE_WAIT_WORK } from "../../../lib/mesh/sense.ts";
import type { Sensed } from "../../../lib/mesh/sensed.ts";
import { until } from "../../support/until.ts";
import {
	cell,
	FIRST,
	holding,
	QUIET,
	record,
	stands,
	taken,
	UNIT,
	useCells,
} from "./support/sense.ts";

useCells();

const WHY = `${UNIT} isn't open on this machine to any cell`;

/** The node's record of a want whose unit is shut to its cell, at `seq`. */
const shut = (seq: number, over: Partial<Sensed> = {}): Sensed =>
	record({ seq, state: "refused", shut: true, told: [], why: WHY, ...over });

/** What a first refusal's way on tells a cell to send, once a unit. */
const NEED = "mesh_send to need";

/**
 * A cell whose want the node refused for now, at the count 3: the
 * want's own read finds nothing, its wait for the node's word finds
 * the refusal, and each read after answers `read`, each wait `waits`.
 */
async function refusedForNow(
	answers: Parameters<typeof cell>[0] = {},
	state: SenseState = {},
) {
	const one = cell(
		{
			reads: [QUIET],
			read: holding(shut(3)),
			...answers,
			waits: [holding(shut(3)), ...(answers.waits ?? [])],
		},
		state,
		45,
	);
	const said = await one.call({ action: "want", said: UNIT });
	return { ...one, said };
}

describe("a want the node refuses for now", () => {
	it("stands in the cell's presence, said refused with why", async () => {
		const { peer, said } = await refusedForNow();

		expect(peer.senses.map((one) => one.id)).toEqual([FIRST]);
		expect(said).not.toMatch(/^⊘|Nothing is wanted of it now/u);
		expect(said).toContain(FIRST);
		expect(said).toContain(WHY);
		expect(said).toMatch(/judges it again by itself/u);
		expect(said).toMatch(/told once/u);
	});

	it("is still lowered at once where the node doesn't say it can pass", async () => {
		const { peer, call } = cell(
			{
				waits: [
					holding(
						record({ state: "refused", told: [], why: "no such field" }),
					),
				],
			},
			{},
			45,
		);

		const said = await call({ action: "want", said: `${UNIT} on=colour` });

		expect(said).toMatch(/^⊘ Not taken: .*no such field/u);
		expect(said).toContain("Nothing is wanted of it now");
		expect(peer.senses).toEqual([]);
	});

	it("is shown by a read as refused for now, with why", async () => {
		const { call } = await refusedForNow();

		const said = await call({ action: "read" });

		expect(said).toContain(
			`${FIRST}: ${UNIT}: refused for now, and stands until its unit is open: ${WHY}`,
		);
	});

	it("is waited on, and a refusal that repeats is no word", async () => {
		const again = shut(9, { why: `${WHY}: the nearest unit open is another` });
		const { call, finished, waited } = await refusedForNow({
			waits: [holding(again)],
		});

		await call({ action: "wait", seconds: 60 });
		await until("the wait's end", () => finished.length > 0);

		expect(finished[0]?.summary).toMatch(/^No word in 60 seconds/u);
		expect(waited().slice(1)).toEqual([
			["wait", 60, 3],
			["wait", 60, 9],
		]);
	});

	it("ends a wait with word the moment the node takes it, once", async () => {
		const { call, finished } = await refusedForNow({
			waits: [holding(stands(12))],
		});

		await call({ action: "wait", seconds: 60 });
		await until("the wait's word", () => finished.length > 0);
		const word = finished[0]?.summary ?? "";

		expect(word).toContain(
			`${FIRST}: ${UNIT}: taken now that its unit is open (the node refused it before)`,
		);
		expect(word).toContain("checks=passing");
		expect(word).toMatch(/wait again with mesh_sense/u);
	});

	it("says so where the node took it and has read nothing of its unit yet", async () => {
		const { call, finished } = await refusedForNow({
			waits: [holding(taken(12))],
			read: holding(shut(3)),
		});

		await call({ action: "wait", seconds: 60 });
		await until("the wait's word", () => finished.length > 0);

		expect(finished[0]?.summary).toContain(
			"taken now that its unit is open (the node refused it before), nothing told yet",
		);
	});

	it("says it at the cell's next read where no wait is held, and not again", async () => {
		const { call } = await refusedForNow({ read: holding(stands(12)) });

		const first = await call({ action: "read" });
		const second = await call({ action: "read" });

		expect(first).toContain("taken now that its unit is open");
		expect(second).toContain(`${FIRST}: ${UNIT}: taken`);
		expect(second).not.toContain("now that its unit is open");
	});

	it("leaves a wait laid after the read that said it with nothing to say", async () => {
		const { call, finished } = await refusedForNow({
			read: holding(stands(12)),
		});
		await call({ action: "read" });

		await call({ action: "wait", seconds: 60 });
		await until("the wait's end", () => finished.length > 0);

		expect(finished[0]?.summary).toMatch(/^No word in 60 seconds/u);
	});

	it("waits where one want stands refused for now beside one that can't change", async () => {
		const second = "sense@2026-12-04T23:40:00.001Z";
		const ended = record({ want: second, seq: 4, state: "ended", told: [] });
		// Neither want's answer waits for its node's word: both come after.
		const { call, finished, waited } = cell({
			reads: [QUIET, QUIET],
			read: holding(shut(3), ended),
		});
		await call({ action: "want", said: UNIT });
		await call({ action: "want", said: "changes/git.example/jsama/tern/13" });
		await call({ action: "read" });

		await call({ action: "wait", seconds: 60 });
		await until("the wait's end", () => finished.length > 0);

		expect(finished[0]?.summary).toMatch(/^No word in 60 seconds/u);
		expect(waited().at(-1)).toEqual(["wait", 60, 4]);
	});
});

describe("the need to open a refused unit", () => {
	it("is told at the want, and not again at a read of the same unit", async () => {
		const { call, said } = await refusedForNow();

		const read = await call({ action: "read" });

		expect(said).toContain(NEED);
		expect(said).toContain("`table of senses`");
		expect(read).not.toContain(NEED);
		expect(read).toMatch(/send none again/u);
	});

	it("is not told again where the unit is dropped and wanted anew", async () => {
		const { call } = await refusedForNow();
		await call({ action: "drop", id: FIRST });

		const said = await call({ action: "want", said: `${UNIT} on=checks` });

		expect(said).toMatch(/judges it again by itself/u);
		expect(said).not.toContain(NEED);
		expect(said).toMatch(/send none again/u);
	});

	it("is told for another unit the node refuses", async () => {
		const other = "changes/git.example/jsama/skiff/4";
		const second = "sense@2026-12-04T23:40:00.001Z";
		const { call } = await refusedForNow({
			waits: [holding(shut(5, { want: second }))],
		});

		const said = await call({ action: "want", said: other });

		expect(said).toContain(NEED);
	});

	it("is told at a read where the refusal came after the want's answer", async () => {
		const { call } = cell({ reads: [QUIET], read: holding(shut(3)) });
		await call({ action: "want", said: UNIT });

		const first = await call({ action: "read" });
		const second = await call({ action: "read" });

		expect(first).toContain(NEED);
		expect(second).not.toContain(NEED);
	});
});

describe("what a cell keeps of the wants refused for now", () => {
	it("goes with a wait wherever it is carried, and a refusal at a new count is no word there", async () => {
		const { call, carries } = await refusedForNow({
			waits: [new Promise(() => {})],
		});
		await call({ action: "wait", seconds: 600 });
		const work = carries[0]?.anywhere?.();

		expect(work).toMatchObject({
			kind: SENSE_WAIT_WORK,
			refused: { stands: [FIRST], needed: [UNIT] },
		});

		// The machine it is carried to: its node judges the want anew.
		const there = cell({ read: holding(shut(1)), waits: [holding(taken(2))] });
		const taking = takeUpWait(work ?? { kind: SENSE_WAIT_WORK }, there.sensing);
		taking?.start(there.start());
		await until("the wait's word there", () => there.finished.length > 0);

		expect(there.waited()).toEqual([["wait", 600, 1]]);
		expect(there.finished[0]?.summary).toContain(
			"taken now that its unit is open",
		);
	});

	it("is kept in the session's log, and taken up by a start that holds none", async () => {
		const log: unknown[] = [];
		const write = (stood: unknown, refused?: unknown) => {
			const data = { stood, ...(refused ? { refused } : {}) };
			log.push({ type: "custom", customType: STOOD_KEPT, data });
		};
		const before: SenseState = {};
		takeStoodUp(before, log, write);
		await refusedForNow({}, before);

		expect(log.at(-1)).toMatchObject({
			data: { refused: { stands: [FIRST], needed: [UNIT] } },
		});

		const after: SenseState = {};
		takeStoodUp(after, log, write);
		const next = cell({ read: holding(shut(1)) }, after);
		await next.call({ action: "want", said: UNIT });
		const read = await next.call({ action: "read" });
		await next.call({ action: "wait", seconds: 60 });
		await until("the wait's end", () => next.finished.length > 0);

		expect(read).not.toContain(NEED);
		expect(next.finished[0]?.summary).toMatch(/^No word in 60 seconds/u);
	});

	it("lets go of a want its cell lowers", async () => {
		const state: SenseState = {};
		const { call } = await refusedForNow({}, state);

		await call({ action: "drop", id: FIRST });

		expect(state.refused?.stands).toEqual([]);
	});
});
