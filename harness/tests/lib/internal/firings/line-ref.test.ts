/**
 * The name a line the person typed goes by where no word of it lies
 * beside: a sum keyed under a secret the machine keeps, which a copy
 * of the count or of a log's entry can't be tried against.
 */

import { createHash } from "node:crypto";
import {
	chmodSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	lineRef,
	lineRefKey,
	lineRefKeyFile,
	spareLineRefKey,
} from "../../../../lib/internal/firings/line-ref.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";

const WORDS = "fit the pin";
const KEY = Buffer.alloc(32, 7);

describe("a typed line's name in the machine's count", () => {
	it("is the same for the same words under one key, and is not their plain sum", () => {
		const plain = createHash("sha256").update(WORDS, "utf8").digest("hex");

		expect(lineRef(KEY, WORDS)).toBe(lineRef(KEY, WORDS));
		expect(lineRef(KEY, WORDS)).toMatch(/^[0-9a-f]{64}$/);
		expect(lineRef(KEY, WORDS)).not.toBe(plain);
	});

	it("differs under another key, so one machine's names tell another nothing", () => {
		expect(lineRef(Buffer.alloc(32, 8), WORDS)).not.toBe(lineRef(KEY, WORDS));
	});

	it("differs for words that differ by their case or a space", () => {
		expect(lineRef(KEY, "Fit the pin")).not.toBe(lineRef(KEY, WORDS));
		expect(lineRef(KEY, `${WORDS} `)).not.toBe(lineRef(KEY, WORDS));
	});
});

describe("the machine's key for those names", () => {
	const folder = scratchFolder("line-ref-");
	const spare = Buffer.alloc(32, 9);

	it("is made once, for its account alone, in a folder made for it", async () => {
		const state = join(folder(), "line-needs");

		const key = await lineRefKey(state, spare);

		expect(key).toHaveLength(32);
		expect(key.equals(spare), "the spare stood in for a key").toBe(false);
		const file = lineRefKeyFile(state);
		expect(statSync(file).mode & 0o777).toBe(0o600);
		expect(readFileSync(file, "utf8")).toBe(`${key.toString("hex")}\n`);
		expect(readdirSync(state)).toEqual(["line-ref.key"]);
	});

	it("is read back the same by every session after the one that made it", async () => {
		const first = await lineRefKey(folder(), spare);

		const again = await lineRefKey(folder(), Buffer.alloc(32, 1));

		expect(again.equals(first), "a second key was made").toBe(true);
	});

	it("is one key where many sessions ask for it at once", async () => {
		const keys = await Promise.all(
			Array.from({ length: 8 }, () => lineRefKey(folder(), spare)),
		);

		const made = new Set(keys.map((key) => key.toString("hex")));
		expect(made.size).toBe(1);
		expect(made.has(spare.toString("hex")), "the spare was used").toBe(false);
		expect(readdirSync(folder())).toEqual(["line-ref.key"]);
	});

	it("is the session's spare where the file holds no key, which is left as it is", async () => {
		writeFileSync(lineRefKeyFile(folder()), "not a key\n");

		const key = await lineRefKey(folder(), spare);

		expect(key.equals(spare), "something else was used").toBe(true);
		expect(readFileSync(lineRefKeyFile(folder()), "utf8")).toBe("not a key\n");
	});

	it("is the session's spare where its folder can't be written", async () => {
		const shut = join(folder(), "shut");
		mkdirSync(shut);
		chmodSync(shut, 0o500);

		const key = await lineRefKey(join(shut, "state"), spare);

		expect(key.equals(spare), "something else was used").toBe(true);
	});

	it("has a spare of its own length that no two sessions share", () => {
		expect(spareLineRefKey()).toHaveLength(32);
		expect(
			spareLineRefKey().equals(spareLineRefKey()),
			"two spares are one",
		).toBe(false);
	});
});
