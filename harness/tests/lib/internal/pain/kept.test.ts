/**
 * The file a machine keeps of its sessions' pains: a line for each,
 * read back since a time, bounded, and never a reason for a throw.
 */

import { existsSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	keepPain,
	PAINS_MAX_BYTES,
	painsFile,
	painsSince,
} from "../../../../lib/internal/pain/kept.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import {
	BODY_SIGN,
	BODY_WORDS,
	HOUR,
	NOON,
	pain,
	painsIn,
} from "../../../support/pain-scratch.ts";

const folder = scratchFolder("pain-kept-");

describe("the file of a machine's pains", () => {
	it("keeps a line for each pain, as its session met it", async () => {
		await keepPain(folder(), pain(2));
		await keepPain(folder(), pain(1, { session: "session-b" }));

		expect(painsIn(folder())).toEqual([
			{
				at: "2026-12-16T10:00:00.000Z",
				kind: "refused",
				tool: "review_offer",
				words: BODY_WORDS,
				sign: BODY_SIGN,
				session: "session-a",
			},
			{
				at: "2026-12-16T11:00:00.000Z",
				kind: "refused",
				tool: "review_offer",
				words: BODY_WORDS,
				sign: BODY_SIGN,
				session: "session-b",
			},
		]);
	});

	it("is the account's alone", async () => {
		await keepPain(folder(), pain(1));

		expect(statSync(painsFile(folder())).mode & 0o777).toBe(0o600);
	});

	it("reads back what was kept at or after a time, in the order kept", async () => {
		await keepPain(folder(), pain(30));
		await keepPain(folder(), pain(3));
		await keepPain(folder(), pain(1));

		const rows = await painsSince(folder(), NOON - 24 * HOUR);

		expect(rows.map((row) => row.at)).toEqual([
			"2026-12-16T09:00:00.000Z",
			"2026-12-16T11:00:00.000Z",
		]);
	});

	it("keeps its words to one short line", async () => {
		await keepPain(
			folder(),
			pain(1, { words: `a\nb\u0007 ${"c".repeat(400)}` }),
		);

		const [row] = await painsSince(folder(), 0);

		expect(row?.words).toBe(`a b ${"c".repeat(156)}`);
	});

	it("never keeps a pain whose signature reads as none", async () => {
		expect(
			await keepPain(folder(), pain(1, { sign: "../elsewhere" })),
			"whether the pain was kept",
		).toBe(false);
		expect(painsIn(folder())).toEqual([]);
	});

	it("reads past a line that is no pain", async () => {
		await keepPain(folder(), pain(2));
		writeFileSync(
			painsFile(folder()),
			[
				"half a li",
				JSON.stringify({ ...pain(1), kind: "slow" }),
				JSON.stringify({ ...pain(1), sign: "pain-zz" }),
				JSON.stringify({ ...pain(1), at: "yesterday" }),
				JSON.stringify(pain(1)),
				"",
			].join("\n"),
			{ flag: "a" },
		);

		expect((await painsSince(folder(), 0)).map((row) => row.at)).toEqual([
			"2026-12-16T10:00:00.000Z",
			"2026-12-16T11:00:00.000Z",
		]);
	});

	it("moves a file past its bound aside, and still reads it", async () => {
		await keepPain(folder(), pain(3));
		writeFileSync(painsFile(folder()), " ".repeat(PAINS_MAX_BYTES), {
			flag: "a",
		});

		await keepPain(folder(), pain(1));

		expect(existsSync(`${painsFile(folder())}.1`), "the file moved aside").toBe(
			true,
		);
		expect(painsIn(folder())).toHaveLength(1);
		expect(await painsSince(folder(), 0)).toHaveLength(2);
	});

	it("reads a folder that isn't there as holding nothing", async () => {
		expect(await painsSince(join(folder(), "none"), 0)).toEqual([]);
	});

	it("says a pain was not kept where its folder can't be made", async () => {
		writeFileSync(join(folder(), "a-file"), "");

		expect(
			await keepPain(join(folder(), "a-file", "under"), pain(1)),
			"whether the pain was kept",
		).toBe(false);
	});
});
