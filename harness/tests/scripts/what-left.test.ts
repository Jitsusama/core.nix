/**
 * The day's count of what each node's judge let leave its machine,
 * read from the lines the node keeps: by realm, road and answer, and
 * never a session's id or a word it wrote.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { notHeld, wordsOf } from "../../scripts/counts-shared.ts";
import {
	answersOf,
	formatLeft,
	LEFT_COUNT,
	leftCounted,
	leftOfDay,
	leftOn,
	nodesUnder,
} from "../../scripts/what-left.ts";

const DAY = "2026-12-16";

/** A line of a day's file, as a node keeps one. */
function kept(road: string, answer: string, session = "s-harbour"): string {
	return JSON.stringify({
		at: `${DAY}T14:47:49Z`,
		road,
		session,
		answer,
	});
}

const states: string[] = [];
/** A state folder of mycelium's, made for one case. */
function state(): string {
	const made = mkdtempSync(join(tmpdir(), "what-left-"));
	states.push(made);
	return made;
}
afterEach(() => {
	for (const made of states.splice(0)) {
		rmSync(made, { recursive: true, force: true });
	}
});

/** Keeps `lines` as the day's file of the node whose state is `folder`. */
function keeps(folder: string, lines: readonly string[], day = DAY): void {
	mkdirSync(join(folder, "leaves"), { recursive: true });
	writeFileSync(
		join(folder, "leaves", `${day}.jsonl`),
		`${lines.join("\n")}\n`,
	);
}

describe("answersOf", () => {
	it("counts each answer under its road and reads nothing else of a line", () => {
		const lines = [
			kept("entries", "may-leave"),
			kept("entries", "no-quest"),
			kept("entries", "no-quest", "s-quay"),
			kept("entries", "another-realm"),
			kept("carry", "persons-word"),
			kept("run", "not-shown"),
			kept("sense", "may-leave"),
			kept("sense", "no-quest", ""),
			JSON.stringify({
				...JSON.parse(kept("typed-line", "not-shown")),
				message: "m1",
			}),
			"",
		].join("\n");

		const { roads, unread } = answersOf(lines);

		expect(unread).toBe(0);
		expect([...roads].map(([road, by]) => [road, [...by]])).toEqual([
			[
				"entries",
				[
					["may-leave", 1],
					["no-quest", 2],
					["another-realm", 1],
				],
			],
			["carry", [["persons-word", 1]]],
			["run", [["not-shown", 1]]],
			[
				"sense",
				[
					["may-leave", 1],
					["no-quest", 1],
				],
			],
			["typed-line", [["not-shown", 1]]],
		]);
	});

	it.each([
		["a road it doesn't list", kept("a title a session wrote", "may-leave")],
		["an answer it doesn't list", kept("carry", "its quest is QEST-1")],
		["no road", JSON.stringify({ answer: "may-leave" })],
		["no record", "[1, 2]"],
		["no JSON", "the day's file is full"],
	])("counts a line of %s as unread, under no road", (_what, line) => {
		const { roads, unread } = answersOf(
			`${line}\n${kept("carry", "kept-home")}`,
		);

		expect(unread).toBe(1);
		expect([...roads.keys()]).toEqual(["carry"]);
	});
});

describe("nodesUnder", () => {
	it("finds the first realm's node by the file that names it and each other by its folder", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "work\n");
		keeps(home, [kept("entries", "may-leave")]);
		keeps(join(home, "personal"), [kept("entries", "no-quest")]);
		mkdirSync(join(home, "refused"));
		mkdirSync(join(home, "Not A Realm", "leaves"), { recursive: true });

		expect([...nodesUnder(home)]).toEqual([
			["work", join(home, "leaves")],
			["personal", join(home, "personal", "leaves")],
		]);
	});

	it("lists none where no node kept an answer, or nothing names the first realm", () => {
		const home = state();
		mkdirSync(join(home, "leaves"));

		expect(nodesUnder(home).size).toBe(0);
		expect(nodesUnder(join(home, "no-such-folder")).size).toBe(0);
	});
});

describe("formatLeft", () => {
	it("says the day's answers by realm and road, what left and what stayed", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "work");
		keeps(home, [
			kept("entries", "may-leave"),
			kept("entries", "no-quest"),
			kept("entries", "another-realm"),
			kept("carry", "not-shown"),
			kept("carry", "persons-word"),
			kept("run", "may-leave"),
			kept("sense", "may-leave"),
			kept("sense", "not-shown"),
		]);

		const said = formatLeft(leftOn(DAY, nodesUnder(home)), DAY);

		expect(said).toContain(
			`## What the Judge Let Leave This Machine, on ${DAY}\n`,
		);
		expect(said).toContain(
			"gave 8 answers here: 4 let a session or its words leave, and 4 kept them on this machine.",
		);
		expect(said).toContain(
			"| Realm | Road | Let leave | By the person's word | On no hypha | No store | Not shown work | Kept home | Of another realm |",
		);
		expect(said).toContain("| work | entries | 1 | 0 | 1 | 0 | 0 | 0 | 1 |");
		expect(said).toContain("| work | carry | 0 | 1 | 0 | 0 | 1 | 0 | 0 |");
		expect(said).toContain("| work | run | 1 | 0 | 0 | 0 | 0 | 0 | 0 |");
		expect(said).toContain("| work | sense | 1 | 0 | 0 | 0 | 1 | 0 | 0 |");
		expect(said).not.toContain("typed-line |");
	});

	it("prints no session's id and no word of a line it couldn't read", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "work");
		keeps(home, [
			kept("entries", "may-leave", "s-a-session-nobody-should-read"),
			kept("carry", "a sentence a session wrote"),
		]);

		const said = formatLeft(leftOn(DAY, nodesUnder(home)), DAY);

		expect(said).not.toContain("s-a-session-nobody-should-read");
		expect(said).not.toContain("a sentence a session wrote");
		expect(said).toContain(
			"The node of work kept 1 lines that say no road and answer read here",
		);
	});

	it("says a node that kept no line that day, and a machine with no such record", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "work");
		keeps(home, [kept("entries", "may-leave")], "2026-12-15");

		expect(formatLeft(leftOn(DAY, nodesUnder(home)), DAY)).toContain(
			"The node of work kept no line that day: its judge was asked nothing",
		);
		expect(formatLeft([], DAY)).toContain(
			"No mycelium node here keeps a record of what its judge answered.",
		);
	});
});

describe("leftCounted", () => {
	it("offers the work realm's counts in the words its list in code holds", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "work");
		keeps(home, [
			kept("entries", "may-leave"),
			kept("typed-line", "no-quest"),
			kept("typed-line", "no-quest"),
			"not a line",
		]);
		keeps(join(home, "personal"), [kept("carry", "kept-home")]);

		const { counted, section } = leftOfDay(DAY, home);

		expect(counted).toEqual({
			name: LEFT_COUNT,
			day: DAY,
			rows: [
				{ road: "entries", answer: "may-leave", count: 1 },
				{ road: "typed-line", answer: "no-quest", count: 2 },
				{ road: "unread", count: 1 },
			],
		});
		const rows = "rows" in counted ? counted.rows : [];
		expect(notHeld(rows, wordsOf(LEFT_COUNT) ?? [], new Set())).toBeUndefined();
		expect(section).toContain(
			"| personal | carry | 0 | 0 | 0 | 0 | 0 | 1 | 0 |",
		);
	});

	it("offers nothing where no work realm's node keeps the record", () => {
		const home = state();
		writeFileSync(join(home, "realm"), "personal");
		keeps(home, [kept("carry", "kept-home")]);

		expect(leftCounted(leftOn(DAY, nodesUnder(home)), DAY)).toEqual({
			name: LEFT_COUNT,
			leftOut: "no work realm's node keeps it here",
		});
	});
});
