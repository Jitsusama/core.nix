/**
 * `pi-carry begins` as a room's launcher asks it, answered by a hand
 * that never loads the program: what it says and how it ends for the
 * launcher's own ask, and that any other ask is left to the program.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { beginsAskedAlone } from "../../../../lib/internal/carry/begins-hand.ts";
import { sessionFolderOf } from "../../../../lib/internal/quest/reopening/session-folder.ts";

const SESSION = "01a28a1d-a31d-703f-aca5-f8021fbc1f9d";

let root: string;
let sessions: string;
let tree: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "begins-hand-")));
	sessions = join(root, "sessions");
	tree = join(root, "trees", "a-tree");
	mkdirSync(sessions);
	mkdirSync(tree, { recursive: true });
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A record of the session, saying it runs in the tree, laid in `lies`. */
function lay(lies: string): void {
	mkdirSync(lies, { recursive: true });
	writeFileSync(
		join(lies, `${SESSION}.jsonl`),
		`${JSON.stringify({ type: "session", id: SESSION, cwd: tree })}\n`,
	);
}

/** Thrown in the process's exit's place, so nothing runs past an end. */
class Ended extends Error {}

/**
 * What the hand said and each code it ended with, asked `words` after
 * `begins`: an end stops it there, as the process's exit does.
 */
function asked(words: readonly string[]) {
	const said: string[] = [];
	const ended: number[] = [];
	try {
		beginsAskedAlone(words, {
			sessions,
			say: (line) => said.push(line),
			ends: (code) => {
				ended.push(code);
				throw new Ended();
			},
		});
	} catch (error) {
		if (!(error instanceof Ended)) throw error;
	}
	return { said, ended };
}

describe("pi-carry begins, asked as a launcher asks it", () => {
	it("prints the folder a carried session's record names, alone on a line, and ends well", () => {
		lay(sessionFolderOf(sessions, tree));

		expect(asked(["--session", SESSION])).toEqual({
			said: [`${tree}\n`],
			ended: [0],
		});
	});

	it("prints nothing, and ends well, where a plain start reads the record", () => {
		lay(sessions);

		expect(asked(["--session", SESSION])).toEqual({ said: [], ended: [0] });
	});

	it("prints nothing, and ends well, where no record of it lies anywhere", () => {
		expect(asked(["--session", SESSION])).toEqual({ said: [], ended: [0] });
	});

	it("says why on a failed line, and ends as with no beginning, where two records lie beneath", () => {
		lay(sessionFolderOf(sessions, tree));
		lay(join(sessions, "--another--"));

		const { said, ended } = asked(["--session", SESSION]);

		expect(ended).toEqual([65]);
		expect(said.map((line) => JSON.parse(line))).toEqual([
			{
				kind: "failed",
				why: `No start made again is led to ${SESSION}: 2 records of it lie beneath pi's sessions folder, and a start is led to one alone.`,
			},
		]);
		expect(said[0]).toMatch(/\n$/);
	});

	it.each([
		["no word", []],
		["no session's id", ["--session"]],
		["a session by no name", ["--session", "../a/record.jsonl"]],
		["an id that opens with a dash", ["--session", "--help"]],
		["a hypha before it", ["QEST-20261107-CARRY6", "--session", SESSION]],
		["a machine after it", ["--session", SESSION, "--from", "kestrel"]],
		["its id joined to the flag", [`--session=${SESSION}`]],
		["a call for help", ["--help"]],
	])(
		"leaves an ask with %s to the program, saying and ending nothing",
		(_what, words) => {
			lay(sessionFolderOf(sessions, tree));

			expect(asked(words)).toEqual({ said: [], ended: [] });
		},
	);
});
