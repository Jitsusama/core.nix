/**
 * The void's record as its program writes it: a line is written down
 * before anything is done with it, under a key no other line shares,
 * and what happens to it after is appended, never rewritten.
 */

import { readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	eventsOf,
	keep,
	placed,
	timeOf,
	writeDown,
	writeReply,
} from "../../../../lib/internal/void-line/record.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";

/** The void's folder, made afresh for each test and removed after it. */
const folder = scratchFolder("void-record-");
let dir = "";

/** 14:05 on 16 December 2026, on this machine's own clock. */
const AT = new Date(2026, 11, 16, 14, 5, 30).getTime();
const DAY = "2026-12-16";

beforeEach(() => {
	dir = folder();
});

const dayFile = (): string => readFileSync(join(dir, `${DAY}.md`), "utf8");

describe("writing a line down", () => {
	it("keeps it in the day's file under its day and minute, not yet placed", () => {
		const kept = writeDown(dir, { at: AT, words: "weather has no drawer" });

		expect(kept).toEqual({ key: `${DAY} 14:05`, time: "14:05" });
		expect(dayFile()).toBe("- 14:05 weather has no drawer → ?\n");
	});

	it("notes what he said it over, after his words", () => {
		writeDown(dir, {
			at: AT,
			words: "make this sparser",
			beside: "Mark Edges Sparsely",
		});

		expect(dayFile()).toBe(
			"- 14:05 make this sparser [+ Mark Edges Sparsely] → ?\n",
		);
	});

	it("keeps a line of several lines as one", () => {
		writeDown(dir, { at: AT, words: "first\n\n  second\nthird" });

		expect(dayFile()).toBe("- 14:05 first second third → ?\n");
	});

	it("gives a second line said in a minute the next free one", () => {
		writeDown(dir, { at: AT, words: "one" });
		const second = writeDown(dir, { at: AT, words: "two" });
		const third = writeDown(dir, { at: AT, words: "three" });

		expect(second.key).toBe(`${DAY} 14:06`);
		expect(third.key).toBe(`${DAY} 14:07`);
	});

	it("keeps the folder and the file from other accounts", () => {
		const fresh = join(dir, "void");
		writeDown(fresh, { at: AT, words: "his words" });

		expect(statSync(fresh).mode & 0o777).toBe(0o700);
		expect(statSync(join(fresh, `${DAY}.md`)).mode & 0o777).toBe(0o600);
	});
});

describe("saying where a line went", () => {
	it("replaces the line's question mark with its place", () => {
		writeDown(dir, { at: AT, words: "one" });
		const second = writeDown(dir, { at: AT, words: "two" });

		placed(dir, second.key, "K3STRL, Tides [0a1b2c3d]");

		expect(dayFile()).toBe(
			"- 14:05 one → ?\n- 14:06 two → K3STRL, Tides [0a1b2c3d]\n",
		);
	});

	it("leaves a line already placed as it is", () => {
		const kept = writeDown(dir, { at: AT, words: "one" });
		placed(dir, kept.key, "K3STRL");

		placed(dir, kept.key, "0SPREY");

		expect(dayFile()).toBe("- 14:05 one → K3STRL\n");
	});

	it("does nothing for a day with no file", () => {
		expect(() => placed(dir, "2026-12-01 09:00", "K3STRL")).not.toThrow();
	});
});

describe("writing a reply down", () => {
	it("keeps it under the day's lines, saying its thread and who it goes to", () => {
		writeDown(dir, { at: AT, words: "one" });

		writeReply(dir, {
			at: AT + 120_000,
			words: "yes, and\nthe other too",
			thread: `${DAY} 14:05`,
			to: "K3STRL",
		});

		expect(dayFile()).toBe(
			`- 14:05 one → ?\n  - 14:07 ↳ yes, and the other too (in the thread of ${DAY} 14:05) → K3STRL\n`,
		);
	});
});

describe("what happened to a line", () => {
	it("is appended an event a line and read back by the line's key", () => {
		keep(dir, {
			line: `${DAY} 14:05`,
			event: "routed",
			at: "14:05",
			owner: "K3STRL",
		});
		keep(dir, {
			line: `${DAY} 14:06`,
			event: "unstarted",
			at: "14:06",
			why: "no room",
		});
		keep(dir, { line: `${DAY} 14:05`, event: "undone", at: "14:09" });

		expect(eventsOf(dir, `${DAY} 14:05`)).toEqual([
			{ line: `${DAY} 14:05`, event: "routed", at: "14:05", owner: "K3STRL" },
			{ line: `${DAY} 14:05`, event: "undone", at: "14:09" },
		]);
	});

	it("reads what a session wrote beside it, and passes by what is no event", () => {
		writeFileSync(
			join(dir, "answers.jsonl"),
			[
				`{"line":"${DAY} 14:05","event":"taken","msg":"aa11bb22"}`,
				`{"line":"${DAY} 14:05","event":`,
				"[]",
				"",
			].join("\n"),
		);

		expect(eventsOf(dir, `${DAY} 14:05`)).toEqual([
			{ line: `${DAY} 14:05`, event: "taken", msg: "aa11bb22" },
		]);
	});

	it("has none where nothing was kept", () => {
		expect(eventsOf(dir, `${DAY} 14:05`)).toEqual([]);
	});
});

describe("a time as the record says one", () => {
	it("is the hour and minute, two digits each", () => {
		expect(timeOf(new Date(2026, 11, 16, 4, 7))).toBe("04:07");
	});
});
