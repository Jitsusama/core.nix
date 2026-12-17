/**
 * The one file a mechanism's holdings are kept in: a line each time its
 * condition held, saying how often it fired, bound in size, and never
 * a reason for anything to fail.
 */

import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	FIRINGS_MAX_BYTES,
	firingsFile,
	type Held,
	heldSince,
	keepHeld,
} from "../../../../lib/internal/firings/kept.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";

const root = scratchFolder("firings-kept-");
let folder: string;
beforeEach(() => {
	folder = join(root(), "firings");
});

const held = (at: string, fired: number, more: Partial<Held> = {}): Held => ({
	at,
	mechanism: "warmer",
	fired,
	session: "session-a",
	...more,
});

describe("the file of what held and what fired", () => {
	it("keeps each holding as one line, with how often its mechanism fired", async () => {
		const first = held("2026-12-15T10:00:00.000Z", 0, {
			why: "not warming: the request did not ask for an hour's cache",
		});
		const second = held("2026-12-15T11:00:00.000Z", 2);

		expect(await keepHeld(folder, first), "the first line is kept").toBe(true);
		expect(await keepHeld(folder, second), "the second line is kept").toBe(
			true,
		);

		const lines = readFileSync(firingsFile(folder), "utf8").split("\n");
		expect(lines.map((line) => line && JSON.parse(line))).toEqual([
			first,
			second,
			"",
		]);
	});

	it("keeps what a holding is counted against elsewhere, a sum and never words", async () => {
		const sum = "9f".repeat(32);
		await keepHeld(folder, held("2026-12-16T10:00:00.000Z", 1, { ref: sum }));
		await keepHeld(
			folder,
			held("2026-12-16T10:01:00.000Z", 0, { ref: "fit the new pin" }),
		);

		const read = await heldSince(folder, Date.parse("2026-12-16T00:00:00Z"));

		expect(read.map((line) => line.ref)).toEqual([sum, undefined]);
		expect(readFileSync(firingsFile(folder), "utf8")).not.toContain("pin");
	});

	it("answers the holdings since a time, leaving out a line that is no holding", async () => {
		await keepHeld(folder, held("2026-12-14T09:00:00.000Z", 1));
		await keepHeld(folder, held("2026-12-15T10:00:00.000Z", 0));
		writeFileSync(
			firingsFile(folder),
			[
				"not json",
				JSON.stringify({ at: "2026-12-15T10:30:00.000Z", mechanism: "warmer" }),
				JSON.stringify(held("2026-12-15T10:45:00.000Z", -1)),
				JSON.stringify(held("never", 1)),
				JSON.stringify(
					held("2026-12-15T10:50:00.000Z", 1, { mechanism: "A b" }),
				),
				"",
			].join("\n"),
			{ flag: "a" },
		);
		await keepHeld(folder, held("2026-12-15T11:00:00.000Z", 3));

		const since = Date.parse("2026-12-15T00:00:00.000Z");
		expect(await heldSince(folder, since)).toEqual([
			held("2026-12-15T10:00:00.000Z", 0),
			held("2026-12-15T11:00:00.000Z", 3),
		]);
	});

	it("answers nothing where nothing has been kept", async () => {
		expect(await heldSince(folder, 0)).toEqual([]);
	});

	it("moves a file past its bound aside, and still reads what it moved", async () => {
		await keepHeld(folder, held("2026-12-15T10:00:00.000Z", 1));
		writeFileSync(firingsFile(folder), "x".repeat(FIRINGS_MAX_BYTES), {
			flag: "a",
		});

		await keepHeld(folder, held("2026-12-15T11:00:00.000Z", 0));
		await keepHeld(folder, held("2026-12-15T12:00:00.000Z", 0));

		expect(readdirSync(folder).sort()).toEqual([
			"firings.jsonl",
			"firings.jsonl.1",
		]);
		expect(statSync(firingsFile(folder)).size).toBeLessThan(1_000);
		expect((await heldSince(folder, 0)).map((row) => row.at)).toEqual([
			"2026-12-15T10:00:00.000Z",
			"2026-12-15T11:00:00.000Z",
			"2026-12-15T12:00:00.000Z",
		]);
	});

	it("keeps a reason to one short line", async () => {
		await keepHeld(
			folder,
			held("2026-12-15T10:00:00.000Z", 0, {
				why: `stopped:\n${"a run started ".repeat(40)}`,
			}),
		);

		const [row] = await heldSince(folder, 0);
		expect(row?.why).toMatch(/^stopped: a run started /);
		expect(row?.why?.length).toBeLessThanOrEqual(160);
	});

	it("keeps no control character of a reason, which a provider's error may carry", async () => {
		await keepHeld(
			folder,
			held("2026-12-15T10:00:00.000Z", 0, {
				why: "stopped: warm failed: \u001b[31m401\u0007 denied\u0000",
			}),
		);

		expect((await heldSince(folder, 0)).map((row) => row.why)).toEqual([
			"stopped: warm failed: [31m401 denied",
		]);
	});

	it("keeps nothing under a name that is no mechanism's, since a file is named by it", async () => {
		expect(
			await keepHeld(
				folder,
				held("2026-12-15T10:00:00.000Z", 0, { mechanism: "../escaped" }),
			),
			"a holding under a path for a name",
		).toBe(false);
		expect(await heldSince(folder, 0)).toEqual([]);
	});

	it("reads nothing of a file far past its bound, which it did not write", async () => {
		await keepHeld(folder, held("2026-12-15T10:00:00.000Z", 1));
		const line = `${JSON.stringify(held("2026-12-15T09:00:00.000Z", 0))}\n`;
		writeFileSync(
			`${firingsFile(folder)}.1`,
			line.repeat(Math.ceil((2 * FIRINGS_MAX_BYTES) / line.length) + 1),
		);

		expect((await heldSince(folder, 0)).map((row) => row.at)).toEqual([
			"2026-12-15T10:00:00.000Z",
		]);
	});

	it("keeps its file for the account alone", async () => {
		await keepHeld(folder, held("2026-12-15T10:00:00.000Z", 1));

		expect(statSync(firingsFile(folder)).mode & 0o777).toBe(0o600);
		expect(statSync(folder).mode & 0o777).toBe(0o700);
	});

	it("says it kept nothing, and throws nothing, where its folder can't be made", async () => {
		const blocked = join(folder, "..", "a-file");
		writeFileSync(blocked, "");

		expect(
			await keepHeld(
				join(blocked, "firings"),
				held("2026-12-15T10:00:00.000Z", 1),
			),
			"a folder that can't be made keeps nothing",
		).toBe(false);
		expect(await heldSince(join(blocked, "firings"), 0)).toEqual([]);
	});
});
