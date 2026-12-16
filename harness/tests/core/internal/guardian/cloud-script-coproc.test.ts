import { describe, expect, it } from "vitest";
import { scriptsRun } from "../../../../lib/core/internal/guardian/cloud-script-steps.ts";
import { judgeWithScripts } from "../../../../lib/core/internal/guardian/cloud-scripts.ts";
import type { CloudJudgement } from "../../../../lib/core/internal/guardian/production-cloud-gate.ts";

// The row of 16 December: `coproc python3 gen.py` said nothing where
// `python3 gen.py` said one grave call. The steps reading knew no
// `coproc`, so it took that word for the command's program and read no
// file run behind it. Bash runs what follows it, in two shapes (each
// measured on bash 5.3): `coproc PROGRAM ARGS`, where the next word is
// the program, and `coproc NAME COMPOUND`, where it is a name only
// because an unquoted word that opens a compound command follows it.

// A made-up production project, as the person's settings would name one.
const PROD: CloudJudgement = {
	projects: [{ id: "acme-prod", number: "111122223333" }],
};

const DELETE = "gcloud projects delete acme-prod";

/** Every path holds one line that deletes in production. */
const judge = (command: string) =>
	judgeWithScripts(command, PROD, () => `${DELETE}\n`);

/** The files a command runs: the program each is handed to, and its path. */
const runs = (command: string) =>
	scriptsRun(command).map((run) => [run.by ?? "", run.path, ...run.args]);

describe("a file run behind coproc", () => {
	it("is found grave as it is with no coproc before it", () => {
		const plain = judge("python3 gen.py");
		expect(plain?.grave).toHaveLength(1);
		expect(judge("coproc python3 gen.py")?.grave).toEqual(plain?.grave);
	});

	it.each([
		["coproc python3 gen.py", "a program after coproc"],
		["coproc python3 gen.py; sh <&p", "and a shell fed by it after"],
		["coproc gen { python3 gen.py; }", "a named coproc's group"],
		["coproc { python3 gen.py; }", "a group with no name"],
		["coproc bash gen.py", "a shell's script"],
		["coproc ./gen.py", "a file run by its path"],
		["coproc sudo -u deploy python3 gen.py", "past a wrapper"],
		["coproc TZ=UTC python3 gen.py", "past a value set for it"],
		["if coproc python3 gen.py; then :; fi", "past a keyword before it"],
		["coproc gen if python3 gen.py; then :; fi", "a named if's test"],
		["coproc gen while python3 gen.py; do :; done", "a named while's"],
		["coproc gen until python3 gen.py; do :; done", "a named until's"],
		["coproc gen { if python3 gen.py; then :; fi; }", "a keyword in a group"],
	])("is read: `%s`, %s", (command) => {
		const found = judge(command);
		expect(found?.grave).toHaveLength(1);
		expect(found?.graveIn).toHaveLength(1);
	});

	// These were read before, since the reader parts a command at a
	// bracket and at a line's end, and are to stay so.
	it.each([
		["coproc gen ( python3 gen.py )", "a named coproc's brackets"],
		["coproc ( python3 gen.py )", "brackets with no name"],
		["coproc gen\n{ python3 gen.py; }", "a group on the line below"],
		["coproc gen {\npython3 gen.py\n}", "a group's lines"],
		["coproc gen for x in 1; do python3 gen.py; done", "a named for"],
		["coproc gen case x in x) python3 gen.py;; esac", "a named case"],
	])("is read still: `%s`, %s", (command) => {
		expect(judge(command)?.graveIn).toEqual(["gen.py"]);
	});
});

describe("the word after coproc", () => {
	// A name bash takes is one a shell, a wrapper or a path could be
	// spelled as, and none of them runs: the compound command does.
	it.each([
		["coproc sh { python3 gen.py; }", "a shell's name before a group"],
		["coproc sudo { python3 gen.py; }", "a wrapper's before a group"],
		["coproc sh ( python3 gen.py )", "a shell's before brackets"],
		["coproc sh if python3 gen.py; then :; fi", "before an if"],
		["coproc sh while python3 gen.py; do :; done", "before a while"],
		["coproc sh until python3 gen.py; do :; done", "before an until"],
		["coproc sh for x in 1; do python3 gen.py; done", "before a for"],
		["coproc sh case x in x) python3 gen.py;; esac", "before a case"],
		["coproc sh select x in 1; do python3 gen.py; done", "before a select"],
		["coproc ./name.sh { python3 gen.py; }", "a path, which bash refuses"],
	])("is a name, never a program to read: `%s`, %s", (command) => {
		expect(runs(command)).toEqual([["python3", "gen.py"]]);
	});

	it("is a name that runs nothing before a test alone", () => {
		expect(runs("coproc sh [[ -f gen.py ]]")).toEqual([]);
	});

	// No compound command follows, so bash runs the word as a program
	// and hands it the rest, a quoted or joined brace among them.
	it.each([
		["coproc ./run.sh python3 gen.py", ["python3", "gen.py"]],
		['coproc ./run.sh "{" python3 gen.py', ["{", "python3", "gen.py"]],
		["coproc ./run.sh \\{ python3 gen.py", ["{", "python3", "gen.py"]],
		["coproc ./run.sh {python3 gen.py; }", ["{python3", "gen.py"]],
		['coproc ./run.sh "if" python3 gen.py', ["if", "python3", "gen.py"]],
		["coproc ./run.sh", []],
	])("is the program, read with its words: `%s`", (command, args) => {
		expect(runs(command)).toEqual([["", "./run.sh", ...args]]);
	});

	it("is the program where its file is the next word", () => {
		expect(runs("coproc sh gen.sh { x; }")).toEqual([
			["sh", "gen.sh", "{", "x"],
		]);
		expect(runs("coproc python3 gen.py --all")).toEqual([
			["python3", "gen.py", "--all"],
		]);
	});

	it("is a word of its own where coproc is no command's first", () => {
		// Bash runs a program named `coproc` here, which is none to read.
		expect(runs("echo coproc python3 gen.py")).toEqual([]);
	});
});
