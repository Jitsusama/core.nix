import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
// The step the rewrite runs, so a change to it picks this file.
import "../../../extensions/history-guardian/aside.sh";
import { destructiveHistoryGuardian } from "../../../extensions/history-guardian/review.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../lib/internal/guardian/guards.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { headless, parsed, refused, rewritten, runIn } from "./guarded.ts";

let repo = "";
beforeEach(async () => {
	setGuardReportSink(() => undefined);
	// Declared as the extension declares it, so it is read as shipped.
	declareGuards(GUARDS.historyDestructive);
	repo = await freshRepo("busy-line");
});
afterEach(() => {
	disposeRepo(repo);
	restoreSessionModes({});
});

const read = (name: string) => readFileSync(join(repo, name), "utf8");
const write = (name: string, text: string) =>
	writeFileSync(join(repo, name), text);

/** The refs the set-aside step has kept. */
async function kept(): Promise<string[]> {
	const listed = await git(
		repo,
		"for-each-ref",
		"--format=%(refname)",
		"refs/kept-aside",
	);
	return listed === "" ? [] : listed.split("\n");
}

/** A branch off main that holds a commit main does not. */
async function unmergedBranch(name: string): Promise<string> {
	await git(repo, "checkout", "-qb", name);
	write("only-here.txt", "unmerged\n");
	await git(repo, "add", "only-here.txt");
	await git(repo, "commit", "-qm", "unmerged work");
	const tip = await git(repo, "rev-parse", "HEAD");
	await git(repo, "checkout", "-q", "main");
	return tip;
}

// Each of these was refused whole, five times in one day across four
// sessions, for what stood elsewhere on the line: the commands before
// the one refused never ran, and a second call was made for each.
describe("a command that can't be undone, a plain step of a line that holds more than plain steps", () => {
	it("drops a spent branch after a variable set from a substitution, its tip kept", async () => {
		const tip = await unmergedBranch("topic/spent");

		const ran = await runIn(
			repo,
			await rewritten(
				"B=$(git merge-base main topic/spent); git log --format=%h $B..topic/spent | cut -c1-60; git branch -D topic/spent | cut -c1-60",
			),
		);

		expect(ran.code, ran.out).toBe(0);
		expect(await git(repo, "branch", "--list", "topic/*")).toBe("");
		expect(ran.out).toContain(tip.slice(0, 7));
		expect(await kept()).toEqual([
			expect.stringMatching(/^refs\/kept-aside\/[^/]+\/branch\/topic\/spent$/),
		]);
	});

	it("drops a spent branch before a loop, which then runs", async () => {
		await git(repo, "branch", "topic/spent");

		const ran = await runIn(
			repo,
			await rewritten(
				'git branch -D topic/spent 2>&1 | tail -1; for t in one two; do echo "== $t"; done',
			),
		);

		expect(ran.code, ran.out).toBe(0);
		expect(await git(repo, "branch", "--list", "topic/*")).toBe("");
		expect(ran.out).toMatch(/^== two$/m);
		expect(await kept()).toHaveLength(1);
	});

	it("resets hard after a subshell, the uncommitted work kept", async () => {
		mkdirSync(join(repo, "sub"));
		write("README.md", "half a day of work\n");

		const ran = await runIn(
			repo,
			await rewritten(
				"(cd sub && pwd); git status --short | tail -2; git reset --hard HEAD 2>&1 | tail -3; git status --short",
			),
		);

		expect(ran.code, ran.out).toBe(0);
		expect(read("README.md")).toBe("scratch repo\n");
		expect(await kept()).toHaveLength(1);
	});

	it.each([
		[
			"after a variable set from a substitution for another command",
			"BASE=$(git rev-parse HEAD) bash check.sh 2>&1 | tail -2; git checkout -- . ; git status --short",
			/; bash '[^']+' git checkout -- \. && git checkout -- \. ; git status --short$/,
		],
		[
			"after a fixup named by a substitution",
			"t=$(git log --format=%H -1); git commit -q --fixup=$t && git rebase -q origin/main 2>&1 | tail -2; git branch -D topic/check 2>&1 | tail -1",
			/; bash '[^']+' git branch -D topic\/check && git branch -D topic\/check 2>&1 \| tail -1$/,
		],
		[
			"after a condition that tests a substitution",
			'if [ -n "$(git status --short)" ]; then echo dirty; fi; git reset --hard',
			/; fi; bash '[^']+' git reset --hard && git reset --hard$/,
		],
		[
			"after a group, joined by an and",
			"{ make check; make lint; } && git reset --hard origin/main",
			/; \} && bash '[^']+' git reset --hard origin\/main && git reset --hard origin\/main$/,
		],
		[
			"named by a variable a substitution set",
			"old=$(git branch --show-current); git switch -q main; git branch -D $old",
			/; bash '[^']+' git branch -D \$old && git branch -D \$old$/,
		],
	])(
		"puts the step before one %s, and leaves the rest as written",
		async (_where, command, shape) => {
			const made = await rewritten(command);

			expect(made).toMatch(shape);
			expect(made.replace(/bash '[^']+' .*? && /, "")).toBe(command);
		},
	);

	it.each([
		[
			"inside a subshell, past a substitution that closed",
			"x=$(date); (git reset --hard)",
		],
		[
			"inside a loop, past a loop that closed",
			"for a in 1; do :; done; for b in 1; do git reset --hard; done",
		],
		[
			"inside a condition, past one inside it that closed",
			"if a; then if b; then :; fi; git reset --hard; fi",
		],
		["inside a case's arm", "case $x in a) git reset --hard;; esac"],
		["inside a function's body", "f() { git reset --hard; }; f"],
		["inside backticks", "echo `git reset --hard`"],
		[
			"inside a group, past a closing brace that is a command's word",
			"{ echo }; git reset --hard; }",
		],
		[
			"inside braces run as a substitution",
			"echo ${ make; git reset --hard; }",
		],
		[
			"inside a loop fed by a substitution",
			"while read l; do git reset --hard; done < <(ls)",
		],
		[
			"inside a subshell a comment's bracket seems to close",
			"( echo a # )\n git reset --hard )",
		],
		["fed by a subshell's pipe", "(echo y) | git reset --hard"],
		["after a subshell's or", "(make check) || git reset --hard"],
		[
			"with a substitution among its own words, past one that closed",
			"x=$(date); git branch -D $(git branch --show-current)",
		],
	])("still refuses one %s", async (_where, command) => {
		expect(await refused(command)).toMatch(/What this gives: /);
	});
});

describe("a refusal of a command written where no step can go", () => {
	it.each([
		[
			"after an or",
			"make check || git reset --hard",
			"`git reset --hard` comes after `||`, so no step can go before it to keep a copy: write it as a step of its own, first on the line or after `&&`, `;` or a newline.",
		],
		[
			"inside a loop",
			"for n in 1 2; do git branch -D topic-$n; done",
			"`git branch -D topic-$n` is inside a substitution, a group or a loop, so no step can go before it to keep a copy: write it as a step of its own, first on the line or after `&&`, `;` or a newline.",
		],
		[
			"inside a substitution",
			"echo $(git reset --hard)",
			"`git reset --hard` is inside a substitution, a group or a loop, so no step",
		],
		[
			"under a setting of its own",
			"GIT_DIR=/elsewhere/.git git reset --hard",
			"`git reset --hard` has `GIT_DIR` set for it alone, so no step can go before it to keep a copy: set `GIT_DIR` in a step before it, with `export`, or leave it out.",
		],
		[
			"behind another command",
			"time git reset --hard",
			"`time git reset --hard` is run by another command, so no step can go before it to keep a copy: write it with `git` as its first word.",
		],
		[
			"with a substituted name",
			"git branch -D $(git branch --show-current)",
			"`git branch -D $(git branch --show-current)` holds a word the shell works out anew each time it reads it, a substitution or one like `$RANDOM`, so no step can go before it to keep a copy: set a variable to that word in a step before it, and name the variable.",
		],
		[
			"with a redirect among its words",
			"git reset --hard > log.txt HEAD~1",
			"`git reset --hard > log.txt HEAD~1` has a redirect among its words, so no step can go before it to keep a copy: put the redirect after its last word.",
		],
		[
			"with a pattern the shell reads",
			"git clean -f *.o",
			"`git clean -f *.o` holds a pattern the shell reads, so no step can go before it to keep a copy: put the pattern in quotes, so git reads it.",
		],
	])(
		"opens, for one %s, with how to write it so that it runs",
		async (_shape, command, way) => {
			const reason = await refused(command);

			expect(reason.split("\n")[0]).toMatch(
				/^History guard: nothing on this line ran\. `/,
			);
			expect(reason.split("\n")[0]).toContain(way);
			expect(reason.split("\n")[0]).not.toContain("the line runs");
		},
	);

	it.each([
		[
			"an or, a comment and a newline",
			"true || # only where it failed\ngit reset --hard",
			"`git reset --hard` comes after `||`",
		],
		[
			"an or and a comment that holds a semicolon",
			"true || # one; two\ngit reset --hard",
			"`git reset --hard` comes after `||`",
		],
		[
			"the opening of a substitution set to a variable, a plain one put behind it",
			"x=$(git reset --hard) & git reset --hard",
			"`git reset --hard` is inside a substitution, a group or a loop",
		],
	])("refuses one after %s, and says so", async (_shape, command, way) => {
		const reason = await refused(command);

		expect(reason.split("\n")[0]).toContain(way);
	});

	it("reads a join written in a comment as no join of the next command", async () => {
		const command = "echo a; # b || c\ngit reset --hard";

		const made = await rewritten(command);

		expect(made.replace(/bash '[^']+' .*? && /, "")).toBe(command);
	});

	it("opens as it did where a bracket of the line pairs with nothing", async () => {
		const reason = await refused(
			"case $x in a) git status;; esac; git reset --hard",
		);

		expect(reason.split("\n")[0]).toMatch(
			/^History guard: this cannot be undone/,
		);
	});

	it("names each command so written once, in the line's order", async () => {
		const [opening] = (
			await refused(
				"make || git reset --hard; time git clean -fd; make || git reset --hard",
			)
		).split("\n");

		expect(opening?.match(/`git reset --hard` comes after/g)).toHaveLength(1);
		expect(opening).toMatch(
			/comes after `\|\|`.* `time git clean -fd` is run by/,
		);
	});

	it("runs the line once it is written as the refusal says", async () => {
		write("README.md", "half a day of work\n");
		await refused("make check || git reset --hard");

		const ran = await runIn(
			repo,
			await rewritten("make check; git reset --hard"),
		);

		expect(read("README.md")).toBe("scratch repo\n");
		expect(ran.out).toMatch(/^Set aside first: /m);
	});

	it("opens as it did where the guard is set to block, which refuses it however written", async () => {
		setSessionMode(GUARDS.historyDestructive.name, "block");

		const result = await destructiveHistoryGuardian.review(
			parsed("make check || git reset --hard"),
			headless,
			"block",
		);

		expect(result && "reason" in result && result.reason).toMatch(
			/^History guard: this cannot be undone once it runs\.\n/,
		);
	});

	it("says so beside a force push the guard would lease", async () => {
		const reason = await refused(
			"make || git reset --hard; git push --force origin topic",
		);

		expect(reason).toMatch(
			/^History guard: nothing on this line ran\. `git reset --hard` comes after `\|\|`/,
		);
	});
});
