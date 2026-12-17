/**
 * The comments and reviews a bash command would post with `gh`.
 *
 * Nothing is posted in the person's name on anyone else's change but
 * through the review tools; the shell was a road round them until 17
 * December. What is read here is which commands of a line post, and
 * what each names; whose the change is, is asked elsewhere. A post
 * is read however its verb is written, and under the other commands
 * that put words on a change: a comment said as an issue's, a close
 * or a reopening that carries one, and any edit of a change.
 */

import { describe, expect, it } from "vitest";
import { mayPostByGh, postsByGh } from "../../../lib/core/github-cli/posts.ts";

const HOME = {};

/** What `command` would post, less where each starts. */
const posts = (command: string, env: { GH_HOST?: string } = HOME) =>
	postsByGh(command, env).posts.map(({ at: _at, ...post }) => post);

describe("a comment typed in the shell", () => {
	it.each([
		["by its number", "gh pr comment 12 --body 'Two things.'", "12"],
		[
			"by its page",
			"gh pr comment https://github.com/Harbour/tide/pull/12 -b 'Two things.'",
			"https://github.com/Harbour/tide/pull/12",
		],
		["by its branch", "gh pr comment topic --body-file notes.md", "topic"],
		["after its words", "gh pr comment --body 'Two things.' 12", "12"],
		["with its words attached", "gh pr comment 12 --body='Two things.'", "12"],
		["edited", "gh pr comment 12 --edit-last --body 'Three things.'", "12"],
	])("is read with the change it names %s", (_how, command, change) => {
		expect(posts(command)).toEqual([{ kind: "comment", change }]);
	});

	it("names no change where the command names none", () => {
		expect(posts("gh pr comment --body 'Two things.'")).toEqual([
			{ kind: "comment" },
		]);
	});

	it.each([
		"gh pr comment 12 --repo Harbour/tide --body x",
		"gh pr comment 12 -R Harbour/tide --body x",
		"gh pr comment -RHarbour/tide 12 -bx",
		"gh pr comment --repo=Harbour/tide 12 --body x",
	])("is read with the repository it names: %s", (command) => {
		expect(posts(command)).toEqual([
			{ kind: "comment", change: "12", repo: "Harbour/tide" },
		]);
	});

	it("is read where it follows other commands, with where it starts", () => {
		const command = "cd /repo && gh pr comment 12 --body x";

		expect(postsByGh(command, HOME)).toEqual({
			posts: [{ kind: "comment", change: "12", at: command.indexOf("gh") }],
			read: 1,
		});
	});

	it("takes its words from a heredoc as words", () => {
		expect(
			posts("gh pr comment 12 --body-file - <<'EOF'\n/merge\nand more\nEOF"),
		).toEqual([{ kind: "comment", change: "12" }]);
	});
});

describe("a review typed in the shell", () => {
	it.each([
		"gh pr review 12 --approve",
		"gh pr review 12 -a",
		"gh pr review 12 --comment --body 'Looks fine.'",
		"gh pr review 12 -r -b 'Not yet.'",
		"gh pr review 12 -cb 'Looks fine.'",
		"gh pr review -ab 'Looks fine.' 12",
	])("is read with the change it names: %s", (command) => {
		expect(posts(command)).toEqual([{ kind: "review", change: "12" }]);
	});
});

describe("a comment or review whose verb is written another way", () => {
	it.each([
		["comment", "gh pr -R Harbour/tide comment 12 -b x"],
		["comment", "gh pr --repo Harbour/tide comment 12 -b x"],
		["comment", "gh pr --repo=Harbour/tide comment 12 -b x"],
		["review", "gh pr -R Harbour/tide review 12 --approve"],
	])("is read past a flag before the verb: a %s by %s", (kind, command) => {
		expect({ said: mayPostByGh(command), ...postsByGh(command, HOME) }).toEqual(
			{
				said: true,
				posts: [{ kind, change: "12", repo: "Harbour/tide", at: 0 }],
				read: 1,
			},
		);
	});

	it.each([
		["comment", "gh pr 'comment' 12 -b x"],
		["comment", 'gh pr "comment" 12 -b x'],
		["comment", "gh pr com\\ment 12 -b x"],
		["comment", "gh 'pr' comment 12 -b x"],
		["review", "gh pr 're'view 12 --approve"],
		["comment", "gh pr \\\ncomment 12 -b x"],
		["review", "gh \\\n  pr \\\n  review 12 --approve"],
	])(
		"is read with its verb quoted, escaped or past a line's end: a %s by %s",
		(kind, command) => {
			expect({
				said: mayPostByGh(command),
				...postsByGh(command, HOME),
			}).toEqual({
				said: true,
				posts: [{ kind, change: "12", at: 0 }],
				read: 1,
			});
		},
	);
});

describe("a comment said as an issue's", () => {
	it.each([
		["gh issue comment 12 --body x", { change: "12" }],
		[
			"gh issue comment 12 -R Harbour/tide -b x",
			{ change: "12", repo: "Harbour/tide" },
		],
		[
			"gh issue -R Harbour/tide comment 12 -b x",
			{ change: "12", repo: "Harbour/tide" },
		],
	])("is read as a comment that may be on an issue: %s", (command, where) => {
		expect(postsByGh(command, HOME)).toEqual({
			posts: [{ kind: "comment", issue: true, ...where, at: 0 }],
			read: 0,
		});
	});

	it("is none where it is the merge's command alone", () => {
		expect(posts("gh issue comment 12 --body /merge")).toEqual([]);
	});
});

describe("a close that carries a comment", () => {
	it.each([
		"gh pr close 12 --comment 'Not this way.'",
		"gh pr close 12 -c 'Not this way.'",
		"gh pr close -dc 'Not this way.' 12",
		"gh pr close --comment='Not this way.' 12",
	])("is read with the change it names: %s", (command) => {
		expect(postsByGh(command, HOME)).toEqual({
			posts: [{ kind: "close", change: "12", at: 0 }],
			read: 0,
		});
	});
});

describe("a reopening that carries a comment", () => {
	it.each([
		"gh pr reopen 12 --comment 'Once more.'",
		"gh pr reopen 12 -c 'Once more.'",
		"gh pr reopen -R Harbour/tide 12 --comment='Once more.'",
	])("is read with the change it names: %s", (command) => {
		expect(posts(command)).toMatchObject([{ kind: "reopen", change: "12" }]);
	});
});

describe("an edit of a change", () => {
	it.each([
		"gh pr edit 12",
		"gh pr edit 12 --title 'A title'",
		"gh pr edit 12 --add-label bug --milestone soon",
		"gh pr edit --add-reviewer morgan 12",
		"gh pr edit --base main 12 --remove-assignee morgan",
		"gh pr edit 12 --body 'Another account of it.'",
		"gh pr edit 12 -b 'Another account of it.'",
		"gh pr edit 12 --body-file body.md",
		"gh pr edit 12 -F body.md",
		"gh pr edit --title 'A title' 12 --body x",
		"gh pr edit -t 'A title' --add-label bug -m soon 12 -b x",
	])("is read with the change it names: %s", (command) => {
		expect(postsByGh(command, HOME)).toEqual({
			posts: [{ kind: "edit", change: "12", at: 0 }],
			read: 0,
		});
	});
});

describe("the merge's command, said alone in a comment", () => {
	it.each([
		"gh pr comment 12 --body /merge",
		"gh pr comment 12 -b '/merge'",
		'gh pr comment 12 --body "/merge --squash"',
		"gh pr comment 12 --body='/MERGE'",
	])("is no comment held here: %s", (command) => {
		expect(postsByGh(command, HOME)).toEqual({ posts: [], read: 1 });
	});

	it.each([
		"gh pr comment 12 --body '/merge once it is green'",
		"gh pr comment 12 --body '/merge\nThanks for this.'",
		"gh pr comment 12 --body 'Please /merge'",
		"gh pr review 12 --comment --body /merge",
	])("is held with words beside it, or in a review: %s", (command) => {
		expect(posts(command)).toHaveLength(1);
	});
});

describe("a command that names a host other than github.com for itself", () => {
	it.each([
		"GH_HOST=git.example.com gh pr comment 12 --body x",
		"gh pr comment 12 --repo git.example.com/Harbour/tide --body x",
		"gh pr review https://git.example.com/Harbour/tide/pull/12 --approve",
	])("is none of these, as the review tools don't reach it: %s", (command) => {
		expect(postsByGh(command, HOME)).toEqual({ posts: [], read: 1 });
	});

	it("is none where the environment names the host", () => {
		expect(
			posts("gh pr comment 12 --body x", { GH_HOST: "git.example.com" }),
		).toEqual([]);
	});

	it("is held where its words name github.com whatever the environment says", () => {
		expect(
			posts("gh pr comment https://github.com/Harbour/tide/pull/12 -b x", {
				GH_HOST: "git.example.com",
			}),
		).toHaveLength(1);
	});
});

describe("a line that posts nothing", () => {
	it.each([
		"gh pr view 12 --json comments",
		"gh pr list",
		"gh issue list",
		"git commit -m 'gh pr'",
		"gh pr create --draft --title x --body-file body.md",
	])("is not read at all: %s", (command) => {
		expect({
			said: mayPostByGh(command),
			...postsByGh(command, HOME),
		}).toEqual({ said: false, posts: [], read: 0 });
	});

	it.each([
		"gh pr close 12",
		"gh pr close 12 --delete-branch",
		"gh pr reopen 12",
		"gh issue close 12 --comment 'Done.'",
		"gh issue edit 12 --body x",
	])("puts no words on a change: %s", (command) => {
		expect(postsByGh(command, HOME)).toEqual({ posts: [], read: 0 });
	});

	it.each([
		"grep -n 'gh pr review' notes.md",
		"echo 'walk whether gh pr comment is guarded' >> notes.md",
		"bash -c 'gh pr comment 12 --body x'",
	])(
		"says one in another command's words, and is made of none: %s",
		(command) => {
			expect({
				said: mayPostByGh(command),
				...postsByGh(command, HOME),
			}).toEqual({ said: true, posts: [], read: 0 });
		},
	);
});
