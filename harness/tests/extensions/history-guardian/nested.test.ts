import { describe, expect, it } from "vitest";
import { nestedSpans } from "../../../extensions/history-guardian/nested.ts";
import { tokenize } from "../../../lib/command/index.ts";

/** The text of each part of `source` that is not its own plain steps. */
function nestedIn(source: string): string[] {
	return nestedSpans(tokenize(source))
		.map(({ start, end }) => source.slice(start, end))
		.sort();
}

describe("the parts of a line that are not its own plain steps", () => {
	it("finds none in a chain of plain commands", () => {
		expect(nestedIn("cd sub && make check; git status | head -3")).toEqual([]);
	});

	it.each([
		[
			"a substitution",
			"B=$(git merge-base a b); echo $B",
			["$(git merge-base a b)"],
		],
		[
			"a substitution inside another",
			"echo $(echo $(date); ls); pwd",
			["$(echo $(date); ls)"],
		],
		["backticks", "echo `date; ls`; pwd", ["`date; ls`"]],
		["a subshell", "(cd sub && make); pwd", ["(cd sub && make)"]],
		[
			"a process substitution",
			"diff <(ls a) <(ls b); pwd",
			["<(ls a)", "<(ls b)"],
		],
		["arithmetic", "n=$((1 + 2)); ((n++)); pwd", ["$((1 + 2))", "((n++))"]],
		["a brace group", "{ cd sub; make; }; pwd", ["{ cd sub; make; }"]],
		["braces run as a substitution", "echo ${ make; }; pwd", ["${ make; }"]],
		[
			"braces run as a substitution in double quotes",
			'x="${| make; }"; pwd',
			["${| make; }"],
		],
		["a function", "f() { make; }; f", ["()", "{ make; }"]],
		[
			"a loop",
			"for n in 1 2; do echo $n; done; pwd",
			["for n in 1 2; do echo $n; done"],
		],
		[
			"a loop that reads a file",
			"while read l; do echo $l; done < list.txt; pwd",
			["while read l; do echo $l; done < list.txt"],
		],
		[
			"a condition inside another",
			"if a; then if b; then c; fi; d; fi; pwd",
			["if a; then if b; then c; fi; d; fi"],
		],
		[
			"a condition that tests a substitution",
			'if [ "$(git status --short)" != "" ]; then echo dirty; fi; pwd',
			[
				"$(git status --short)",
				'if [ "$(git status --short)" != "" ]; then echo dirty; fi',
			],
		],
		[
			"a case whose patterns open with a bracket",
			"case $x in (a) echo a;; esac; pwd",
			["(a)", "case $x in (a) echo a;; esac"],
		],
		[
			"a substitution in double quotes that holds quotes of its own",
			'x="$(echo "a"; ls)"; pwd',
			['$(echo "a"; ls)'],
		],
	])("finds %s, whole", (_what, source, parts) => {
		expect(nestedIn(source)).toEqual([...parts].sort());
	});

	it.each([
		["in single quotes", "echo '$(date) (x) { y; }'; pwd"],
		["behind a backslash", "echo \\( \\) \\`; pwd"],
		["in a comment", "echo a # (not a group\npwd"],
		["in a heredoc's body", "cat <<'EOF'\n$(date) (x\nEOF\npwd"],
		["as braces that group nothing", "echo {a,b} ${HOME} stash@{0}; pwd"],
	])("reads past one written %s", (_how, source) => {
		expect(nestedIn(source)).toEqual([]);
	});

	it.each([
		["a bracket closes what none opened", "case $x in a) echo a;; esac; pwd"],
		["a keyword ends a block none opened", "echo a; done; pwd"],
		["a keyword continues a block none opened", "echo a; then pwd"],
	])("answers the whole line where %s", (_what, source) => {
		expect(nestedIn(source)).toEqual([source]);
	});

	it.each([
		["a subshell", "pwd; (cd sub; make", "(cd sub; make"],
		["a loop", "pwd; for n in 1 2; do echo $n", "for n in 1 2; do echo $n"],
		["a group", "pwd; { make; echo }", "{ make; echo }"],
	])("runs %s never closed to the line's end", (_what, source, part) => {
		expect(nestedIn(source)).toEqual([part]);
	});

	it("reads a bracket in a comment as no bracket, inside a subshell", () => {
		const source = "( echo a # )\n make; echo b ); pwd";

		expect(nestedIn(source)).toEqual(["( echo a # )\n make; echo b )"]);
	});

	it("reads a closing brace that is a command's word as no end of its group", () => {
		const source = "{ echo }; make; }; pwd";

		expect(nestedIn(source)).toEqual(["{ echo }; make; }"]);
	});

	it("says which shell runs each part", () => {
		const source = "(a); $(b); `c`; { d; }; if e; then f; fi";

		expect(nestedSpans(tokenize(source)).map(({ shell }) => shell)).toEqual([
			"own",
			"own",
			"own",
			"same",
			"same",
		]);
	});
});
