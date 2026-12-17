import { describe, expect, it } from "vitest";
import { unfold, withoutHeredocs } from "../../../lib/shell/unfold.ts";

describe("a command line unfolded", () => {
	const cases: [command: string, lines: string[], read: number][] = [
		["git status", ["git status"], 0],
		[
			"h=$(git rev-parse HEAD); echo $h",
			["h=$_; echo $h", "git rev-parse HEAD"],
			1,
		],
		// A double-quoted word runs what it holds as much as a bare one.
		['url="$(gh pr create --fill)"', ['url="$_"', "gh pr create --fill"], 1],
		['echo "at `date -u` now"', ['echo "at $_ now"', "date -u"], 2],
		// A single-quoted word, an escaped dollar and a comment run nothing.
		["echo '$(gh pr ready 1)'", ["echo '$(gh pr ready 1)'"], 0],
		['echo "\\$(gh pr ready 1)"', ['echo "\\$(gh pr ready 1)"'], 0],
		// A comment is left out, and what looks like a substitution in it
		// is not counted.
		["ls # don't $(gh pr ready 1)\npwd", ["ls \npwd"], 0],
		// A `#` inside a word opens no comment.
		["echo a#b $(pwd) $#", ["echo a#b $_ $#", "pwd"], 1],
		// A comment in a substitution closes nothing and quotes nothing.
		[
			'x="$(echo a # don\'t 1)\ngh pr ready 1\n)"',
			['x="$_"', "echo a \ngh pr ready 1\n"],
			1,
		],
		// In a double-quoted word, backticks drop the backslash ahead of
		// a double quote.
		['x="`echo \\"a\\"`"', ['x="$_"', 'echo "a"'], 2],
		// One within another, a line's own before those within it.
		[
			'echo "$(echo "$(gh pr ready 1)" | wc -l)" `pwd`',
			['echo "$_" $_', 'echo "$_" | wc -l', "gh pr ready 1", "pwd"],
			4,
		],
		// A bracket in a quoted word of the substitution closes nothing.
		[
			"x=$(echo \")\" ')'; gh pr ready 1)",
			["x=$_", "echo \")\" ')'; gh pr ready 1"],
			1,
		],
		// Arithmetic runs only the substitutions in it.
		[
			'echo "$((1 + $(gh pr ready 1)))"',
			['echo "$((1 + $_))"', "gh pr ready 1"],
			2,
		],
		// A subshell opening a substitution is no arithmetic.
		["x=$((gh pr ready 1) )", ["x=$_", "(gh pr ready 1) "], 1],
		// Within backticks a backslash ahead of one is dropped.
		[
			"echo `echo \\`gh pr ready 1\\``",
			["echo $_", "echo $_", "gh pr ready 1"],
			4,
		],
	];

	for (const [command, lines, read] of cases) {
		it(`reads: ${command}`, () => {
			expect(unfold(command)).toEqual({ lines, read });
		});
	}

	it("leaves a substitution whose end it can't find where it stood, uncounted", () => {
		expect(unfold('x="$(case a in a) gh pr ready 1;; esac)" `pwd')).toEqual({
			lines: ['x="$_ gh pr ready 1;; esac)" `pwd', "case a in a"],
			read: 1,
		});
		expect(unfold("echo $(gh pr ready 1")).toEqual({
			lines: ["echo $(gh pr ready 1"],
			read: 0,
		});
	});
});

describe("a command with its heredocs taken out", () => {
	it("keeps the words the opening line holds after the delimiter", () => {
		expect(
			withoutHeredocs("cat <<EOF > /dev/null; gh pr ready 5\nbody\nEOF\npwd"),
		).toBe("cat  > /dev/null; gh pr ready 5\npwd");
	});

	it("takes the body out of a substitution's heredoc", () => {
		expect(
			withoutHeredocs(
				"gh pr create --body \"$(cat <<'EOF'\nIt's (a) body.\nEOF\n)\" --draft",
			),
		).toBe('gh pr create --body "$(cat \n)" --draft');
	});
});
