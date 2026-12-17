/**
 * A day's recalls counted: how many named a record another machine
 * keeps, and how long the machine's node took over each.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	asked,
	formatRecallsCount,
	recallsCounted,
	recallsSection,
} from "../../scripts/recalls-elsewhere.ts";

const HERE = "QEST-20261206-5HJZ8Z";
const FAR = "QEST-20261122-1OGSE7";

/** A recall as it is kept, with what `over` changes. */
const kept = (over: Record<string, unknown> = {}) =>
	JSON.stringify({
		asker: "7M6JKG",
		at: Date.parse("2026-12-17T09:30:00Z"),
		words: ["night", "repack"],
		found: [{ hypha: HERE, cells: [] }],
		read: 41,
		by: "recall",
		...over,
	});

/** A record another machine keeps, as a recall's line names it. */
const on = (machine: string) => ({ hypha: FAR, cells: [], machine });

/** A day's file of these lines. */
const day = (...lines: string[]) => `${lines.join("\n")}\n`;

describe("counting a day's recalls", () => {
	it("counts the recalls that named a record another machine keeps, by machine", () => {
		const counted = recallsCounted(
			day(
				kept(),
				kept({ found: [{ hypha: HERE, cells: [] }, on("kestrel")] }),
				kept({ found: [on("kestrel"), on("osprey"), on("kestrel")] }),
				kept({ found: [] }),
			),
		);

		expect(counted.recalls).toBe(4);
		expect(counted.elsewhere).toBe(2);
		expect([...counted.machines]).toEqual([
			["kestrel", 2],
			["osprey", 1],
		]);
	});

	it("counts what each recall's node came to, and how long it took, shortest first", () => {
		const counted = recallsCounted(
			day(
				kept({ node: { ms: 900, asked: 1, silent: 0 } }),
				kept({ node: { ms: 45_020, asked: 2, silent: 1 } }),
				kept({ node: { ms: 4, asked: 0, silent: 0, none: "older" } }),
				kept({ node: { ms: 12, asked: 0, silent: 0 } }),
				kept(),
			),
		);

		expect(counted).toMatchObject({
			recalls: 5,
			asked: 4,
			reached: 2,
			silent: 1,
			ms: [4, 12, 900, 45_020],
		});
		expect([...counted.none]).toEqual([["older", 1]]);
	});

	it("counts a line cut short, or one that is no recall, and reads past it", () => {
		const counted = recallsCounted(
			day(kept(), '{"asker":"7M6J', "[]", '{"words":[]}', "", kept()),
		);

		expect(counted.recalls).toBe(2);
		expect(counted.unread).toBe(3);
	});
});

describe("saying a day's count", () => {
	it("says each count on a line of its own, and the node's time by its share", () => {
		const said = formatRecallsCount(
			"tern",
			"2026-12-17",
			recallsCounted(
				day(
					kept({
						found: [on("kestrel")],
						node: { ms: 900, asked: 1, silent: 0 },
					}),
					kept({ node: { ms: 45_020, asked: 1, silent: 1 } }),
					kept({ node: { ms: 4, asked: 0, silent: 0, none: "older" } }),
					'{"asker":',
				),
			),
		);

		expect(said).toBe(
			[
				"Recalls on tern on 2026-12-17 (UTC): 3, and 1 line that couldn't be read.",
				"Named a record another machine keeps: 1 (on kestrel 1).",
				"Asked this machine's node: 3. It asked another machine for 2, a machine it asked was silent in 1, and it named no machine in 1 (older 1).",
				"The node took, over 3 recalls: half within 900 ms, nine in ten within 45020 ms, the longest 45020 ms.",
				"",
			].join("\n"),
		);
	});

	it("says no time of a node where none was asked", () => {
		const said = formatRecallsCount(
			"tern",
			"2026-12-17",
			recallsCounted(day(kept())),
		);

		expect(said).toBe(
			[
				"Recalls on tern on 2026-12-17 (UTC): 1.",
				"Named a record another machine keeps: 0.",
				"Asked this machine's node: 0. It asked another machine for 0, a machine it asked was silent in 0, and it named no machine in 0.",
				"",
			].join("\n"),
		);
	});
});

describe("the section a day's measure holds", () => {
	const HEADING = "## Recalls That Named Another Machine's Record";

	/** A mesh folder keeping `lines` as the recalls of 17 December. */
	const meshKeeping = (...lines: string[]): string => {
		const mesh = mkdtempSync(join(tmpdir(), "recalls-"));
		mkdirSync(join(mesh, "recalls"));
		writeFileSync(join(mesh, "recalls", "2026-12-17.jsonl"), day(...lines));
		return mesh;
	};

	it("says the day's count under its heading, then what it leaves out", () => {
		const mesh = meshKeeping(
			kept({ found: [on("kestrel")], node: { ms: 900, asked: 1, silent: 0 } }),
			kept(),
		);

		const lines = recallsSection("2026-12-17", mesh, "tern").split("\n");

		expect(lines.slice(0, 4)).toEqual([
			HEADING,
			"",
			"Recalls on tern on 2026-12-17 (UTC): 2.",
			"Named a record another machine keeps: 1 (on kestrel 1).",
		]);
		expect(lines.at(-2)).toMatch(/^Known wrong: it counts this machine's/u);
		expect(lines.at(-1)).toBe("");
	});

	it("says a day no recall was kept of as that, and counts nothing", () => {
		const said = recallsSection("2026-12-16", meshKeeping(kept()), "tern");

		expect(said.split("\n").slice(0, 3)).toEqual([
			HEADING,
			"",
			"No recall was kept on tern on 2026-12-16 (UTC).",
		]);
	});

	it("says why where the day's file can't be read, and still makes a section", () => {
		const mesh = mkdtempSync(join(tmpdir(), "recalls-"));
		mkdirSync(join(mesh, "recalls", "2026-12-17.jsonl"), { recursive: true });

		const said = recallsSection("2026-12-17", mesh, "tern");

		expect(said.split("\n")[2]).toMatch(/^Not counted for 2026-12-17: EISDIR/u);
	});
});

describe("what a run of the count is asked", () => {
	const NOW = Date.parse("2026-12-18T00:10:00Z");

	it("counts the last whole day of this machine's mesh where nothing is said", () => {
		expect(asked([], NOW)).toEqual({ day: "2026-12-17" });
	});

	it("takes a day and a folder", () => {
		expect(asked(["--mesh", "/a/mesh", "--day", "2026-12-16"], NOW)).toEqual({
			day: "2026-12-16",
			mesh: "/a/mesh",
		});
	});

	it.each([
		[["--day"], "--day wants a value"],
		[["--day", "--mesh"], "--day wants a value"],
		[["--day", "yesterday"], "Not an option this takes: --day yesterday"],
		[["--week", "1"], "Not an option this takes: --week 1"],
	])("refuses %j", (args, why) => {
		expect(asked(args, NOW)).toBe(why);
	});
});
