/**
 * Which of GitHub's changes a tool call reads the state of, told by
 * its own words, as the reader's list of hosts takes them.
 */
import { describe, expect, it } from "vitest";
import { GITHUB_READS } from "../../../extensions/change-read-interceptor/reads.ts";
import { newChangeReadHosts } from "../../../lib/change-reads/index.ts";

const SKIFF = {
	unit: "changes/github.com/tideline/skiff.web/7",
	label: "tideline/skiff.web#7",
};

/** The reader's hosts with GitHub's alone, as a session with no other has. */
const hosts = newChangeReadHosts([GITHUB_READS]);

const bash = (command: string) => hosts.reads("bash", { command });

describe("GitHub's change reads", () => {
	it("tells a pull request where the command names its repository", () => {
		for (const command of [
			"gh pr view 7 -R tideline/skiff.web",
			"gh pr view 7 --repo tideline/skiff.web --json state",
			"gh pr checks 7 --repo=tideline/skiff.web",
			"gh pr checks https://github.com/tideline/skiff.web/pull/7",
			"gh pr view https://github.com/tideline/skiff.web/pull/7 --json mergeable",
			"gh pr view 7 -R tideline/skiff.web --json title,statusCheckRollup -q .title",
			// Fields in quotes can't be read here, so the read counts.
			'gh pr view 7 -R tideline/skiff.web --json "title"',
			// `checks` reads the checks whatever else it is asked.
			"gh pr checks 7 -R tideline/skiff.web --web",
			"cd ~/skiff && gh pr checks 7 -R tideline/skiff.web 2>&1 | tail -5",
			// Inside a substitution, where a bracket or a backtick ends it.
			"x=$(gh pr view 7 -R tideline/skiff.web)",
			"x=$(gh pr view 7 -R tideline/skiff.web --json state)",
			"echo `gh pr checks 7 --repo tideline/skiff.web`",
			"x=$(gh pr checks https://github.com/tideline/skiff.web/pull/7)",
			"gh pr view 7 -R tideline/skiff.web>out",
			"gh pr checks 7 >out -R tideline/skiff.web",
			"GH_HOST=github.com gh pr view 7 -R tideline/skiff.web",
			"./bin/gh pr view 7 -R tideline/skiff.web",
			// An address may go on past the number, as gh reads it.
			"gh pr checks https://github.com/tideline/skiff.web/pull/7/files",
			"gh pr view 7 -R tideline/skiff.web --repo tideline/skiff.web",
		]) {
			expect(bash(command), command).toEqual([SKIFF]);
		}
	});

	// A session reading these waits on something no watch here tells of.
	it("passes over a read of something other than the change's state", () => {
		for (const command of [
			"gh pr view 7 -R tideline/skiff.web --comments",
			"gh pr view 7 -R tideline/skiff.web -c",
			"gh pr view 7 --web -R tideline/skiff.web",
			"gh pr view 7 -w -R tideline/skiff.web",
			"gh pr view 7 -R tideline/skiff.web --json title,body",
			"gh pr view 7 -R tideline/skiff.web --json=reviews -q .reviews",
			"gh pr view https://github.com/tideline/skiff.web/pull/7 --comments",
			// Asked inside a substitution, hard against what ends it.
			"x=$(gh pr view 7 -R tideline/skiff.web --json title)",
			"x=$(gh pr view 7 -R tideline/skiff.web --comments)",
			"echo `gh pr view 7 -R tideline/skiff.web --web`",
		]) {
			expect(bash(command), command).toEqual([]);
		}
	});

	it("counts a view asked for any field that says the change's state", () => {
		for (const field of [
			"state",
			"statusCheckRollup",
			"mergeStateStatus",
			"mergeable",
			"mergedAt",
			"merged",
			"closed",
			"closedAt",
		]) {
			expect(
				bash(`gh pr view 7 -R tideline/skiff.web --json title,${field}`),
				field,
			).toHaveLength(1);
		}
	});

	it("passes over a number no node would take", () => {
		for (const command of [
			"gh pr checks 007 -R tideline/skiff.web",
			"gh pr view 0 -R tideline/skiff.web",
		]) {
			expect(bash(command), command).toEqual([]);
		}
	});

	it("passes over a command that starts something rather than reads", () => {
		for (const command of [
			"gh pr merge 7 -R tideline/skiff",
			"gh pr create --fill",
		]) {
			expect(bash(command), command).toEqual([]);
		}
	});

	it("passes over a read whose change its words don't name", () => {
		for (const command of [
			// The folder says the repository, which is not read here.
			"gh pr view 7",
			"gh pr checks",
			// xargs fills the number in.
			"cat prs | xargs -I{} gh pr view {} -R tideline/skiff.web",
			"gh pr view $PR -R tideline/skiff.web",
			// Digits the shell joins to more are no number: a branch, a
			// variable's value, a brace's choices.
			"gh pr view 7-mend-the-tide -R tideline/skiff.web",
			"gh pr checks 7$N -R tideline/skiff.web",
			"gh pr view 7{1,2} -R tideline/skiff.web",
			"gh pr checks https://github.com/tideline/skiff.web/pull/7$N",
			// Digits hard against a redirect are the shell's descriptor, and
			// gh then reads the branch's own pull request.
			"gh pr checks 2>/dev/null -R tideline/skiff.web",
			"gh pr view 0<in -R tideline/skiff.web",
			// A program whose name only ends as gh's does.
			"./tools/fake-gh pr view 7 -R tideline/skiff.web",
			"other.gh pr checks 7 -R tideline/skiff.web",
			"./tools/fake-gh pr checks https://github.com/tideline/skiff.web/pull/7",
			// Another host's pull request of the same number.
			"GH_HOST=git.tideline.example gh pr view 7 -R tideline/skiff.web",
			"export GH_HOST=$HOST; gh pr checks 7 -R tideline/skiff.web",
			// A repository this can't read, where gh takes the last.
			"gh pr view 7 -R tideline/skiff.web -R $(cat .repo)",
			"gh pr view 7 -R tideline/skiff.web --repo=$REPO",
			// gh takes the last repository named: two that differ name none.
			"gh pr view 7 -R tideline/skiff.web -R tideline/tern",
			"gh pr view 7 -R tideline/tern --repo tideline/skiff.web",
			// Words in a string are no command.
			'echo "gh pr view 7 -R tideline/skiff.web"',
			"git commit -m 'gh pr checks 7 -R tideline/skiff.web'",
		]) {
			expect(bash(command), command).toEqual([]);
		}
		expect(
			hosts.reads("read", { path: "gh pr view 7 -R tideline/skiff.web" }),
		).toEqual([]);
		expect(hosts.reads("bash", undefined)).toEqual([]);
		expect(hosts.reads("bash", { command: 7 })).toEqual([]);
	});

	it("names a change from its unit as a read of it would, and no other unit", () => {
		expect(hosts.readOf(SKIFF.unit)).toEqual(SKIFF);
		for (const unit of [
			"changes/github.com/tideline/skiff.web/007",
			"changes/github.com/tideline/skiff.web/7 on=failed",
			"changes/github.com/tideline/skiff.web/7/files",
			"changes/github.com/../skiff.web/7",
			"changes/shoal/tideline/skiff.web/7",
			"runs/osprey/build/12",
			"",
		]) {
			expect(hosts.readOf(unit), unit).toBeUndefined();
		}
	});

	it("tells each change once, and none of a sweep over more than three", () => {
		const view = (number: number) => `gh pr view ${number} -R tideline/skiff`;

		expect(
			bash(`${view(11)}; gh pr checks 11 -R tideline/skiff; ${view(12)}`),
		).toEqual(
			[11, 12].map((number) => ({
				unit: `changes/github.com/tideline/skiff/${number}`,
				label: `tideline/skiff#${number}`,
			})),
		);
		expect(bash([1, 2, 3].map(view).join("; "))).toHaveLength(3);
		expect(bash([1, 2, 3, 4].map(view).join("; "))).toEqual([]);
	});
});
