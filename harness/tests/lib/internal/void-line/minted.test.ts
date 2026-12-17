/**
 * The id the void's program mints for the cell a line starts, so the
 * line can name the cell's address at his Return, and whether the
 * record says the last cell begun under such an id came up answering
 * to it, which is all that lets the line say the address before the
 * cell is there.
 */

import { describe, expect, it } from "vitest";
import {
	mintedAt,
	mintedStood,
} from "../../../../lib/internal/void-line/minted.ts";

const ID = "QEST-20261216-0SPREY";
const LINE = "2026-12-16 14:05";

const unheld = (line: string, as?: string) => ({
	line,
	event: "unheld",
	...(as === undefined ? {} : { as }),
});
const spawned = (line: string, cell: string) => ({
	line,
	event: "spawned",
	cell,
});

describe("the id minted for the cell a line starts", () => {
	it("is a hypha's, dated by the day in UTC, whatever this machine's own", () => {
		const late = Date.UTC(2026, 11, 17, 0, 30);
		expect(mintedAt(late)).toMatch(/^QEST-20261217-[0-9A-Z]{6}$/u);
		const early = Date.UTC(2026, 11, 16, 23, 30);
		expect(mintedAt(early)).toMatch(/^QEST-20261216-[0-9A-Z]{6}$/u);
	});

	it("is another each time", () => {
		const at = Date.UTC(2026, 11, 16, 12);
		expect(mintedAt(at)).not.toBe(mintedAt(at));
	});
});

describe("whether the last cell begun under a minted id answers to it", () => {
	it("is not known where no cell was begun under one", () => {
		expect(mintedStood([])).toBeUndefined();
		expect(
			mintedStood([unheld(LINE), spawned(LINE, "0SPREY")]),
			"a cell begun before ids were minted says nothing",
		).toBeUndefined();
		expect(
			mintedStood([unheld(LINE, ID)]),
			"one still starting says nothing yet",
		).toBeUndefined();
	});

	it("holds where that cell came up at the id's tag", () => {
		expect(mintedStood([unheld(LINE, ID), spawned(LINE, "0SPREY")])).toBe(ID);
	});

	it("doesn't where it came up at another address", () => {
		expect(
			mintedStood([unheld(LINE, ID), spawned(LINE, "K3STRL")]),
		).toBeUndefined();
	});

	it("goes by the last such cell alone, so one minted over ends it", () => {
		const next = "2026-12-16 15:10";
		const events = [
			unheld(LINE, ID),
			spawned(LINE, "0SPREY"),
			unheld(next, "QEST-20261216-T3RN02"),
		];
		expect(
			mintedStood(events),
			"a later line still starting changes nothing",
		).toBe(ID);
		expect(mintedStood([...events, spawned(next, "K3STRL")])).toBeUndefined();
		expect(mintedStood([...events, spawned(next, "T3RN02")])).toBe(
			"QEST-20261216-T3RN02",
		);
	});
});
