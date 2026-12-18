/**
 * What Joel put on top, said to every session as it next works, and
 * counted as each one reads it.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { describe, expect, it } from "vitest";
import {
	onTopFile,
	onTopReader,
	onTopReads,
	readsOf,
} from "../../../../extensions/quest-workflow/wiring/on-top.ts";

/** 09:12 in Toronto on Saturday 14 November 2026. */
const SATURDAY = Date.parse("2026-11-14T14:12:00.000Z");
const DAY_MS = 86_400_000;
const ZONE = "America/Toronto";

const TOP = {
	quests: [
		{ id: "QEST-20261101-WJATIN", title: "Ferry v3" },
		{ id: "QEST-20261101-WM4KSZ", title: "Cistern Once More" },
	],
	why: "ship by Friday; everything else yields",
	until: "2026-11-20",
	at: "2026-11-14T14:12:00.000Z",
	by: "joel",
};

function folder(): { file: string; reads: string } {
	const root = mkdtempSync(join(tmpdir(), "on-top-"));
	return { file: join(root, "top.json"), reads: join(root, "top-reads") };
}

function reader(
	where: { file: string; reads: string },
	session: string,
	now: () => number = () => SATURDAY,
) {
	return onTopReader({ ...where, session: () => session, now, zone: ZONE });
}

describe("what is on top", () => {
	it("says the quests, why in his words, and until when", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		const said = reader(where, "s1")();
		expect(said, "the standing text").toContain(
			"Ferry v3 (QEST-20261101-WJATIN), Cistern Once More (QEST-20261101-WM4KSZ)",
		);
		expect(said).toContain('"ship by Friday; everything else yields"');
		expect(said).toContain("until Fri 20 Nov");
		expect(said).toContain("Joel put these on top at 09:12 on Sat 14 Nov");
	});

	it("says nothing when nothing is on top", () => {
		expect(reader(folder(), "s1")(), "no file").toBeNull();
	});

	it("lapses the day after its end", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		const friday = reader(where, "s1", () => SATURDAY + 6 * DAY_MS);
		const later = reader(where, "s1", () => SATURDAY + 7 * DAY_MS);
		expect(
			[friday() === null, later()],
			"said on its last day, gone the day after",
		).toEqual([false, null]);
	});

	it("holds what it last read while the file is half written", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		const read = reader(where, "s1");
		const before = read();
		writeFileSync(where.file, '{"quests": [');
		expect([before === null, read() === before], "the last whole file").toEqual(
			[false, true],
		);
	});

	// A filesystem's clock can tick slower than two writes: the lender's
	// read both of a test's writes at one time, so the second went unread.
	it("reads a new top written within the same tick as the last", () => {
		const where = folder();
		const tick = new Date(SATURDAY);
		writeFileSync(where.file, JSON.stringify(TOP));
		utimesSync(where.file, tick, tick);
		const read = reader(where, "s1");
		read();
		const next = { ...TOP, why: "ship by Monday; everything else yields" };
		writeFileSync(where.file, JSON.stringify(next));
		utimesSync(where.file, tick, tick);
		expect(read(), "the new top's words").toContain("ship by Monday");
	});

	// 85PKB2 on #1404: a whole file that names no quest takes the top
	// down; only one that doesn't parse is plausibly half written.
	it("takes the top down when a whole file names no quest", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		const read = reader(where, "s1");
		const before = read();
		writeFileSync(where.file, JSON.stringify({ ...TOP, quests: [] }));
		expect([before === null, read()], "said, then nothing").toEqual([
			false,
			null,
		]);
	});

	it("keeps only the newest top's reads", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		const read = reader(where, "s1");
		read();
		const next = { ...TOP, at: "2026-11-15T12:00:00.000Z" };
		writeFileSync(where.file, JSON.stringify(next));
		read();
		expect(
			[
				existsSync(join(where.reads, "2026-11-14T14-12-00-000Z")),
				readsOf(where.reads, next.at),
			],
			"the old top's folder gone, the new one read once",
		).toEqual([false, 1]);
	});

	it("counts each session once as it reads, for the receipt", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		reader(where, "s1")();
		reader(where, "s1")();
		reader(where, "s2")();
		expect(readsOf(where.reads, TOP.at), "two sessions read it").toBe(2);
	});

	// The fence keeps the top's folder from a fenced command. Reads left
	// in a folder one could write had pi, in no fence, take away and
	// lay files wherever a link there led.
	it("leaves its reads within the top's own folder", () => {
		const top = dirname(onTopFile({}, "/home/someone"));

		expect(relative(top, onTopReads({}, "/home/someone"))).toBe("reads");
	});

	// A link laid at the folder's name before any fence kept it leads
	// where a fenced command still writes.
	it("says no top through a link laid at its folder's name, and leaves no read there", () => {
		const root = mkdtempSync(join(tmpdir(), "on-top-"));
		const led = join(root, "led");
		mkdirSync(led);
		writeFileSync(join(led, "top.json"), JSON.stringify(TOP));
		symlinkSync(led, join(root, "top"));
		const where = {
			file: join(root, "top", "top.json"),
			reads: join(root, "top", "reads"),
		};

		expect(reader(where, "s1")(), "nothing said").toBeNull();
		expect(readdirSync(led), "nothing left where it leads").toEqual([
			"top.json",
		]);
	});

	// A pi a fenced command starts can't write the folder the fence
	// keeps: it is told the top all the same.
	it("is still said where its older reads can't be taken away", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		reader(where, "s1")();
		const next = { ...TOP, at: "2026-11-15T12:00:00.000Z" };
		writeFileSync(where.file, JSON.stringify(next));
		chmodSync(where.reads, 0o555);

		try {
			expect(reader(where, "s2")(), "the new top's words").toContain(
				"Ferry v3",
			);
		} finally {
			chmodSync(where.reads, 0o755);
		}
	});

	it("starts the count again for a new top", () => {
		const where = folder();
		writeFileSync(where.file, JSON.stringify(TOP));
		reader(where, "s1")();
		const next = { ...TOP, at: "2026-11-15T12:00:00.000Z" };
		writeFileSync(where.file, JSON.stringify(next));
		expect(readsOf(where.reads, next.at), "nobody has read the new one").toBe(
			0,
		);
	});
});
