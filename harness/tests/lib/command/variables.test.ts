/**
 * A variable a command line sets to plain words is followed, and one
 * it can't be sure of is not. Each line is put to bash too, so what is
 * read here is what the shell says, or nothing.
 */

import { execFileSync } from "node:child_process";
import { homedir } from "node:os";
import { describe, expect, it } from "vitest";
import { tokenize } from "../../../lib/command/index.ts";
import {
	staticValue,
	variablesBefore,
} from "../../../lib/command/variables.ts";

/** `inside` in a dollar's braces, as the shell reads a variable written so. */
const braced = (inside: string): string => `\${${inside}}`;

/** What stands where a line's last command would ask for `$T`. */
const ASKS = "printf '%s' \"$T\"";

/** `$T` as read from `before`, the commands a line runs ahead of the one asking. */
function read(before: string): string | undefined {
	const source = `${before}${ASKS}`;
	return variablesBefore(tokenize(source), before.length).get("T");
}

/** `$T` as bash has it once `before` has run, with none of the caller's variables. */
function bash(before: string): string {
	return execFileSync("bash", ["-c", `${before}${ASKS}`], {
		encoding: "utf8",
		env: { PATH: process.env.PATH ?? "", HOME: homedir() },
		stdio: ["ignore", "pipe", "ignore"],
	});
}

describe("a variable a line sets before a command", () => {
	it.each([
		["at the line's start", "T=/work/tree; "],
		["after a newline", "T=/work/tree\n"],
		["joined by &&", "T=/work/tree && "],
		["after other commands", "true; true && T=/work/tree && true && "],
		["on a line broken after &&", "true &&\nT=/work/tree &&\n"],
		["after a command in the background", "true & T=/work/tree; "],
		["by export", "export T=/work/tree; "],
		["in single quotes", "T='/work/my tree'; "],
		["in double quotes", 'T="/work/my tree"; '],
		["with a backslash", "T=/work/my\\$tree; "],
		["from another it set", 'A=/work; T="$A/tree"; '],
		["from another, braced", `A=/work; T=${braced("A")}/tree; `],
		["from another on the same command", "A=/work T=$A/tree; "],
		["from one with a space, unquoted", "A='/work/my tree'; T=$A; "],
		["set twice", "T=/work/one; T=/work/two; "],
		["to a pattern, which an assignment keeps", "T=/work/*; "],
		["to nothing", "T=; "],
		["with a tilde", "T=~/tree; "],
		["by export, which fills its words first", "A=/work; export A=/w T=$A/t; "],
		["before a list that ends in the background", "T=/a; true && true & "],
		["in the list the command asking ends", "T=/a && T=/b && true && "],
	])("is followed %s", (_, before) => {
		const value = read(before);

		expect(value, before).toBeDefined();
		expect(value, before).toBe(bash(before));
	});

	it.each([
		["set for one command alone", "T=/work/tree true; "],
		["set after ||", "false || T=/work/tree; "],
		["set after && and then ;", "true && T=/work/tree; "],
		["set after && with an || on the way", "true && T=/work/a && false || "],
		["set in a pipeline", "T=/work/tree | true; "],
		["piped into", "true | T=/work/tree; "],
		["set in the background", "T=/work/tree & "],
		["set by a substitution", "T=$(pwd); "],
		["set in backticks", "T=`pwd`; "],
		["set from one the line never sets", "T=$HOME/tree; "],
		["set from a default", `T=${braced("A:-/work")}; `],
		["set, then set again where it may not run", "T=/a; false && T=/b; "],
		["set in a subshell", "(T=/work/tree); "],
		["set before a subshell", "T=/work/a; (T=/work/b; true); "],
		["set in a brace group", "{ T=/work/tree; }; "],
		["set before a loop that names it", "T=/a; for T in /b; do true; done; "],
		["set before a read", "T=/a; read T <<< /b; "],
		["set before an eval", "T=/a; eval T=/b; "],
		["set before an unset", "T=/a; unset T; "],
		["set before a declare", "T=/a; declare T=/b; "],
		["set before a printf into it", "T=/a; printf -v T /b; "],
		["added to", "T=/a; T+=/b; "],
		["set before a trap", "trap 'T=/b' DEBUG; T=/a; "],
		["exported with a flag", "T=/a; export -n T=/b; "],
		["set as an array", "T=(/a /b); "],
		["set with the field separator moved", "IFS=/; T=/work/tree; "],
		["set with the home moved", "HOME=/elsewhere; T=~/tree; "],
		["set in a list that ends in the background", "T=/a && true & "],
		["set again in such a list", "T=/a; true && T=/b || true & "],
		["set with a redirect against it", "T=/work/tree>/dev/null; "],
		["set with a tilde past a colon", "T=/work:~/tree; "],
		["set before an escaped space", "T=/a; T=/work/my\\ tree; "],
		["set before an escaped operator", "T=/a; true \\; T=/b; "],
		["set before what a comment hides", "T=/a; true # T=/b; T=/c\n"],
	])("is not followed %s", (_, before) => {
		expect(read(before), before).toBeUndefined();
	});

	it("is not the shell's own, which a cd moves", () => {
		const line = tokenize("PWD=/work/a; cd /work/b; true");

		expect(
			variablesBefore(line, line.source.length).get("PWD"),
		).toBeUndefined();
	});

	it("is read only from what stands before the command asking", () => {
		const line = tokenize("T=/work/a; true; T=/work/b");
		const asks = line.commands[1]?.span.start ?? 0;

		expect(variablesBefore(line, asks).get("T")).toBe("/work/a");
	});

	it("is followed where the command asking holds a substitution of its own", () => {
		const before = "T=/work/tree; ";
		const line = tokenize(`${before}git -C "$T" commit -m "$(cat notes)"`);

		expect(variablesBefore(line, before.length).get("T")).toBe("/work/tree");
	});
});

describe("a word's value, read without running anything", () => {
	const known = new Map([
		["T", "/work/tree"],
		["SPACED", "/work/my tree"],
		["EMPTY", ""],
		["STARRED", "/work/*"],
	]);

	it.each([
		["/work/tree", "/work/tree"],
		["'/work/my tree'", "/work/my tree"],
		['"/work/my tree"', "/work/my tree"],
		['/work/"my tree"/src', "/work/my tree/src"],
		['"a \\"quoted\\" one"', 'a "quoted" one'],
		['"a\\b"', "a\\b"],
		["$T", "/work/tree"],
		["$T/src", "/work/tree/src"],
		[`${braced("T")}src`, "/work/treesrc"],
		['"$T"', "/work/tree"],
		[`"${braced("T")}/src"`, "/work/tree/src"],
		['"$SPACED"', "/work/my tree"],
		['"$EMPTY"', ""],
		['"$STARRED"', "/work/*"],
		["'$T'", "$T"],
		["~", homedir()],
		["~/src", `${homedir()}/src`],
		["'~'", "~"],
	])("reads %s", (written, value) => {
		expect(staticValue(written, known)).toBe(value);
	});

	it.each([
		["a variable not known", "$OTHER"],
		["a variable not known, in quotes", '"$OTHER/src"'],
		["a bare variable that would split", "$SPACED"],
		["a bare variable that would vanish", "$EMPTY"],
		["a bare variable that would match", "$STARRED"],
		["a default", braced("T:-/elsewhere")],
		["a substitution", "$(pwd)"],
		["a substitution in quotes", '"$(pwd)"'],
		["backticks", "`pwd`"],
		["a pattern", "/work/*"],
		["braces", "/work/{a,b}"],
		["another account's home", "~skiff/src"],
		["the folder the shell was last in", "~-"],
		["a positional", "$1"],
		["a dollar-quoted string", "$'a\\tb'"],
		["a quote left open", "'/work"],
		["a word cut at an escaped space", "/work/my\\"],
	])("reads nothing of %s", (_, written) => {
		expect(staticValue(written, known), written).toBeUndefined();
	});
});
