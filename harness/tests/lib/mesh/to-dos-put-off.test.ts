/**
 * The person's put-off of a to-do, kept at the desk it was given at:
 * it stands on the saying it was given on however old it grows, and
 * on no other saying.
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { SaidToDo } from "../../../lib/mesh/presence-to-dos.ts";
import {
	keepPutOff,
	wordStands,
	wordsKept,
} from "../../../lib/mesh/to-dos-put-off.ts";
import { saidToDo as toDo } from "./support/said-to-do.ts";

let dir: string;
let file: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "to-dos-put-off-"));
	file = join(dir, "to-dos", "words.json");
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

const KEY = "QEST-20261210-SKIFF1:sign-in";
const OTHER = "QEST-20261210-SKIFF1:other";

/** Whether the file's word stands on `said` under `key`, in a word. */
function stands(said: SaidToDo, key = KEY): "stands" | "stands not" {
	const words = wordsKept(file);
	if (words === undefined) throw new Error("the file couldn't be read");
	return wordStands(words, key, said) ? "stands" : "stands not";
}

describe("the person's put-off of a to-do, kept here", () => {
	it("keeps no word where no file stands yet", () => {
		expect(wordsKept(file)?.size).toBe(0);
		expect(stands(toDo())).toBe("stands not");
	});

	it("stands on the saying it was given on, however long ago", () => {
		keepPutOff(file, KEY, toDo(), new Date("2020-01-01T00:00:00Z"));

		expect(stands(toDo())).toBe("stands");
		expect(wordsKept(file)?.get(KEY)?.at).toBe("2020-01-01T00:00:00.000Z");
	});

	it("stands as its session counts another saying", () => {
		keepPutOff(file, KEY, toDo());

		expect(stands(toDo({ said: 9 }))).toBe("stands");
	});

	it("stands no longer on one put off for later that turns ready", () => {
		keepPutOff(file, KEY, toDo({ ready: false }));

		expect(stands(toDo({ ready: false }))).toBe("stands");
		expect(stands(toDo({ ready: true }))).toBe("stands not");
	});

	it("stands no longer on one raised anew or said in other words", () => {
		keepPutOff(file, KEY, toDo());

		const anew = toDo({ raisedAt: "2026-12-16T09:00:00.000Z" });
		const reworded = toDo({ title: "Sign in to the other registry" });
		expect(stands(anew)).toBe("stands not");
		expect(stands(reworded)).toBe("stands not");
		expect(stands(toDo(), OTHER)).toBe("stands not");
	});

	it("keeps each key's word beside the others, and none of a to-do's words", () => {
		keepPutOff(file, KEY, toDo());
		keepPutOff(file, OTHER, toDo());

		expect([...(wordsKept(file)?.keys() ?? [])]).toEqual([KEY, OTHER]);
		const text = readFileSync(file, "utf8");
		expect(text).not.toContain("registry");
		expect(text).not.toContain("Only the person");
	});

	it("answers nothing known of a file it can't read, and writes none over it", () => {
		keepPutOff(file, KEY, toDo());
		writeFileSync(file, "{ torn");

		expect(wordsKept(file)).toBeUndefined();
		expect(() => keepPutOff(file, KEY, toDo())).toThrow("couldn't be read");
		expect(readFileSync(file, "utf8")).toBe("{ torn");
	});
});
