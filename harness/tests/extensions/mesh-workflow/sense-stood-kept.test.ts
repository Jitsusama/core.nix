/**
 * What each unit a cell has read held, kept in its session's log.
 *
 * A wait under way carries what it had read through a start of its
 * session's pi. With no wait out at the start, as where its last one
 * had just ended on word, nothing carried it: the process that started
 * held nothing, so the first wait laid there ended on the node's
 * telling of each sense anew, though nothing named had moved (a cell
 * holding six senses, 17 December 2026). The log keeps it now, and
 * the tool takes it up for the wants its process holds nothing of.
 */

import { describe, expect, it } from "vitest";
import type { SenseState } from "../../../extensions/mesh-workflow/tools/sense.ts";
import {
	keepStood,
	STOOD_KEPT,
	stoodKeptIn,
	takeStoodUp,
} from "../../../extensions/mesh-workflow/tools/sense-stood-kept.ts";
import { until } from "../../support/until.ts";
import {
	cell,
	FIRST,
	holding,
	record,
	UNIT,
	useCells,
} from "./support/sense.ts";

useCells();

/** The first want's record at `seq`, naming no change, its checks as said. */
const stands = (seq: number, checks = "passing") =>
	record({
		seq,
		told: [
			{
				unit: UNIT,
				at: "2026-12-04T23:39:00Z",
				changed: [],
				fields: { checks: [checks] },
			},
		],
	});

/** A session's log, and what writes an entry of what was read into it. */
function logOf() {
	const log: unknown[] = [];
	const write = (stood: unknown) => {
		log.push({ type: "custom", customType: STOOD_KEPT, data: { stood } });
	};
	return { log, write };
}

/** A cell that read the first want told of its checks, and its log. */
async function readOnce() {
	const { log, write } = logOf();
	const state: SenseState = {};
	takeStoodUp(state, log, write);
	const first = cell({ read: holding(record()) }, state);
	await first.call({ action: "want", said: UNIT });
	await first.call({ action: "read" });
	return { log, write, first };
}

/** The cell as its pi starts again with no wait out, over what `log` kept. */
function startedAgain(
	log: unknown[],
	write: (stood: unknown) => void,
	read: ReturnType<typeof holding>,
) {
	const state: SenseState = {};
	takeStoodUp(state, log, write);
	return cell({ read, waits: [new Promise(() => {})] }, state);
}

describe("what a cell has read, kept in its log", () => {
	it("is kept as it is read, and not again while it holds the same", async () => {
		const { log, first } = await readOnce();
		await first.call({ action: "read" });

		expect(log).toEqual([
			{
				type: "custom",
				customType: STOOD_KEPT,
				data: {
					stood: { [FIRST]: { [UNIT]: expect.stringMatching(/^[0-9a-f]+$/u) } },
				},
			},
		]);
	});

	it("keeps nothing of a want once it is lowered", async () => {
		const { log, first } = await readOnce();

		await first.call({ action: "drop", id: FIRST });

		expect(stoodKeptIn(log)).toEqual({});
	});

	it("is read back from the newest entry, and only what reads as it was written", () => {
		const { log, write } = logOf();
		write({ [FIRST]: { [UNIT]: "00aa" } });
		write({ [FIRST]: { [UNIT]: "11bb", "no unit": "22cc" }, other: 4 });

		expect(stoodKeptIn(log)).toEqual({ [FIRST]: { [UNIT]: "11bb" } });
		expect(stoodKeptIn([]), "a log that kept none").toBe(undefined);
		expect(
			stoodKeptIn([{ type: "custom", customType: STOOD_KEPT, data: 4 }]),
			"an entry of no shape",
		).toBe(undefined);
	});
});

describe("a wait laid after a start that carried none", () => {
	it("says nothing of a sense its node took anew that holds what the log kept", async () => {
		const { log, write } = await readOnce();

		const next = startedAgain(log, write, holding(stands(9)));
		await next.call({ action: "want", said: UNIT });
		await next.call({ action: "wait", seconds: 120 });
		await until("it waits on", () => next.waited().length > 0);

		expect(next.finished, "no turn for a start").toEqual([]);
	});

	it("is told once how the sense stands where it holds something else", async () => {
		const { log, write } = await readOnce();

		const next = startedAgain(log, write, holding(stands(9, "failing")));
		await next.call({ action: "want", said: UNIT });
		await next.call({ action: "wait", seconds: 120 });
		await until("the word is said", () => next.finished.length > 0);

		expect(next.finished.length, "said once").toBe(1);
		expect(next.finished[0]?.summary).toContain("checks=failing");
	});

	it("is told how each stands where its log kept nothing, as before", async () => {
		const { log, write } = logOf();

		const next = startedAgain(log, write, holding(stands(9)));
		await next.call({ action: "want", said: UNIT });
		await next.call({ action: "wait", seconds: 120 });
		await until("the word is said", () => next.finished.length > 0);

		expect(next.finished[0]?.summary).toContain("checks=passing");
	});
});

describe("what a session's tool holds of its senses", () => {
	/** A pi that keeps what is appended to its session's log. */
	function piOf() {
		const appended: unknown[][] = [];
		const pi = {
			appendEntry: (...entry: unknown[]) => {
				appended.push(entry);
			},
		};
		return { pi, appended };
	}

	it("takes up what its log kept, and keeps in it what is read from then", async () => {
		const { log } = await readOnce();
		const { pi, appended } = piOf();
		const ctx = { sessionManager: { getBranch: () => log } };

		const state = keepStood<SenseState>({}, pi, ctx as never);

		expect(state.stood).toEqual(stoodKeptIn(log));
		const next = cell({ read: holding(stands(9, "failing")) }, state);
		await next.call({ action: "want", said: UNIT });
		await next.call({ action: "read" });
		expect(appended).toEqual([
			[STOOD_KEPT, { stood: { [FIRST]: { [UNIT]: expect.any(String) } } }],
		]);
	});

	// What the process holds of a want is newer than what its log kept.
	it("keeps what it holds of a want over what its log kept of it", () => {
		const { log, write } = logOf();
		write({
			[FIRST]: { [UNIT]: "00aa" },
			"sense@2026-12-04T23:41:00.000Z": {},
		});
		const { pi } = piOf();
		const ctx = { sessionManager: { getBranch: () => log } };

		const state = keepStood<SenseState>(
			{ stood: { [FIRST]: { [UNIT]: "11bb" } } },
			pi,
			ctx as never,
		);

		expect(state.stood).toEqual({
			[FIRST]: { [UNIT]: "11bb" },
			"sense@2026-12-04T23:41:00.000Z": {},
		});
	});

	// A carried wait taken up before any call brought what the log holds.
	it("writes nothing for a wait taken up that reads what it brought", async () => {
		const { pi, appended } = piOf();
		const state: SenseState = {};
		const first = cell({ read: holding(record()) }, state);
		await first.call({ action: "want", said: UNIT });
		await first.call({ action: "read" });

		keepStood(state, pi);
		await first.call({ action: "read" });

		expect(appended).toEqual([]);
	});
});
