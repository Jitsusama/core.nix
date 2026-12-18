/**
 * What a machine writes down of its own carry of a session
 * (harness/lib/internal/carry/left-by.ts): each tree as the carry
 * named it and the sum of each tree's patch, in the machine's state.
 *
 * A tree a session gave back is let go by this word alone, since the
 * done file and the patches in the handover are a fenced command's
 * to write. So the cases here keep that a word which is not whole is
 * no word, that each carry's is written over the one before, and
 * that a carry which can't say all it took says nothing.
 */

import { createHash } from "node:crypto";
import { chmodSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	leftBy,
	leftNoted,
	leftOf,
	MOST_LEFT,
	noteLeft,
} from "../../../../lib/internal/carry/left-by.ts";
import { folder, lies, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "s-1";
const HYPHA = "QEST-20261218-A";
const CARRY = "2026-12-18T09:00:00.000Z";

/** A tree as a done file names one, with the patch `patch` where one is named. */
const tree = (name: string, patch?: string) => ({
	path: `~/trees/${name}`,
	origin: "git@example.com:o/app.git",
	branch: name,
	head: "a".repeat(40),
	needs: [],
	...(patch === undefined ? {} : { patch }),
});

const sumOf = (text: string) => createHash("sha256").update(text).digest("hex");

/** A word of two trees, the second with a patch. */
const WORD = {
	carry: CARRY,
	quest: HYPHA,
	trees: [
		{ tree: tree("one") },
		{ tree: tree("two", "two.patch"), changes: sumOf("a change\n") },
	],
};

describe("what a carry says it took", () => {
	it("is each tree as it named it, with the sum of its patch as staged where it has one", async () => {
		const staged = folder(made, "staged");
		writeFileSync(join(staged, "two.patch"), "a change\n");

		const left = await leftOf([tree("one"), tree("two", "two.patch")], staged);

		expect(left).toEqual(WORD.trees);
	});

	it("is nothing where one tree's patch can't be read, so a carry says all it took or none", async () => {
		const staged = folder(made, "staged");

		const left = await leftOf([tree("one"), tree("two", "two.patch")], staged);

		expect(left).toBeUndefined();
	});
});

describe("a machine's word of its last carry of a session", () => {
	it("is read back as written, each carry's over the one before", () => {
		const dir = folder(made, "left");
		noteLeft(SESSION, { ...WORD, carry: "2026-12-18T08:00:00.000Z" }, dir);

		noteLeft(SESSION, WORD, dir);

		expect(leftBy(SESSION, dir)).toEqual(WORD);
		expect(leftBy("s-2", dir), "another session's").toBeUndefined();
	});

	it("is taken away by a carry that has nothing to say, or took more trees than a file names", () => {
		const dir = folder(made, "left");
		const many = Array.from({ length: MOST_LEFT + 1 }, (_, at) => ({
			tree: tree(`t-${at}`),
		}));
		for (const said of [undefined, { ...WORD, trees: many }]) {
			noteLeft(SESSION, WORD, dir);

			noteLeft(SESSION, said, dir);

			expect(leftBy(SESSION, dir)).toBeUndefined();
			expect(lies(join(dir, `${SESSION}.json`)), "its file").toBe("gone");
		}
	});

	it("is no word where it is not whole: no carry, no hypha, a tree no carry writes, or a patch with no sum", () => {
		const dir = folder(made, "left");
		const [one, two] = WORD.trees;
		const broken = [
			"{",
			"[]",
			JSON.stringify({ ...WORD, carry: 7 }),
			JSON.stringify({ ...WORD, quest: undefined }),
			JSON.stringify({ ...WORD, trees: "none" }),
			JSON.stringify({ ...WORD, trees: [one, { tree: { path: "~/x" } }] }),
			JSON.stringify({ ...WORD, trees: [one, { tree: two?.tree }] }),
			JSON.stringify({ ...WORD, trees: [one, { ...two, changes: "abc" }] }),
			JSON.stringify({ ...WORD, trees: [{ ...one, changes: sumOf("x") }] }),
		];
		for (const text of broken) {
			writeFileSync(join(dir, `${SESSION}.json`), text);

			expect(leftBy(SESSION, dir), text).toBeUndefined();
		}
	});

	it("is none for a session whose id names no file", () => {
		const dir = folder(made, "left");

		noteLeft("../s-1", WORD, dir);

		expect(leftBy("../s-1", dir)).toBeUndefined();
		expect(readdirSync(join(dir, "..")).includes("s-1.json")).toBe(false);
	});
});

describe("a carry writing down what it took as it goes", () => {
	it("writes its carry by its done file's time, for the hypha it was carried for", () => {
		const dir = folder(made, "left");

		leftNoted(SESSION, HYPHA, CARRY, WORD.trees, dir);

		expect(leftBy(SESSION, dir)).toEqual(WORD);
	});

	it("takes away the word before it where it says no time or couldn't say what it took", () => {
		const dir = folder(made, "left");
		for (const [at, trees] of [
			[undefined, WORD.trees],
			[CARRY, undefined],
		] as const) {
			noteLeft(SESSION, WORD, dir);

			leftNoted(SESSION, HYPHA, at, trees, dir);

			expect(leftBy(SESSION, dir), String(at)).toBeUndefined();
		}
	});

	it("writes nothing for a hypha's own carry, whose trees no session gives back", () => {
		const dir = folder(made, "left");

		leftNoted(HYPHA, HYPHA, CARRY, WORD.trees, dir);

		expect(readdirSync(dir)).toEqual([]);
	});

	it.skipIf(process.getuid?.() === 0)(
		"goes on where the state can't be written, and leaves no word",
		() => {
			const dir = join(folder(made, "state"), "left");
			mkdirSync(dir);
			chmodSync(dir, 0o500);

			expect(() =>
				leftNoted(SESSION, HYPHA, CARRY, WORD.trees, dir),
			).not.toThrow();

			chmodSync(dir, 0o700);
			expect(leftBy(SESSION, dir)).toBeUndefined();
		},
	);
});
