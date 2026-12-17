/**
 * A wait that names its time ends inside the hour the model's cache
 * is kept. A wait of a whole hour ended a moment after that cache
 * had gone, so the turn its end started wrote the session's whole
 * context again: one cell asked 31 such waits from 11 to 13 December
 * 2026 and each woke it 60.1 minutes after its last turn.
 */
import { describe, expect, it } from "vitest";
import { NAMED_WAIT_MOST_SECONDS } from "../../../extensions/mesh-workflow/tools/sense-words.ts";
import { until } from "../../support/until.ts";
import { cell, UNIT, useCells } from "./support/sense.ts";

useCells();

describe("a wait that names its time", () => {
	it("ends at 55 minutes where more was asked, and says why", async () => {
		const { call, waited, finished } = cell();
		await call({ action: "want", said: UNIT });

		const said = await call({ action: "wait", seconds: 3600 });
		await until("the wait's end", () => finished.length > 0);

		expect(NAMED_WAIT_MOST_SECONDS).toBe(55 * 60);
		expect(said).toMatch(/^Waiting up to 3300 seconds for word of 1 sense/);
		expect(said, "what was asked, and why it is cut").toMatch(
			/not the 3600 asked: .*the model's cache.*write its whole context again/,
		);
		expect(waited(), "the node is asked for no longer").toEqual([
			["wait", 3300, 0],
		]);
		expect(finished[0]?.summary).toMatch(/^No word in 3300 seconds/);
	});

	it("lasts as long as asked at 55 minutes and under, with nothing more said", async () => {
		const { call, waited, finished } = cell();
		await call({ action: "want", said: UNIT });

		const said = await call({ action: "wait", seconds: 3300 });
		await until("the wait's end", () => finished.length > 0);

		expect(said).toMatch(/^Waiting up to 3300 seconds for word of 1 sense/);
		expect(said).not.toContain("asked");
		expect(waited()).toEqual([["wait", 3300, 0]]);
	});

	it("still asks its node an hour at a time where it names no time", async () => {
		const { call, waited, settled } = cell({
			waits: [new Promise(() => {})],
		});
		await call({ action: "want", said: UNIT });

		const said = await call({ action: "wait" });
		await settled();

		expect(said).toMatch(/until one changes/);
		expect(waited()).toEqual([["wait", 3600, 0]]);
	});

	it("is refused past the hour its node allows, naming where it ends", async () => {
		const { call } = cell();
		await call({ action: "want", said: UNIT });

		expect(await call({ action: "wait", seconds: 3601 })).toMatch(
			/^⊘ .*1 to 3600 seconds.*3300/,
		);
	});
});
