/**
 * The line a session's kept file holds beside its wants: a closing
 * line left to a go a gate asked, which is no want and is listed
 * nowhere, kept so a start after its host ended can say it.
 */

import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type KeptWant,
	readHeld,
	readKept,
	readTaken,
	writeHeld,
	writeKept,
} from "../../../../lib/internal/session/kept-wants.ts";

const SESSION = "held-line";
const LINE = { said: "say which machine to keep", asked: "Two are left." };
const QUESTION: KeptWant = {
	kind: "question",
	said: "approve the write",
	since: "2026-12-17T17:26:00.075Z",
};
const TAKEN = {
	said: "an earlier ask",
	since: "2026-12-17T16:00:00.000Z",
	at: "2026-12-17T17:00:00.000Z",
};

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "held-line-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

describe("a line held in a session's kept file", () => {
	it("is read back as it was held, and is none of the wants", () => {
		writeHeld(SESSION, LINE, dir);
		expect(readHeld(SESSION, dir)).toEqual(LINE);
		expect(readKept(SESSION, dir)).toEqual([]);
	});

	it("stays as wants are written again, and leaves them as they were", () => {
		writeKept(SESSION, [QUESTION], dir, TAKEN);
		writeHeld(SESSION, LINE, dir);
		writeKept(SESSION, [QUESTION], dir, TAKEN);
		expect(readHeld(SESSION, dir)).toEqual(LINE);
		expect(readKept(SESSION, dir)).toEqual([QUESTION]);
		expect(readTaken(SESSION, dir)).toEqual(TAKEN);
	});

	it("is gone once held no more, with the wants kept", () => {
		writeKept(SESSION, [QUESTION], dir);
		writeHeld(SESSION, LINE, dir);
		writeHeld(SESSION, undefined, dir);
		expect(readHeld(SESSION, dir)).toBeUndefined();
		expect(readKept(SESSION, dir)).toEqual([QUESTION]);
	});

	it("writes no file to say that nothing is held", () => {
		writeHeld(SESSION, undefined, dir);
		expect(
			existsSync(join(dir, `${SESSION}.json`)),
			"a session that kept nothing has no file, which a carry reads so",
		).toBe(false);
	});

	it("leaves a file it can't read as it is", () => {
		const file = join(dir, `${SESSION}.json`);
		writeFileSync(file, "{cut short");
		writeHeld(SESSION, LINE, dir);
		expect(readHeld(SESSION, dir)).toBeUndefined();
	});

	it("keeps no credential a reply named", () => {
		const secret = `ghp_${"a1B2".repeat(9)}`;
		writeHeld(SESSION, { said: `use ${secret} for it` }, dir);
		expect(readHeld(SESSION, dir)?.said).not.toContain(secret);
	});
});
