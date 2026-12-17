/**
 * A shell gh pr that asks people to look goes to review_offer, which
 * waits for our own council; one that asks nobody goes through.
 *
 * review_offer holds every door it has until a council of ours has read
 * the change, and the shell had the same doors beside it. Each case runs
 * through the gate as pi runs it: the quoted data stripped for
 * detection, the fail-closed check, then the reading and the refusal.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	councilFirstGuardian,
	councilFirstRegistration,
} from "../../../extensions/pr-guardian/council-first.ts";
import prGuardianExtension from "../../../extensions/pr-guardian/index.ts";
import { registerGuardian } from "../../../lib/guardian/index.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { setGuardReportSink } from "../../../lib/guardian/report.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { fakePi } from "../../support/fake-pi.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type ToolCall = (event: unknown, ctx: unknown) => Promise<Verdict>;

/** The tool_call handlers a registration left on a fake pi, in order. */
function toolCalls(pi: ReturnType<typeof fakePi>): ToolCall[] {
	return (pi.recorded.handlers.get("tool_call") ?? []) as ToolCall[];
}

/** A bash call carrying `command`, as pi hands it to a handler. */
function bash(command: string) {
	return {
		type: "tool_call",
		toolCallId: "t1",
		toolName: "bash",
		input: { command },
	};
}

/** The council-first guard as pi runs it, headless. */
function gate(): (command: string) => Promise<Verdict> {
	const pi = fakePi();
	registerGuardian(pi, councilFirstGuardian, councilFirstRegistration);
	const [handler] = toolCalls(pi);
	if (!handler) throw new Error("no tool_call handler registered");
	return (command) => handler(bash(command), { hasUI: false });
}

afterEach(() => {
	restoreSessionModes({});
	setGuardReportSink(undefined);
});

describe("a shell gh pr that asks people to look", () => {
	const asking: [command: string, move: string, instead: string][] = [
		[
			"gh pr create --title T --body B",
			"without --draft",
			"propose with draft",
		],
		["gh pr create --fill", "without --draft", "propose with draft"],
		["gh pr new --fill", "without --draft", "propose with draft"],
		[
			"gh pr create --draft=false --fill",
			"without --draft",
			"propose with draft",
		],
		["gh pr create -d=false --fill", "without --draft", "propose with draft"],
		[
			"gh pr create --title --draft --fill",
			"without --draft",
			"propose with draft",
		],
		[
			"gh pr create --fill # not --draft yet",
			"without --draft",
			"propose with draft",
		],
		[
			"gh pr create --draft --reviewer evan --fill",
			"--reviewer",
			"then review_offer reviewers",
		],
		[
			"gh pr create -d -r evan --fill",
			"--reviewer",
			"then review_offer reviewers",
		],
		["gh pr create -dfr evan", "--reviewer", "then review_offer reviewers"],
		["gh pr ready 1797", "gh pr ready", "review_offer ready"],
		["gh pr ready 1797 --undo=false", "gh pr ready", "review_offer ready"],
		[
			"gh pr -R Jitsusama/agentic-harness.pi ready 1797",
			"gh pr ready",
			"review_offer ready",
		],
		['gh pr "ready" 1797', "gh pr ready", "review_offer ready"],
		["timeout 60 gh pr ready 1797", "gh pr ready", "review_offer ready"],
		[
			"env GH_REPO=a/b /usr/bin/gh pr ready 1797",
			"gh pr ready",
			"review_offer ready",
		],
		[
			"gh pr ready 1797 # with --undo if wrong",
			"gh pr ready",
			"review_offer ready",
		],
		[
			"gh pr edit 1797 --add-reviewer evan",
			"--add-reviewer",
			"review_offer reviewers",
		],
		[
			"git push -u origin topic && gh pr create --fill",
			"without --draft",
			"propose with draft",
		],
		["gh pr view 1 && gh pr ready 1", "gh pr ready", "review_offer ready"],
		["! gh pr ready 1797", "gh pr ready", "review_offer ready"],
		// A double-quoted word runs the substitution it holds.
		['url="$(gh pr create --fill)"', "without --draft", "propose with draft"],
		['echo "$(gh pr ready 5)"', "gh pr ready", "review_offer ready"],
		['x="`gh pr ready 5`"', "gh pr ready", "review_offer ready"],
		['gh pr view "$(gh pr ready 2)"', "gh pr ready", "review_offer ready"],
		[
			'echo "$(cd core && echo "$(gh pr ready 2)")"',
			"gh pr ready",
			"review_offer ready",
		],
		// A comment in a substitution closes nothing and quotes nothing.
		[
			'url="$(\n# don\'t draft it\ngh pr create --fill\n)"',
			"without --draft",
			"propose with draft",
		],
		[
			'echo "$(echo # step 1)\ngh pr ready 12\n)"',
			"gh pr ready",
			"review_offer ready",
		],
		// Nor does a comment's quote hide the line after it.
		[
			"gh pr view 12 # don't mark it yet\ngh pr ready 12",
			"gh pr ready",
			"review_offer ready",
		],
		// The words after a heredoc's delimiter, on the line that opens it.
		[
			"cat <<EOF > /dev/null; gh pr ready 5\nbody\nEOF",
			"gh pr ready",
			"review_offer ready",
		],
		// What they hold opens no heredoc of its own.
		[
			"cat <<A # <<B\nx\nA\ngh pr ready 5\nB",
			"gh pr ready",
			"review_offer ready",
		],
		[
			"cat <<A <<B; gh pr ready 5\nx\nA\ny\nB",
			"gh pr ready",
			"review_offer ready",
		],
	];

	for (const [command, move, instead] of asking) {
		it(`is sent to review_offer: ${command}`, async () => {
			const result = await gate()(command);

			expect(result).toMatchObject({ block: true });
			expect(result?.reason).toContain(`${move} puts the change`);
			expect(result?.reason).toContain("Use review_offer ");
			expect(result?.reason).toContain(instead);
			expect(result?.reason).toContain("our own council");
			expect(result?.reason, "what the refusal gives the person").toContain(
				"It is refused here so that nobody outside is asked to read a change before our own council has.",
			);
		});
	}

	it("says what else an edit did, which still wants running", async () => {
		const result = await gate()(
			"gh pr edit 1797 --title 'A Better Title' --add-reviewer evan",
		);

		expect(result?.reason).toContain(
			"its other edits (--title) still want running",
		);
	});

	it("asks for a simpler form of one inside a subshell or a group", async () => {
		for (const command of [
			"(gh pr ready 1797)",
			"true && { gh pr ready 1797; }",
		]) {
			const result = await gate()(command);

			expect(result?.block, command).toBe(true);
			expect(result?.reason, command).toContain("simple form");
		}
	});

	it("asks for a simpler form of one in a group inside a quoted substitution", async () => {
		for (const command of [
			'echo "$( (gh pr ready 1797) )"',
			'x="$({ gh pr ready 1797; })"',
		]) {
			const result = await gate()(command);

			expect(result?.block, command).toBe(true);
			expect(result?.reason, command).toContain("simple form");
			expect(result?.reason, command).toContain(
				"The council-first guard holds `gh`, which it can't read where it stands in",
			);
		}
	});
});

describe("a shell gh pr that asks nobody", () => {
	const quiet = [
		"gh pr create --draft --fill",
		"gh pr create -d --fill",
		"gh pr create -fd",
		"gh pr create --draft=true --fill",
		"gh pr create --draft --title T --body-file - <<'EOF'\nBody.\nEOF",
		"gh pr create --web",
		"gh pr create --dry-run --fill",
		"gh pr ready 1797 --undo",
		"gh pr edit 1797 --title 'A Better Title'",
		"gh pr edit 1797 --title --add-reviewer",
		"gh pr view 1797",
		"gh pr list --author @me",
		"gh issue create --title T --body B",
		"echo gh pr ready",
		"git commit -m 'gh pr ready'",
		// A read or a draft in a double-quoted substitution.
		'echo "state: $(gh pr view 12 --json state -q .state)"',
		'url="$(gh pr create --draft --fill)"; echo "$url"',
		"gh pr create --draft --title T \\\n  --body \"$(cat <<'EOF'\nIt's a body (gh pr ready).\nEOF\n)\"",
		// A body built by a loop that names no gh is read as it was.
		'gh pr create --draft --title T --body "$(git log --format=%s main..HEAD | while read l; do echo "- $l"; done)"',
		// What only looks like a substitution runs nothing.
		"echo 'run $(gh pr ready 5) yourself'",
	];

	for (const command of quiet) {
		it(`goes through: ${command}`, async () => {
			expect(await gate()(command)).toBeUndefined();
		});
	}
});

describe("a shape the gate can't read that asks nobody", () => {
	const reads = [
		"for n in 12 13; do gh pr view $n; done",
		"n=$(gh pr list --json number -q '.[0].number')",
		"if gh pr checks 1797; then echo green; fi",
		"(gh pr diff 1797 | wc -l)",
		"{ gh pr status; }",
		"for n in 12 13; do gh -R o/r pr view $n --json title; done",
		"for n in 12 13; do gh pr view $n --jq '.title'; done",
		"(gh issue create --title 'T' --body 'B')",
		"for n in 12 13; do gh pr view $n --json title | jq '.title'; done",
		"for n in 12 13; do gh pr view $n --json title | jq -r '.title'; done",
		"(gh pr list --json number | grep -c 'number')",
		"for n in 12 13; do grep 'ready' notes-$n; gh pr view $n; done",
		"(gh pr view 'my-branch')",
		"(gh --repo='o/r' pr view 1797)",
		// A double-quoted word that holds no substitution is only data.
		'for n in 12 13; do gh pr view "$n" --json title; done',
		"for n in 12 13\ndo\n  gh pr view $n\ndone",
		"while read n; do gh pr view $n 2>&1 | head -3; done < numbers.txt",
		"(gh pr view 1797 --json title -q .title | tr a-z A-Z | cut -c1-40)",
		"title=$(gh pr view 1797 --json title -q .title); echo $title",
		"if ! gh pr view 12 > /dev/null; then echo none; fi",
		"(gh pr view 12; gh pr view 13) | { grep -c OPEN; }",
		"for n in 12 13; do gh pr view $n >&2; done",
		"(gh pr view 12 2>&1)",
		// Another kind of gh asks nobody to read a change.
		"for n in 12 13; do gh issue comment \"$n\" --body 'seen'; done",
	];

	for (const command of reads) {
		it(`runs: ${command}`, async () => {
			expect(await gate()(command)).toBeUndefined();
		});
	}
});

describe("a shape the gate can't read whose every gh starts a command", () => {
	// Lines sessions had refused for their shape, none asking anybody.
	const beside = [
		// A loop that only waits on a file, beside a gh that only reads.
		"d=/tmp/out; for i in $(seq 1 170); do if [[ -f $d/rc.txt || -f $d/rc ]]; then break; fi; sleep 20; done; ls $d; gh api repos/o/r/commits/abc/statuses --jq '.[] | .state' 2>&1 | head",
		"mkdir -p out; for n in $(cat failed.txt); do gh api repos/o/r/actions/runs/$n --jq '.status' > out/$n.json; done",
		// A single-quoted word that ends in a dollar is no dollar-quote.
		"git fetch; for n in 12; do gh pr view $n --json title | grep -v 'WIP$'; done",
		"cd /tmp/core && for n in 13026 13180; do echo \"== $n\"; gh pr view $n --json title --jq '.title'; done; gh pr diff 13026 | grep -n -i 'screen'",
		"cd core; . ../env.sh 2>/dev/null; git fetch -q origin; M=$(git rev-parse origin/main); echo main $M; gh pr view 13251 --json isDraft --jq '.isDraft'",
		'for n in 1 2; do timeout 20 gh pr diff $n -R o/r > prdiffs/$n.diff 2>/dev/null || echo "fail $n"; done',
		// A quoted word holding a substitution, on a line whose data
		// names no gh.
		'M=$(git rev-parse origin/main); echo "main $M at $(date -u +%T)"; gh pr view 12 --json state',
		"if ! gh pr view 12 > /dev/null; then git status; fi",
		"(git fetch -q origin || true); gh pr checks 12 | cut -c1-140",
		// A gh where a command starts in a substitution: a pull request's
		// head taken into a variable, beside a git.
		"cd core; n=$(gh pr view --json number -q .number); git log -1",
		"H=$(gh pr view 13400 --json headRefOid -q .headRefOid); git cat-file -t $H",
		"cd core; F=$(gh api repos/o/r/pulls/11500 --jq '.head.sha'); git fetch -q origin $F",
		'git fetch -q; h="$(gh pr view 12 --json headRefOid -q .headRefOid)"; git log -1 "$h"',
		"n=$(gh pr view 1 --json number -q .number); gh pr comment $n -b hi",
		// A substitution among the words of a gh that only reads.
		"git fetch; gh pr view $(git branch --show-current) --json state -q .state",
		"git fetch; gh pr view `git branch --show-current` --json state",
		"for b in a b; do J=$(git merge-tree --write-tree main $b); done; gh pr view 1 -q .state",
		"gh pr view 1 --json state -q .state\ngit cat-file -p `head -1 /tmp/f`:x.ts | wc -l",
	];

	for (const command of beside) {
		it(`runs as it does in a simple form: ${command}`, async () => {
			expect(await gate()(command)).toBeUndefined();
		});
	}

	const asking: [command: string, instead: string][] = [
		[
			"for n in 12 13; do gh pr view $n && gh pr ready $n; done",
			"review_offer ready",
		],
		["if true; then gh pr ready 1797; fi", "review_offer ready"],
		// A second command on the loop's next line.
		[
			"for n in 12; do gh pr view $n\ngh pr ready $n; done",
			"review_offer ready",
		],
		[
			"for n in 12; do gh pr view $n & gh pr ready $n; done",
			"review_offer ready",
		],
		["while gh pr ready 12; do sleep 1; done", "review_offer ready"],
		["if ! gh pr ready 12; then echo no; fi", "review_offer ready"],
		[
			"cd core; M=$(git rev-parse HEAD); for n in 12; do timeout 30 gh pr ready $n; done",
			"review_offer ready",
		],
		// A redirect to a file whose name opens with a digit: the shell
		// reads the whole word as the file, and `ready` as gh's verb.
		["for n in 5; do gh pr >&2view ready $n; done", "review_offer ready"],
		["for n in 5; do gh pr 1>&2view ready $n; done", "review_offer ready"],
		// An ask where a command starts in a substitution.
		["git fetch; X=$(gh pr ready 5); echo $X", "review_offer ready"],
		["(echo $(gh pr ready 2))", "review_offer ready"],
		["(echo `gh pr ready 2`)", "review_offer ready"],
		[
			'git fetch; for n in 12; do echo "$(gh pr ready $n)"; done; gh pr view 12',
			"review_offer ready",
		],
		[
			'for n in 12 13; do gh pr view "$(gh pr ready 2)"; done',
			"review_offer ready",
		],
		[
			'for n in 12 13; do gh pr view "`gh pr ready 2`"; done',
			"review_offer ready",
		],
		// A comment's bracket in a quoted substitution closes nothing.
		[
			'for n in 12; do gh pr view $n; done; echo "$(echo # )\ngh pr ready 12\n)"',
			"review_offer ready",
		],
		// In a double-quoted word, backticks drop a backslash ahead of a
		// double quote, so the single quote after it opens no word.
		[
			'for n in 12; do gh pr view $n; done; x="`echo \\"\'\\"; gh pr ready 12; echo \\"\'\\"`"',
			"review_offer ready",
		],
	];

	for (const [command, instead] of asking) {
		it(`is sent to review_offer: ${command}`, async () => {
			const result = await gate()(command);

			expect(result?.block, command).toBe(true);
			expect(result?.reason).toContain("our own council");
			expect(result?.reason).toContain(instead);
		});
	}
});

describe("a shape the gate can't read that may ask people", () => {
	const unread = [
		"v=ready; for n in 12; do gh pr $v $n; done",
		// A gh the reading doesn't read, beside what may run anything.
		"git fetch; (gh pr view 1 --json title)",
		// What a substitution gives a gh that may ask is split into words
		// gh may read as flags.
		"git fetch; gh pr edit 12 $(cat flags)",
		"git fetch; gh pr create --draft `cat flags`",
		// A substitution standing where gh's program, command or verb does.
		"git fetch; $(which gh) pr ready 12",
		"git fetch; gh $(echo pr) ready 12",
		"git fetch; gh pr $(echo ready) 12",
		// One joined to gh's program or command, which gives nothing.
		"git fetch; $()gh pr ready 12",
		"git fetch; gh $()pr ready 12",
		// One ahead of the verb, which what it gives may be.
		"git fetch; gh pr -R $(cat repo) view 12",
		"git fetch; gh pr --repo=$(cat repo) view",
		// One among the words of a verb that is no read and no write.
		"git fetch; gh pr ready --undo $(cat flags)",
		// A quoted one cut short at a case pattern's bracket, the rest
		// left as the word's data.
		'for n in 1 2; do gh pr view $n; x="$(case $n in 1) gh pr ready $n;; esac)"; done',
		// A gh in a substitution, behind what is no wrapper or a variable.
		"git fetch; x=$(sudo gh pr view 12)",
		"git fetch; x=$(GH_HOST=h gh pr view 12)",
		// A substitution with no end, on a line whose data names gh.
		"git fetch; echo 'gh'; gh pr view $(cat n",
		"for n in 12; do git fetch; x=1 gh pr view $n; done",
		"for n in 12; do git fetch; sudo gh pr view $n; done",
		"git fetch; for n in 12; do gh pr view $n; done; g\\h pr ready 12",
		"git fetch; for n in 12; do gh pr view $n; done; g\\\nh pr ready 12",
		"git fetch; for n in 12; do gh \\\npr ready $n; done",
		"for n in 12; do git fetch; PATH=/tmp/x gh pr view $n; done",
		// A create or an edit, whose description the pr guard reads only
		// in a simple form: a draft, a create that asks, a reviewer.
		"for f in a b; do git add $f; done; gh pr create --draft --fill",
		"cd core; M=$(git rev-parse HEAD); git push -q origin $M:refs/heads/topic; gh pr create --fill",
		"for r in evan; do timeout 30 gh pr edit 12 --add-reviewer $r; done",
		"for n in 12 13; do git fetch; gh pr edit $n --body-file notes-$n.md; done",
		// A comment whose quote hides the next line from the reading.
		"git fetch; for n in 12; do gh pr view $n; done # don't\ngh pr ready 12\necho 'x'",
		// A function named for a wrapper.
		'timeout() { "$2" "$3" ready "$5"; }; timeout 5 gh pr view 12',
		"git fetch; function nice { gh_ready; }; nice gh pr view 12",
		// A quoted or variable program, which in a group the reading
		// doesn't see is gh.
		'gh pr view 1; ("gh" pr ready 12)',
		"gh pr view 12; { 'gh' pr ready 12; }",
		'git fetch; gh pr view 1; (timeout 5 "gh" pr ready 12)',
		"g=gh; git fetch; gh pr view 1; ($g pr ready 12)",
		// A dollar-quoted word, beside a gh in sight.
		"git fetch; for n in 12; do gh pr view $n; done; echo $'\\'' ; gh pr ready 2 ; echo 'x'",
		// A heredoc whose substitution may name gh.
		"git fetch; for n in 12; do cat <<EOF\n$(gh pr ready $n)\nEOF\ndone; gh pr view 12",
		// A gh named where no command starts.
		"git fetch; for n in 12; do :; done; gh() { command gh pr ready 5; }; gh pr view 1",
		"git fetch; for n in 12; do :; done; alias gh='gh pr ready'; gh pr view 1",
		"x=pr; (gh $x ready 1)",
		"(gh pr 'view' 1797)",
		"(gh pr viewer 1797)",
		"(gh 'pr' ready 1797)",
		"(gh pr view 1 && gh 'pr' ready 2)",
		"gh pr view `gh 'pr' ready 2`",
		"gh pr view $(gh 'pr' ready 2)",
		"(gh -R 'o/r' 'pr' ready 2)",
		// A quoted word handed to a program that runs it is not read.
		"(gh pr view 1 && sh -c 'gh pr ready 2')",
		"(gh pr list --json number -q '.[].number' | xargs -I '{}' gh 'pr' ready)",
		"(gh pr view 1; x='pr'; gh $x ready 2)",
		// A read's output, or a quoted word, handed on to what runs it.
		"(gh pr view 1 --json title -q '.title' | sh)",
		"(gh pr list --json number -q '.[].number' | xargs gh pr ready)",
		"for n in 12; do eval gh pr view $n '; gh pr ready 2'; done",
		"(bash -c 'gh pr ready 2' gh pr view 1)",
		"(gh -Ro/r 'pr' ready 2)",
		"for n in 12; do PATH=/tmp/x gh pr view $n; done",
		"for n in 12; do gh pr view $n; g\\h pr ready $n; done",
		"(gh pr view 1 | sort --compress-program='sh')",
		// An ask after a group's close.
		"if (gh pr view 1) then gh pr ready 2; fi",
		"for n in 12; do x=1 gh pr ready $n; done",
		// A quote of the kind whose escapes the gate's reading of data
		// doesn't follow, so what stands after it is read as quoted.
		"(gh pr view 1; echo $'\\'' ; gh pr ready 2 ; echo 'x')",
		// A redirect the shell takes out from between gh's words.
		"for n in 12; do gh -R > log o/r pr ready $n; done",
		"for n in 12; do gh -R>log pr ready $n; done",
		"(PATH=/tmp/x; gh pr view 1)",
		"(gh pr view 1 > run.sh; . run.sh)",
		"(gh pr view 1) && gh pr ready 2 || (true)",
		"(gh pr\tready 12)",
		"(gh pr view\vready 12)",
	];

	for (const command of unread) {
		it(`is still asked for in a simple form: ${command}`, async () => {
			const result = await gate()(command);

			expect(result?.block, command).toBe(true);
			expect(result?.reason).toContain("simple form");
			expect(result?.reason, "what the refusal gives the person").toContain(
				"so that nothing a guard here holds runs unread inside it.",
			);
			expect(result?.reason, "which guard").toContain(
				"The council-first guard holds `gh",
			);
		});
	}

	it.each([
		[
			"for f in a b; do git add $f; done; gh pr create --draft --fill",
			"The council-first guard holds `gh pr create --draft --fill`, whose title and description are read only in a simple form.",
		],
		[
			"git fetch; for n in 12; do gh pr view $n; done # don't\ngh pr ready 12\necho 'x'",
			"holds `gh`, which it can't read on a line with a comment.",
		],
		[
			'timeout() { "$2" "$3" ready "$5"; }; timeout 5 gh pr view 12',
			"holds `gh`, which it can't read on a line with a function.",
		],
		[
			'git fetch; gh pr view 1; (timeout 5 "gh" pr ready 12)',
			'holds `gh`, which it can\'t read on a line with a program that is not written out, in `timeout 5 "" pr ready 12`.',
		],
		[
			"git fetch; for n in 12; do gh pr view $n; done; echo $'\\'' ; gh pr ready 2 ; echo 'x'",
			"holds `gh`, which it can't read on a line with a dollar-quoted word.",
		],
		[
			"git fetch; for n in 12; do gh pr view $n; done; g\\h pr ready 12",
			"holds `gh`, which it can't read on a line with a backslash outside its quotes.",
		],
		[
			"git fetch; for n in 12; do cat <<EOF\n$(gh pr ready $n)\nEOF\ndone; gh pr view 12",
			"holds `gh`, which it can't read on a line with a substitution it can't read beside words that name gh.",
		],
		// A create in a substitution is held as one beside a loop is.
		[
			"git fetch; u=$(gh pr create --fill); echo $u",
			"The council-first guard holds `gh pr create --fill`, whose title and description are read only in a simple form.",
		],
		[
			"git fetch; u=$(gh pr create --draft --fill); echo $u",
			"The council-first guard holds `gh pr create --draft --fill`, whose title and description are read only in a simple form.",
		],
	])("says why it can't read: %s", async (command, why) => {
		expect((await gate()(command))?.reason).toContain(why);
	});

	it("says where the gh it can't read stands, and the short way on", async () => {
		const result = await gate()(
			"cd core; F=$(sudo gh api repos/o/r/pulls/11500 --jq '.head.sha'); git fetch -q origin $F",
		);

		expect(result?.reason).toContain(
			"The council-first guard holds `gh`, which it can't read where it stands in `sudo gh api repos/o/r/pulls/11500 --jq ''`.",
		);
		expect(result?.reason).toContain(
			"What the guard holds, given a call of its own, leaves the rest to run as it is written.",
		);
	});

	it("cuts a long command it quotes", async () => {
		const result = await gate()(
			"git fetch; (gh pr view 13251 --json state,mergedAt,headRefOid,title,mergeStateStatus --jq '.state')",
		);

		expect(result?.reason).toContain(
			"stands in `(gh pr view 13251 --json state,mergedAt,headRefOid,title,mer…`.",
		);
	});
});

describe("a line the gate can read whose pr is quoted", () => {
	const named = [
		"X=pr view=1 gh 'pr' ready 1",
		"gh 'pr' ready 1 # gh pr view 2",
	];

	for (const command of named) {
		it(`is refused by name: ${command}`, async () => {
			const result = await gate()(command);

			expect(result?.block, command).toBe(true);
			expect(result?.reason).toContain("review_offer ready");
		});
	}
});

describe("a refusal let through under redirect", () => {
	it("lets only the command it refused through on a repeat, not another change's", async () => {
		setSessionMode(GUARDS.councilFirst.name, "redirect");
		setGuardReportSink(() => {});
		const ask = gate();

		expect(await ask("gh pr ready 1")).toMatchObject({ block: true });
		expect(await ask("gh pr ready 2")).toMatchObject({ block: true });
		expect(await ask("gh pr ready 1")).toBeUndefined();
	});

	it("only reports one under off", async () => {
		setSessionMode(GUARDS.councilFirst.name, "off");
		const reported: unknown[] = [];
		setGuardReportSink((report) => reported.push(report));

		expect(await gate()("gh pr ready 1")).toBeUndefined();
		expect(reported).toHaveLength(1);
	});
});

describe("the pr guardian's order", () => {
	it("refuses a create before its description panel would ask anyone", async () => {
		const pi = fakePi();
		prGuardianExtension(pi);
		const [first] = toolCalls(pi);

		const result = await first?.(
			bash("gh pr create --title T --body-file - <<'EOF'\nBody.\nEOF"),
			{ hasUI: true },
		);

		expect(result?.reason).toContain("our own council");
	});
});
