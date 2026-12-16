/**
 * The ledger's file given back its free pages by the keeper's pass:
 * only once they pass half of it, only with room on the disk for the
 * work, and said in one line beside the ledger.
 */

import {
	mkdtempSync,
	readFileSync,
	rmSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	SHRINK_SPARE_BYTES,
	SHRUNK_NAME,
	settleShrink,
} from "../../../extensions/spend-workflow/shrink.ts";
import { SHRINK_STOPPED } from "../../../lib/core/observability/ledger/index.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ledger-shrunk-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** Noon on 16 December 2026. */
const NOON = Date.parse("2026-12-16T12:00:00.000Z");

/** The page size the stand-in ledger says. */
const PAGE = 4096;

/** A disk with room for any shrink here. */
const ROOMY = (): number => 1024 * 1024 * 1024 * 1024;

/**
 * Stands in for a ledger of `pages` pages, `free` of them free, whose
 * file is that long: a shrink cuts the file to the pages kept, moves
 * the clock on by `took`, or fails as `fails` says.
 */
function ledger(pages: number, free: number, took = 0, fails?: Error) {
	const state = { pages, free, shrinks: 0, clock: 0 };
	writeFileSync(join(dir, "ledger.db"), Buffer.alloc(pages * PAGE));
	writeFileSync(join(dir, "ledger.db-wal"), Buffer.alloc(PAGE));
	return {
		state,
		clock: () => state.clock,
		ledger: {
			pages: async () => ({
				pages: state.pages,
				free: state.free,
				pageBytes: PAGE,
			}),
			shrink: async () => {
				state.shrinks += 1;
				state.clock += took;
				if (fails) throw fails;
				state.pages -= state.free;
				state.free = 0;
				truncateSync(join(dir, "ledger.db"), state.pages * PAGE);
				truncateSync(join(dir, "ledger.db-wal"), 0);
				return { truncated: true };
			},
		},
	};
}

/** The line beside the ledger, as an object. */
function said(): unknown {
	return JSON.parse(readFileSync(join(dir, SHRUNK_NAME), "utf8"));
}

describe("the ledger's file, at a keeper's pass", () => {
	it("is left as it is while its free pages are half of it or under", async () => {
		const { state, ledger: held } = ledger(100, 50);

		const did = await settleShrink(dir, held, { now: NOON, room: ROOMY });

		expect(did).toEqual({ kind: "none" });
		expect(state.shrinks).toBe(0);
		expect(() => said(), "no line is written").toThrow();
	});

	it("is shrunk once its free pages pass half of it, and the line says what that did", async () => {
		const { state, ledger: held, clock } = ledger(100, 51, 1234);

		const did = await settleShrink(dir, held, {
			now: NOON,
			room: ROOMY,
			clock,
		});

		expect(state.shrinks).toBe(1);
		const line = {
			at: "2026-12-16T12:00:00.000Z",
			pages: [100, 49],
			bytes: { ledger: [100 * PAGE, 49 * PAGE], wal: [PAGE, 0] },
			shrinkMs: 1234,
			truncated: true,
		};
		expect(did).toEqual({ kind: "shrunk", ...line });
		expect(said()).toEqual(line);
	});

	it("is left where the disk lacks room for a working copy and a log of what it keeps, and says the figure", async () => {
		const { state, ledger: held } = ledger(100, 60);
		const needs = 2 * 40 * PAGE + SHRINK_SPARE_BYTES;

		const did = await settleShrink(dir, held, {
			now: NOON,
			room: () => needs - 1,
		});

		expect(state.shrinks).toBe(0);
		expect(did).toMatchObject({ kind: "refused" });
		expect(said()).toEqual({
			refused: `A shrink needs ${needs} bytes free beside the ledger, and ${needs - 1} are.`,
			tried: "2026-12-16T12:00:00.000Z",
		});
	});

	it("is shrunk with exactly the room it needs", async () => {
		const { state, ledger: held } = ledger(100, 60);

		await settleShrink(dir, held, {
			now: NOON,
			room: () => 2 * 40 * PAGE + SHRINK_SPARE_BYTES,
		});

		expect(state.shrinks).toBe(1);
	});

	it("says why a shrink failed and throws nothing, keeping what the last one said", async () => {
		const first = ledger(100, 60, 10);
		await settleShrink(dir, first.ledger, {
			now: NOON,
			room: ROOMY,
			clock: first.clock,
		});
		const shrunk = said();
		const { ledger: held } = ledger(
			100,
			60,
			0,
			new Error("SQLITE_BUSY: database is locked"),
		);

		const did = await settleShrink(dir, held, {
			now: NOON + 60_000,
			room: ROOMY,
		});

		expect(did).toEqual({
			kind: "failed",
			why: "SQLITE_BUSY: database is locked",
		});
		expect(said()).toEqual({
			...(shrunk as object),
			failed: "SQLITE_BUSY: database is locked",
			tried: "2026-12-16T12:01:00.000Z",
		});
	});

	it("forgets an earlier failure once a shrink goes through", async () => {
		const failing = ledger(100, 60, 0, new Error("no"));
		await settleShrink(dir, failing.ledger, { now: NOON, room: ROOMY });
		const { ledger: held } = ledger(100, 60);

		await settleShrink(dir, held, { now: NOON + 60_000, room: ROOMY });

		expect(said()).not.toHaveProperty("failed");
		expect(said()).not.toHaveProperty("tried");
	});

	it("asks nothing of a ledger once it is told to stop", async () => {
		const { state, ledger: held } = ledger(100, 60);
		const stop = new AbortController();
		stop.abort();

		const did = await settleShrink(dir, held, {
			now: NOON,
			room: ROOMY,
			stop: stop.signal,
		});

		expect(did).toEqual({ kind: "stopped" });
		expect(state.shrinks).toBe(0);
		expect(() => said(), "no line is written").toThrow();
	});

	it("writes no line for a shrink stopped part way: nothing was done", async () => {
		const { ledger: held } = ledger(100, 60, 0, new Error(SHRINK_STOPPED));

		const did = await settleShrink(dir, held, { now: NOON, room: ROOMY });

		expect(did).toEqual({ kind: "stopped" });
		expect(() => said(), "no line is written").toThrow();
	});

	it("says a ledger that can't be asked its pages failed", async () => {
		const did = await settleShrink(
			dir,
			{
				pages: async () => {
					throw new Error("closed");
				},
				shrink: async () => ({ truncated: true }),
			},
			{ now: NOON, room: ROOMY },
		);

		expect(did).toEqual({ kind: "failed", why: "closed" });
	});
});
