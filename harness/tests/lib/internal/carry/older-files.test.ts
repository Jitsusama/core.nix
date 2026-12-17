/**
 * When a session began, as its id and the logs it was rolled over
 * from say, and what a session is told of the files never added that
 * stayed for their age.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	byAge,
	olderSaid,
	sessionBegan,
} from "../../../../lib/internal/carry/older-files.ts";
import { uuidv7 } from "../../../../lib/internal/session/uuidv7.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const FIRST = Date.UTC(2026, 10, 1);
const LATER = FIRST + 3_600_000;
const LAST = LATER + 3_600_000;

/** A log in `dir` whose header names the session `id` and, where given, the log it was rolled over from. */
function log(dir: string, id: string, parentSession?: string): string {
	const file = join(dir, `${id}.jsonl`);
	writeFileSync(
		file,
		`${JSON.stringify({ type: "session", id, cwd: dir, parentSession })}\n`,
	);
	return file;
}

describe("when a session began", () => {
	it("is the moment its id was made, where it has no log to read", () => {
		expect(sessionBegan(uuidv7(LATER), undefined)).toBe(LATER);
	});

	it("is the moment the first of the logs it was rolled over from was made", () => {
		const dir = folder(made, "logs");
		const first = log(dir, uuidv7(FIRST));
		const second = log(dir, uuidv7(LATER), first);
		const last = uuidv7(LAST);

		expect(sessionBegan(last, log(dir, last, second))).toBe(FIRST);
	});

	it("is the earliest it can read, where a parent's log isn't on this machine", () => {
		const dir = folder(made, "logs");
		const second = log(dir, uuidv7(LATER), join(dir, "gone.jsonl"));
		const last = uuidv7(LAST);

		expect(sessionBegan(last, log(dir, last, second))).toBe(LATER);
	});

	it("ends where two logs name each other", () => {
		const dir = folder(made, "logs");
		const one = uuidv7(LATER);
		const other = uuidv7(LAST);
		log(dir, one, join(dir, `${other}.jsonl`));

		expect(
			sessionBegan(other, log(dir, other, join(dir, `${one}.jsonl`))),
		).toBe(LATER);
	});

	it("is unknown where no id is one pi makes", () => {
		const dir = folder(made, "logs");

		expect(sessionBegan("s-1", undefined), "no log").toBe("unknown");
		expect(sessionBegan("s-1", log(dir, "named-by-hand")), "a log").toBe(
			"unknown",
		);
		expect(
			sessionBegan("01a19111-fff0-40a1-9301-f505d5634bf6", undefined),
			"an id of another make, which holds no time",
		).toBe("unknown");
	});
});

describe("a file never added, by its age", () => {
	it("goes where it is gone since it was listed, and adds nothing", () => {
		const dir = folder(made, "tree");

		expect(byAge(dir, ["gone.txt"], Date.now())).toEqual({
			going: ["gone.txt"],
			older: [],
		});
	});
});

describe("what a session is told of the files that stayed for their age", () => {
	it("says nothing where none stayed", () => {
		expect(olderSaid(undefined)).toBe("");
		expect(olderSaid({ count: 0, names: [], since: FIRST })).toBe("");
	});

	it("says that none went where nothing says when the session began", () => {
		expect(
			olderSaid({ count: 2, names: ["a.txt", "b.txt"], since: "unknown" }),
		).toBe(
			" None of its 2 files never added went, since nothing says when this session began: a.txt, b.txt. Ask for one where it is needed.",
		);
	});

	it("shows a name's breaks as codes and cuts a long one, so no name starts a line of its own", () => {
		const said = olderSaid({
			count: 2,
			names: ["a\nb.txt", "x".repeat(300)],
			since: FIRST,
		});

		expect(said).not.toContain("\n");
		expect(said).toContain(`${"x".repeat(120)}…`);
	});
});
